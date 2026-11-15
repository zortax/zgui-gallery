//! The checks `POST /bookings` makes, answered as a 422 problem document that points at each
//! field with a JSON pointer.

use super::answer::Answer;
use super::json::{Json, parse, quoted};

const SAILINGS: [&str; 4] = ["0730", "0745", "1300", "1700"];

/// The booking it creates, or the problem that refuses it.
pub fn check_booking(body: &str) -> Result<String, Answer> {
    let value = parse(body).map_err(|e| {
        Answer::problem(
            400,
            "malformed",
            "Malformed JSON",
            &format!("{} at line {}, column {}.", e.message, e.line, e.col),
            Vec::new(),
        )
    })?;
    let mut errors: Vec<(String, String)> = Vec::new();
    let mut fail = |pointer: &str, detail: String| errors.push((pointer.to_owned(), detail));
    let text = |v: &Json, key: &str| v.get(key).and_then(Json::as_str).map(str::to_owned);

    let sailing = text(&value, "sailing_id").unwrap_or_default();
    let known = sailing.starts_with("SL-20261018-PIR-JMK-")
        && SAILINGS.iter().any(|s| sailing.ends_with(s));
    if sailing.is_empty() {
        fail("/sailing_id", "is required".into());
    } else if !known {
        fail("/sailing_id", format!("{sailing} is not a sailing on sale"));
    }
    match text(&value, "fare").as_deref() {
        Some("economy" | "business" | "cabin") => {}
        Some(other) => fail(
            "/fare",
            format!("must be economy, business or cabin, not {other}"),
        ),
        None => fail("/fare", "is required".into()),
    }

    let passengers = match value.get("passengers") {
        Some(Json::Arr(list)) if !list.is_empty() => list.clone(),
        _ => {
            fail("/passengers", "must list at least one passenger".into());
            Vec::new()
        }
    };
    for (i, p) in passengers.iter().enumerate() {
        for key in ["first_name", "last_name"] {
            if text(p, key).is_none_or(|s| s.trim().is_empty()) {
                fail(&format!("/passengers/{i}/{key}"), "is required".into());
            }
        }
        let kind = text(p, "type").unwrap_or_default();
        if !matches!(kind.as_str(), "adult" | "child" | "infant" | "senior") {
            fail(
                &format!("/passengers/{i}/type"),
                "must be adult, child, infant or senior".into(),
            );
        }
        match text(p, "birth_date").as_deref().map(age_on_sailing) {
            Some(Ok(age)) => {
                let fits = match kind.as_str() {
                    "child" => (2..12).contains(&age),
                    "infant" => age < 2,
                    "senior" => age >= 65,
                    _ => age >= 12,
                };
                if !fits {
                    fail(
                        &format!("/passengers/{i}/birth_date"),
                        format!("a {kind} cannot be {age} on the day of sailing"),
                    );
                }
            }
            Some(Err(detail)) => fail(&format!("/passengers/{i}/birth_date"), detail),
            None => fail(&format!("/passengers/{i}/birth_date"), "is required".into()),
        }
    }

    if let Some(vehicle) = value.get("vehicle").filter(|v| **v != Json::Null) {
        let length = vehicle
            .get("length_m")
            .and_then(Json::as_f64)
            .unwrap_or(0.0);
        if length > 7.5 {
            fail(
                "/vehicle/length_m",
                format!("{length} m is over the 7.5 m this route takes"),
            );
        }
    }
    if value
        .get("contact")
        .and_then(|c| text(c, "email"))
        .is_none_or(|e| !e.contains('@'))
    {
        fail("/contact/email", "must be an email address".into());
    }

    if !errors.is_empty() {
        let count = errors.len();
        let noun = if count == 1 { "field" } else { "fields" };
        let list: Vec<String> = errors
            .iter()
            .map(|(p, d)| format!(r#"{{"pointer": {}, "detail": {}}}"#, quoted(p), quoted(d)))
            .collect();
        let mut problem = Answer::problem(
            422,
            "validation",
            "Your request is not valid",
            &format!("{count} {noun} failed validation."),
            Vec::new(),
        );
        if let Some(Json::Obj(fields)) = &mut problem.body {
            fields.push(("instance".into(), Json::Str("/v2/bookings".into())));
            if let Ok(errors) = parse(&format!("[{}]", list.join(","))) {
                fields.push(("errors".into(), errors));
            }
        }
        problem.work_ms = 96.0;
        return Err(problem);
    }

    let vehicle = value
        .get("vehicle")
        .and_then(|v| text(v, "type"))
        .unwrap_or_else(|| "none".into());
    let total = 39.5 * passengers.len() as f64 + if vehicle == "none" { 0.0 } else { 72.0 };
    Ok(format!(
        r#"{{"reference": "HB-9R2M5T", "status": "pending_payment", "sailing_id": {}, "passengers": {}, "vehicle": {},
            "total_eur": {total:.2}, "payment": {{"url": "https://pay.harbor.dev/c/HB-9R2M5T", "expires_at": "2026-10-17T14:35:00Z"}}}}"#,
        quoted(&sailing),
        passengers.len(),
        quoted(&vehicle)
    ))
}

/// The age on 2026-10-18 of someone born on `date`, or why `date` is not a birth date.
fn age_on_sailing(date: &str) -> Result<i64, String> {
    let parts: Vec<i64> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    let [y, m, d] = parts[..] else {
        return Err(format!("{date} is not a date (YYYY-MM-DD)"));
    };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=12).contains(&m) || d < 1 || d > days[(m - 1) as usize] {
        return Err(format!("{date} is not a date"));
    }
    if (y, m, d) > (2026, 10, 17) {
        return Err(format!("{date} is in the future"));
    }
    let birthday_passed = (m, d) <= (10, 18);
    Ok(2026 - y - i64::from(!birthday_passed))
}
