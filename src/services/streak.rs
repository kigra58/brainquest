use chrono::NaiveDate;

pub const MILESTONES: [i64; 6] = [3, 7, 14, 30, 60, 100];

#[derive(Debug, PartialEq)]
pub struct Streak {
    pub current: i64,
    pub longest: i64,
    pub last: NaiveDate,
}

/// Applies a completion on `today`. Days at or before `last` change nothing.
pub fn advance(last: Option<NaiveDate>, current: i64, longest: i64, today: NaiveDate) -> Streak {
    let (current, last) = match last {
        Some(l) if today <= l => (current, l),
        Some(l) if l.succ_opt() == Some(today) => (current + 1, today),
        _ => (1, today),
    };
    Streak { current, longest: longest.max(current), last }
}

/// A stored streak is dead once a whole day has been missed.
pub fn visible(last: Option<NaiveDate>, current: i64, today: NaiveDate) -> i64 {
    match last {
        Some(l) if l.succ_opt().is_some_and(|next| next >= today) => current,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 3, d).unwrap()
    }

    #[test]
    fn counts_consecutive_days_only() {
        let first = advance(None, 0, 0, day(1));
        assert_eq!(first.current, 1);
        assert_eq!(advance(Some(day(1)), 1, 1, day(1)).current, 1, "same day");
        assert_eq!(advance(Some(day(1)), 1, 1, day(2)).current, 2);
        let reset = advance(Some(day(2)), 2, 2, day(4));
        assert_eq!((reset.current, reset.longest), (1, 2));
        assert_eq!(advance(Some(day(5)), 3, 3, day(4)).last, day(5), "clock moved back");
    }

    #[test]
    fn hides_broken_streaks() {
        assert_eq!(visible(Some(day(3)), 4, day(4)), 4);
        assert_eq!(visible(Some(day(3)), 4, day(5)), 0);
    }
}
