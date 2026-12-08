use chrono::NaiveDate as Date;

pub struct Pace {
    pub behind: bool,
    pub need_per_week: f64,
    pub doing_per_week: f64,
    /// Percent of target reached by the deadline at the current rate.
    pub projected: u32,
}

/// Linear pace. Today is not counted against you until it is over.
pub fn pace(done: u32, target: u32, start: Date, deadline: Date, today: Date) -> Pace {
    let total = ((deadline - start).num_days() + 1).max(1) as f64;
    let elapsed = (today - start).num_days().max(0) as f64;
    let left = ((deadline - today).num_days() + 1).max(0) as f64;
    let expected = (target as f64 * elapsed.min(total) / total).floor();
    let rate = done as f64 / (elapsed + 1.0);
    let remaining = target.saturating_sub(done) as f64;
    Pace {
        behind: (done as f64) < expected,
        need_per_week: if left > 0.0 { remaining / left * 7.0 } else { 0.0 },
        doing_per_week: rate * 7.0,
        projected: ((rate * total / target.max(1) as f64) * 100.0).min(100.0) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(day: u32) -> Date {
        Date::from_ymd_opt(2027, 1, day).unwrap()
    }

    #[test]
    fn first_day_is_never_behind() {
        assert!(!pace(0, 10, d(1), d(10), d(1)).behind);
    }

    #[test]
    fn halfway_with_nothing_is_behind() {
        let p = pace(0, 10, d(1), d(10), d(6));
        assert!(p.behind);
        assert_eq!(p.need_per_week, 14.0);
    }

    #[test]
    fn halfway_with_half_is_on_pace() {
        assert!(!pace(5, 10, d(1), d(10), d(6)).behind);
    }
}