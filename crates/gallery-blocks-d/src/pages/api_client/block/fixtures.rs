//! The data behind the Harbor API: ports, routes, sailings, bookings and the fleet, as tables,
//! and the JSON each endpoint writes them as.

use super::json::quoted;

/// Code, name, country, gates, whether it has a vehicle ramp.
pub type Port = (&'static str, &'static str, &'static str, u32, bool);

#[rustfmt::skip]
pub const PORTS: [Port; 7] = [
    ("PIR", "Piraeus",              "GR", 12, true),
    ("RAF", "Rafina",               "GR",  4, true),
    ("JMK", "Mykonos (New Port)",   "GR",  3, true),
    ("JTR", "Santorini (Athinios)", "GR",  2, true),
    ("JNX", "Naxos",                "GR",  2, false),
    ("BRI", "Bari",                 "IT",  6, true),
    ("ANC", "Ancona",               "IT",  5, true),
];

pub fn port_json((code, name, country, gates, ramp): &Port) -> String {
    format!(
        r#"{{"code": "{code}", "name": {}, "country": "{country}", "gates": {gates}, "has_vehicle_ramp": {ramp}}}"#,
        quoted(name)
    )
}

/// Id (from-to), operators, sailings a day, whether it runs, distance in nautical miles.
pub type Route = (&'static str, &'static [&'static str], u32, bool, u32);

#[rustfmt::skip]
pub const ROUTES: [Route; 4] = [
    ("PIR-JMK", &["blue-star", "seajets"], 4, true,   94),
    ("PIR-JTR", &["blue-star"],            2, true,  128),
    ("PIR-JNX", &["blue-star"],            2, true,  103),
    ("RAF-JNX", &["seajets"],              1, false,  88),
];

/// A route as a line of `GET /routes`.
pub fn route_json((id, operators, daily, active, _): &Route) -> String {
    let (from, to) = id.split_once('-').unwrap_or((id, id));
    format!(
        r#"{{"id": "{id}", "from": "{from}", "to": "{to}", "operators": {}, "daily_sailings": {daily}, "active": {active}}}"#,
        strings(operators)
    )
}

/// A route as `GET /routes/{id}` describes it: its ports by name, the season and the vehicles.
pub fn route_details((id, operators, _, active, distance): &Route) -> String {
    let port = |code: &str| {
        let name = PORTS.iter().find(|p| p.0 == code).map_or(code, |p| p.1);
        format!(r#"{{"code": "{code}", "name": {}}}"#, quoted(name))
    };
    let (from, to) = id.split_once('-').unwrap_or((id, id));
    format!(
        r#"{{"id": "{id}", "from": {}, "to": {}, "distance_nm": {distance}, "operators": {}, "active": {active},
            "season": {{"name": "winter-2026", "from": "2026-11-01", "to": "2027-03-31"}},
            "vehicles": {{"allowed": ["car", "camper", "moto"], "max_length_m": 7.5}}}}"#,
        port(from),
        port(to),
        strings(operators)
    )
}

fn strings(list: &[&str]) -> String {
    let items: Vec<String> = list.iter().map(|s| quoted(s)).collect();
    format!("[{}]", items.join(", "))
}

/// One departure of the day: id suffix, vessel, departs, arrives, minutes, fare per passenger,
/// fare per car, seats left, vehicle spaces left.
type Departure = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    u32,
    f64,
    f64,
    u32,
    u32,
);

#[rustfmt::skip]
const TIMETABLE: [Departure; 4] = [
    ("0730", "Blue Star Delos",   "07:30", "12:55", 325, 39.5,  72.0, 412, 38),
    ("0745", "WorldChampion Jet", "07:45", "10:10", 145, 92.0, 110.0,  96,  6),
    ("1300", "Blue Star Paros",   "13:00", "18:25", 325, 39.5,  72.0, 688, 51),
    ("1700", "Champion Jet 2",    "17:00", "19:35", 155, 84.0, 104.0,   0,  0),
];

/// The sailings of `route` on `date` for `passengers` and a vehicle, priced.
pub fn sailings(route: &str, date: &str, passengers: u32, vehicle: &str) -> Vec<String> {
    let compact = date.replace('-', "");
    TIMETABLE
        .iter()
        .map(|(suffix, vessel, departs, arrives, minutes, fare, car, seats, spaces)| {
            let vehicle_fare = match vehicle {
                "car" => *car,
                "camper" => car * 1.8,
                "moto" => car * 0.35,
                _ => 0.0,
            };
            let total = fare * f64::from(passengers) + vehicle_fare;
            let available = *seats >= passengers && (vehicle_fare == 0.0 || *spaces > 0);
            format!(
                r#"{{"id": "SL-{compact}-{route}-{suffix}", "vessel": "{vessel}", "departs_at": "{date}T{departs}:00+03:00",
                    "arrives_at": "{date}T{arrives}:00+03:00", "duration_min": {minutes},
                    "fares": {{"passenger_eur": {fare:.2}, "vehicle_eur": {vehicle_fare:.2}, "total_eur": {total:.2}}},
                    "seats_left": {seats}, "vehicle_spaces_left": {spaces}, "bookable": {available}}}"#
            )
        })
        .collect()
}

/// Reference, status, sailing, lead passenger, passengers, total in euros.
pub type Booking = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    u32,
    f64,
);

#[rustfmt::skip]
pub const BOOKINGS: [Booking; 6] = [
    ("HB-7Q4K2D", "confirmed", "SL-20261018-PIR-JMK-0730", "Eleni Papadaki",   2, 151.0),
    ("HB-3M8X1C", "confirmed", "SL-20261018-PIR-JTR-0700", "Giorgos Antoniou", 1,  48.5),
    ("HB-5T2N9V", "pending",   "SL-20261019-PIR-JNX-0800", "Sofia Rossi",      3, 134.0),
    ("HB-1A6P4R", "confirmed", "SL-20261020-RAF-JNX-0715", "Jonas Becker",     2, 210.0),
    ("HB-8W3E7K", "cancelled", "SL-20261017-PIR-JMK-1300", "Amélie Laurent",   2,  79.0),
    ("HB-2C9H5L", "confirmed", "SL-20261021-PIR-JMK-0745", "Dimitris Vlachos", 4, 368.0),
];

pub fn booking_json((reference, status, sailing, lead, count, total): &Booking) -> String {
    format!(
        r#"{{"reference": "{reference}", "status": "{status}", "sailing_id": "{sailing}",
            "lead_passenger": {}, "passengers": {count}, "total_eur": {total:.2},
            "created_at": "2026-10-11T09:42:17Z"}}"#,
        quoted(lead)
    )
}

pub const VESSELS: [&str; 5] = [
    r#"{"name": "Blue Star Delos", "imo": "9565039", "status": "at_sea", "position": {"lat": 37.6412, "lon": 24.8835}, "next_port": "JMK", "eta": "2026-10-17T16:40:00+03:00"}"#,
    r#"{"name": "Blue Star Paros", "imo": "9241774", "status": "in_port", "port": "PIR", "gate": "E7", "departs_at": "2026-10-17T17:30:00+03:00"}"#,
    r#"{"name": "WorldChampion Jet", "imo": "9786360", "status": "at_sea", "position": {"lat": 37.3911, "lon": 25.1287}, "next_port": "JTR", "eta": "2026-10-17T15:55:00+03:00"}"#,
    r#"{"name": "Champion Jet 2", "imo": "9131010", "status": "maintenance", "port": "PIR", "until": "2026-10-24"}"#,
    r#"{"name": "Blue Star Naxos", "imo": "9241786", "status": "in_port", "port": "JNX", "gate": "1", "departs_at": "2026-10-17T18:10:00+03:00"}"#,
];
