//! What each endpoint of the Harbor API answers. Bodies are written as JSON text with the
//! request's own values put in, and read back into values, so every answer is real JSON.

use super::answer::{Answer, query};
use super::fixtures::{
    BOOKINGS, PORTS, ROUTES, VESSELS, booking_json, port_json, route_details, route_json,
};
use super::handlers::{change_vehicle, list, login, not_found, reprice, search, session_cookie};
use super::json::quoted;
use super::method::Method;
use super::outgoing::{Outgoing, Target};
use super::server::{Guard, ServerState};
use super::validate::check_booking;

/// What an endpoint needs to see before it answers.
pub fn guard(path: &[&str]) -> Guard {
    match path {
        ["auth", "login"] | ["ports", ..] | ["routes"] | ["routes", _] => Guard::Open,
        ["admin", "fares", ..] => Guard::Basic,
        ["admin", ..] => Guard::AdminKey,
        _ => Guard::Bearer,
    }
}

/// Routes the request to its endpoint.
pub fn answer(server: &ServerState, out: &Outgoing, target: &Target, path: &[&str]) -> Answer {
    use Method::{Delete, Get, Patch, Post, Put};
    let m = out.method;
    match (m, path) {
        (Post, ["auth", "login"]) => login(out),
        (Post, ["auth", "refresh"]) => Answer::ok(
            200,
            58.0,
            &format!(
                r#"{{"token": {}, "token_type": "Bearer", "expires_in": 3600}}"#,
                quoted(&out.token)
            ),
        ),
        (Get, ["auth", "me"]) => Answer::ok(
            200,
            34.0,
            r#"{
            "id": "usr_2Kd81mQ", "email": "dispatch@harbor.dev", "name": "Maria Konstantinou",
            "role": "dispatcher", "operator": "blue-star",
            "permissions": ["bookings:read", "bookings:write", "sailings:read"],
            "last_login": "2026-10-17T06:58:12Z"}"#,
        ),
        (Delete, ["auth", "session"]) => {
            let mut done = Answer::empty(22.0);
            done.cookies
                .push(session_cookie("", "Thu, 01 Jan 1970 00:00:00 GMT"));
            done
        }
        (Get, ["ports"]) => list(
            PORTS
                .iter()
                .filter(|p| query(target, "country").is_none_or(|c| c == p.2))
                .map(port_json)
                .collect(),
            44.0,
        ),
        (Get, ["routes"]) => {
            let from = query(target, "from");
            let rows = ROUTES
                .iter()
                .filter(|r| from.is_none_or(|f| r.0.starts_with(f)))
                .map(route_json)
                .collect();
            list(rows, 68.0)
        }
        (Get, ["routes", id]) => match ROUTES.iter().find(|r| r.0 == *id) {
            Some(route) => Answer::ok(200, 39.0, &route_details(route)),
            None => not_found(&format!("There is no route {id}.")),
        },
        (Get, ["routes", id, "sailings"]) => search(target, id),
        (Get, ["bookings"]) => {
            let status = query(target, "status");
            let limit = query(target, "limit")
                .and_then(|l| l.parse::<usize>().ok())
                .unwrap_or(20);
            let rows = BOOKINGS
                .iter()
                .filter(|b| status.is_none_or(|s| s == b.1))
                .take(limit)
                .map(booking_json)
                .collect();
            list(rows, 136.0)
        }
        (Post, ["bookings"]) => match check_booking(&out.body) {
            Ok(created) => {
                let mut done = Answer::ok(201, 412.0, &created);
                done.headers
                    .push(("Location".into(), "/v2/bookings/HB-9R2M5T".into()));
                done
            }
            Err(problem) => problem,
        },
        (Get, ["bookings", reference]) => match BOOKINGS.iter().find(|b| b.0 == *reference) {
            Some(b) => {
                let mut done = Answer::ok(200, 52.0, &booking_json(b));
                done.headers
                    .push(("ETag".into(), "W/\"b7q4k2d-41\"".into()));
                done
            }
            None => not_found(&format!("No booking with reference {reference}.")),
        },
        (Patch, ["bookings", reference]) => change_vehicle(out, reference),
        (Delete, ["bookings", reference]) => Answer::ok(
            200,
            254.0,
            &format!(
                r#"{{"reference": "{reference}", "status": "cancelled", "refund": {{"method": {}, "amount_eur": 151.0, "issued_at": "2026-10-17T14:05:20Z"}}}}"#,
                quoted(query(target, "refund").unwrap_or("card"))
            ),
        ),
        (Get, ["admin", "vessels"]) => {
            list(VESSELS.iter().map(|v| (*v).to_owned()).collect(), 512.0)
        }
        (Put, ["admin", "routes", id, "timetable"]) => Answer::ok(
            200,
            377.0,
            &format!(
                r#"{{"route": "{id}", "season": "winter-2026", "departures": 3, "published": false, "updated_at": "2026-10-17T14:05:31Z"}}"#
            ),
        ),
        (Post, ["admin", "fares", "reprice"]) => reprice(server),
        (_, ["auth" | "ports" | "routes" | "bookings" | "admin", ..]) => {
            let mut wrong = Answer::problem(
                405,
                "method-not-allowed",
                "Method not allowed",
                &format!("{} is not supported here.", m.as_str()),
                Vec::new(),
            );
            wrong
                .headers
                .push(("Allow".into(), "GET, POST, PATCH, DELETE".into()));
            wrong
        }
        _ => not_found(&format!("No endpoint at {}.", target.path)),
    }
}
