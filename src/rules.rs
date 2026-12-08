//! Every opinion lives here, so it is easy to change.
use crate::model::Goal;
use chrono::{Duration, NaiveDate as Date};

const VAGUE: &[&str] = &[
    "study", "work", "research", "learn", "practice", "read", "improve", "hours", "minutes", "time",
];

pub fn is_vague(name: &str) -> bool {
    name.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| VAGUE.contains(&w))
}

/// Accepts 30d, 6w or YYYY-MM-DD, from tomorrow up to two years out.
pub fn parse_deadline(input: &str, today: Date) -> Result<Date, String> {
    let s = input.trim();
    let relative = |suffix: char, unit: i64| {
        s.strip_suffix(suffix)
            .and_then(|n| n.parse::<i64>().ok())
            .filter(|n| (1..=730).contains(n))
            .map(|n| today + Duration::days(n * unit))
    };
    let date = relative('d', 1)
        .or_else(|| relative('w', 7))
        .or_else(|| s.parse().ok())
        .ok_or("use 30d, 6w or YYYY-MM-DD")?;
    if date <= today || date > today + Duration::days(730) {
        return Err("must be after today and within two years".into());
    }
    Ok(date)
}

pub fn open_on(g: &Goal, date: Date) -> Result<(), String> {
    if g.hit() || date > g.spec.deadline {
        return Err(format!("goal {} has ended. Run: goal retro {}", g.id, g.id));
    }
    if date < g.spec.start {
        return Err("that date is before the goal started".into());
    }
    Ok(())
}

pub fn outcome_behind(g: &Goal, today: Date) -> bool {
    let s = &g.spec;
    if s.checkpoints.is_empty() {
        crate::pace::pace(g.got, s.target, s.start, s.deadline, today).behind
    } else {
        s.checkpoints.iter()
            .enumerate()
            .any(|(i, c)| c.due < today && !g.checked.contains(&i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_effort_and_keeps_output() {
        assert!(is_vague("study-sessions"));
        assert!(!is_vague("homework-submitted"));
    }

    #[test]
    fn deadlines() {
        let today = Date::from_ymd_opt(2027, 1, 1).unwrap();
        assert_eq!(parse_deadline("2w", today).unwrap(), today + Duration::days(14));
        assert!(parse_deadline("0d", today).is_err());
        assert!(parse_deadline("soon", today).is_err());
    }
}