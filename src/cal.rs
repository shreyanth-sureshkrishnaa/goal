use crate::model::Goal;
use chrono::{Datelike, NaiveDate as Date};
use console::style;

pub fn render(goals: &[Goal], filter: Option<&str>, month: Date, today: Date) {
    let first = month.with_day(1).unwrap();
    println!("{}", style(first.format("%B %Y")).bold());
    for g in goals.iter().filter(|g| g.active()) {
        for a in g.spec.actions.iter().filter(|a| filter.map_or(true, |f| f == a.name)) {
            println!("\n{}  {}", style(&a.name).cyan(), style(&g.spec.title).dim());
            println!(" Mo Tu We Th Fr Sa Su");
            let mut col = first.weekday().num_days_from_monday();
            print!("{}", "   ".repeat(col as usize));
            let mut sum = 0;
            for day in first.iter_days().take_while(|d| d.month() == first.month()) {
                let n: u32 = g.done.iter()
                    .filter(|x| x.0 == a.name && x.2 == day)
                    .map(|x| x.1)
                    .sum();
                sum += n;
                match n {
                    0 if day > today => print!("   "),
                    0 => print!("{}", style("  ·").dim()),
                    _ => print!("{}", style(format!("{n:>3}")).green().bold()),
                }
                col += 1;
                if col == 7 {
                    println!();
                    col = 0;
                }
            }
            println!("\n month: {sum}   total: {}/{}", g.count(&a.name), a.target);
        }
    }
}