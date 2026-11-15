/// `14:32`, from seconds since midnight.
pub fn time_of_day(seconds: u32) -> String {
    format!("{:02}:{:02}", seconds / 3_600, seconds / 60 % 60)
}

/// `3:38`, hours and minutes of battery left.
pub fn hours_minutes(minutes: u32) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

/// `3 h 38 min`, the same at more length.
pub fn duration(minutes: u32) -> String {
    format!("{} h {:02} min", minutes / 60, minutes % 60)
}

/// `84 %`, a whole percentage.
pub fn percent(value: f64) -> String {
    format!("{:.0} %", value.round())
}
