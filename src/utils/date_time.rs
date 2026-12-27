use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use chrono_tz::Tz;

/// Fixed-width UTC format, so stored timestamps sort as text.
pub fn stamp(t: DateTime<Utc>) -> String {
    t.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn now() -> String {
    stamp(Utc::now())
}

pub fn parse(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).map(|t| t.with_timezone(&Utc)).unwrap_or_else(|_| Utc::now())
}

pub fn local_date(t: DateTime<Utc>, tz: &str) -> NaiveDate {
    t.with_timezone(&tz.parse::<Tz>().unwrap_or(chrono_tz::UTC)).date_naive()
}

pub fn today(tz: &str) -> NaiveDate {
    local_date(Utc::now(), tz)
}

pub fn week_start(d: NaiveDate) -> NaiveDate {
    d - Duration::days(i64::from(d.weekday().num_days_from_monday()))
}

pub fn duration_label(seconds: i64) -> String {
    match seconds {
        s if s >= 3600 => format!("{}h {}m", s / 3600, s % 3600 / 60),
        s if s >= 60 => format!("{}m {}s", s / 60, s % 60),
        s => format!("{s}s"),
    }
}
