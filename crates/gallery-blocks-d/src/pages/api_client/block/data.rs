//! The Harbor API collection: a ferry booking service's requests, its environments, and the
//! header names the Headers grid suggests.

use super::method::Method;

pub const COLLECTION: &str = "Harbor API";

/// The folders of the collection.
pub const FOLDERS: [&str; 4] = ["auth", "routes", "bookings", "admin"];

/// How a saved request authenticates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AuthDef {
    None,
    Bearer,
    Basic(&'static str, &'static str),
    ApiKey(&'static str, &'static str),
}

/// A query parameter or a header: enabled, name, value, description.
pub type PairDef = (bool, &'static str, &'static str, &'static str);

/// One saved request. The URL is the path; its query is built from the enabled `params`.
pub struct RequestDef {
    pub id: u32,
    pub folder: usize,
    pub name: &'static str,
    pub method: Method,
    pub path: &'static str,
    pub params: &'static [PairDef],
    pub headers: &'static [PairDef],
    pub body: &'static str,
    pub auth: AuthDef,
}

impl RequestDef {
    /// A request that accepts JSON, sends no body and authenticates with the bearer token.
    const fn new(
        id: u32,
        folder: usize,
        method: Method,
        name: &'static str,
        path: &'static str,
    ) -> Self {
        Self {
            id,
            folder,
            name,
            method,
            path,
            params: &[],
            headers: ACCEPT_JSON,
            body: "",
            auth: AuthDef::Bearer,
        }
    }

    const fn params(self, params: &'static [PairDef]) -> Self {
        Self { params, ..self }
    }

    const fn headers(self, headers: &'static [PairDef]) -> Self {
        Self { headers, ..self }
    }

    /// A JSON body, sent with its `Content-Type`.
    const fn json(self, body: &'static str) -> Self {
        Self {
            body,
            headers: SEND_JSON,
            ..self
        }
    }

    const fn auth(self, auth: AuthDef) -> Self {
        Self { auth, ..self }
    }
}

const ACCEPT_JSON: &[PairDef] = &[(true, "Accept", "application/json", "")];

const SEND_JSON: &[PairDef] = &[
    (true, "Accept", "application/json", ""),
    (true, "Content-Type", "application/json", ""),
];

const LOGIN_BODY: &str = r#"{
  "email": "dispatch@harbor.dev",
  "password": "kalimera-2026",
  "remember": true
}"#;

/// The saved "Create booking": two passengers and a car on the 07:30 to Mykonos.
const BOOKING_BODY: &str = r#"{
  "sailing_id": "SL-20261018-PIR-JMK-0730",
  "fare": "economy",
  "passengers": [
    {
      "first_name": "Eleni",
      "last_name": "Papadaki",
      "type": "adult",
      "birth_date": "1988-04-12"
    },
    {
      "first_name": "Nikos",
      "last_name": "Papadakis",
      "type": "child",
      "birth_date": "2017-06-03"
    }
  ],
  "vehicle": { "type": "car", "registration": "IKN-4821", "length_m": 4.6 },
  "contact": { "email": "eleni.papadaki@example.gr", "phone": "+30 691 234 5678" }
}"#;

/// The same booking as it stands in the open tab: the child's birth date mistyped.
pub fn booking_draft() -> String {
    BOOKING_BODY.replace("2017-06-03", "2017-02-30")
}

const VEHICLE_BODY: &str =
    r#"{"vehicle":{"type":"camper","registration":"IKN-4821","length_m":6.9}}"#;

const TIMETABLE_BODY: &str = r#"{
  "season": "winter-2026",
  "departures": ["07:30", "12:15", "17:45"],
  "days": ["mon", "tue", "wed", "thu", "fri", "sat", "sun"],
  "vessel": "Blue Star Delos"
}"#;

const REPRICE_BODY: &str = r#"{
  "routes": ["PIR-JMK", "PIR-JTR", "RAF-JNX"],
  "fuel_surcharge_eur": 3.5,
  "effective_from": "2026-11-01"
}"#;

const STAFF_KEY: AuthDef = AuthDef::ApiKey("X-Harbor-Key", "{{admin_key}}");

#[rustfmt::skip]
pub const REQUESTS: [RequestDef; 16] = {
    use Method::{Delete, Get, Patch, Post, Put};
    [
        RequestDef::new(1, 0, Post, "Log in", "{{base_url}}/auth/login")
            .json(LOGIN_BODY).auth(AuthDef::None),
        RequestDef::new(2, 0, Post, "Refresh token", "{{base_url}}/auth/refresh"),
        RequestDef::new(3, 0, Get, "Current user", "{{base_url}}/auth/me"),
        RequestDef::new(4, 0, Delete, "Log out", "{{base_url}}/auth/session").headers(&[]),

        RequestDef::new(5, 1, Get, "List ports", "{{base_url}}/ports")
            .auth(AuthDef::None)
            .params(&[
                (true, "country", "GR", "ISO 3166 code"),
                (false, "has_vehicle_ramp", "true", ""),
            ]),
        RequestDef::new(6, 1, Get, "List routes", "{{base_url}}/routes")
            .auth(AuthDef::None)
            .params(&[
                (true, "from", "PIR", "Port code"),
                (true, "active", "true", ""),
                (false, "operator", "blue-star", ""),
            ]),
        RequestDef::new(7, 1, Get, "Route details", "{{base_url}}/routes/PIR-JMK").auth(AuthDef::None),
        RequestDef::new(8, 1, Get, "Search sailings", "{{base_url}}/routes/PIR-JMK/sailings")
            .params(&[
                (true, "date", "2026-10-18", "Departure day"),
                (true, "passengers", "2", "Adults and children"),
                (true, "vehicle", "car", "car, camper, moto or none"),
                (false, "cabin", "inside", "Only sailings with cabins"),
            ])
            .headers(&[
                (true, "Accept", "application/json", ""),
                (true, "Accept-Language", "en-GB", "Port names"),
                (false, "Cache-Control", "no-cache", ""),
            ]),

        RequestDef::new(9, 2, Get, "List bookings", "{{base_url}}/bookings")
            .params(&[
                (true, "status", "confirmed", ""),
                (true, "limit", "20", "At most 100"),
            ]),
        RequestDef::new(10, 2, Post, "Create booking", "{{base_url}}/bookings")
            .json(BOOKING_BODY)
            .headers(&[
                (true, "Accept", "application/json", ""),
                (true, "Content-Type", "application/json", ""),
                (true, "Idempotency-Key", "7d2f0c4e-3b1a-4f7e-9c55-1e2d8a6b9f03", "Retries are safe"),
            ]),
        RequestDef::new(11, 2, Get, "Booking details", "{{base_url}}/bookings/HB-7Q4K2D"),
        RequestDef::new(12, 2, Patch, "Change vehicle", "{{base_url}}/bookings/HB-7Q4K2D").json(VEHICLE_BODY),
        RequestDef::new(13, 2, Delete, "Cancel booking", "{{base_url}}/bookings/HB-7Q4K2D")
            .params(&[(true, "refund", "voucher", "voucher or card")]),

        RequestDef::new(14, 3, Get, "Fleet status", "{{base_url}}/admin/vessels").auth(STAFF_KEY),
        RequestDef::new(15, 3, Put, "Replace timetable", "{{base_url}}/admin/routes/PIR-JMK/timetable")
            .json(TIMETABLE_BODY).auth(STAFF_KEY),
        RequestDef::new(16, 3, Post, "Reprice fares", "{{base_url}}/admin/fares/reprice")
            .json(REPRICE_BODY).auth(AuthDef::Basic("ops@harbor.dev", "{{admin_key}}")),
    ]
};

/// The requests open at the start, the first one active.
pub const OPEN_AT_START: [u32; 3] = [8, 10, 16];

/// An environment: its name, the tone of its dot, and its variables. An empty value is a
/// variable the environment leaves unset.
pub struct EnvDef {
    pub name: &'static str,
    pub tone: &'static str,
    pub vars: [(&'static str, &'static str); 3],
}

pub const ENVIRONMENTS: [EnvDef; 3] = [
    EnvDef {
        name: "Local",
        tone: "local",
        vars: [
            ("base_url", "http://localhost:8080/v2"),
            ("token", "hb_dev_4f1c9a7e2b80d36c"),
            ("admin_key", "local-admin"),
        ],
    },
    EnvDef {
        name: "Staging",
        tone: "staging",
        vars: [
            ("base_url", "https://api.staging.harbor.dev/v2"),
            (
                "token",
                "eyJhbGciOiJFUzI1NiJ9.eyJzdWIiOiJkaXNwYXRjaCJ9.Q2x9cF7aLm",
            ),
            ("admin_key", "stg_9b41d07e5c2a"),
        ],
    },
    EnvDef {
        name: "Production",
        tone: "production",
        vars: [
            ("base_url", "https://api.harbor.dev/v2"),
            ("token", ""),
            ("admin_key", ""),
        ],
    },
];

/// The environment chosen at the start.
pub const START_ENV: usize = 1;

/// Earlier sends, oldest first: the request, the environment, and how long ago in seconds. The
/// booking was sent as the draft its tab still holds.
pub const EARLIER: [(u32, usize, i64); 6] = [
    (3, 2, 2_460),
    (6, 0, 1_980),
    (8, 1, 1_420),
    (10, 1, 1_080),
    (11, 1, 690),
    (8, 1, 140),
];

/// The names the Headers grid completes, as a client's list of common request headers.
pub const HEADER_NAMES: [&str; 18] = [
    "Accept",
    "Accept-Encoding",
    "Accept-Language",
    "Authorization",
    "Cache-Control",
    "Content-Type",
    "Cookie",
    "If-Match",
    "If-None-Match",
    "Idempotency-Key",
    "Origin",
    "Prefer",
    "Referer",
    "User-Agent",
    "X-Correlation-Id",
    "X-Harbor-Client",
    "X-Harbor-Key",
    "X-Request-Id",
];

/// The moment the session is set in, 2026-10-17 14:05:00 UTC, in seconds since the epoch.
pub const NOW: i64 = 1_792_245_900;

/// `14:05:09`.
pub fn time_of_day(seconds: i64) -> String {
    let rest = seconds.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", rest / 3600, rest / 60 % 60, rest % 60)
}
