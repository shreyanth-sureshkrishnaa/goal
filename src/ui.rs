use crate::model::{Event, Goal, MAX_ACTIVE};
use crate::pace::pace;
use crate::rules;
use chrono::NaiveDate as Date;
use console::style;
use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};

fn err(e: impl ToString) -> String {
    e.to_string()
}

pub fn text(prompt: &str) -> Result<String, String> {
    let theme = ColorfulTheme::default();
    let s: String = Input::with_theme(&theme)
        .with_prompt(prompt)
        .validate_with(|s: &String| -> Result<(), &'static str> {
            if s.trim().is_empty() { Err("required") } else { Ok(()) }
        })
        .interact_text()
        .map_err(err)?;
    Ok(s.trim().to_string())
}

pub fn optional(prompt: &str) -> Result<String, String> {
    let theme = ColorfulTheme::default();
    Input::<String>::with_theme(&theme)
        .with_prompt(prompt)
        .allow_empty(true)
        .interact_text()
        .map_err(err)
}

pub fn number(prompt: &str, default: Option<u32>, min: u32, max: u32) -> Result<u32, String> {
    let theme = ColorfulTheme::default();
    let mut input = Input::<u32>::with_theme(&theme)
        .with_prompt(prompt)
        .validate_with(move |n: &u32| -> Result<(), String> {
            if (min..=max).contains(n) { Ok(()) } else { Err(format!("{min} to {max}")) }
        });
    if let Some(d) = default {
        input = input.default(d);
    }
    input.interact_text().map_err(err)
}

pub fn pick(prompt: &str, items: &[String]) -> Result<usize, String> {
    if items.is_empty() {
        return Err("nothing to choose from. Try: goal".into());
    }
    Select::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .items(items)
        .default(0)
        .interact()
        .map_err(err)
}

pub fn confirm(prompt: &str) -> Result<bool, String> {
    Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .default(false)
        .interact()
        .map_err(err)
}

fn bar(done: u32, target: u32, behind: bool) -> String {
    let filled = (done.min(target) as u64 * 20 / target.max(1) as u64) as usize;
    let full = "█".repeat(filled);
    let full = if behind { style(full).red() } else { style(full).green() };
    format!("{full}{}", style("░".repeat(20 - filled)).dim())
}

pub fn status(goals: &[Goal], today: Date) {
    let active: Vec<&Goal> = goals.iter().filter(|g| g.active()).collect();
    if active.is_empty() {
        println!("No active goals. Start with: {}", style("goal new").cyan());
        return;
    }
    println!("{}", style(format!("{}/{MAX_ACTIVE} slots used", active.len())).dim());
    let mut next: Option<String> = None;

    for g in active {
        let s = &g.spec;
        let days = (s.deadline - today).num_days().max(0);
        println!("\n{} {}", style(format!("#{}", g.id)).cyan(), style(&s.title).bold());
        println!("   due {} ({days} days left)", s.deadline);
        if s.deadline != g.original_deadline {
            println!("   moved from {}", g.original_deadline);
        }
        if g.ended(today) {
            let verdict = if g.hit() {
                style("HIT").green()
            } else {
                style("MISSED").red()
            };
            println!("   {verdict} {}/{}", g.got, s.target);
            next = Some(format!("goal retro {}", g.id));
            continue;
        }

        let behind = rules::outcome_behind(g, today);
        println!("   {} {}/{}  {}", bar(g.got, s.target, behind), g.got, s.target,
            style(&s.outcome).bold());
        for (i, c) in s.checkpoints.iter().enumerate() {
            let mark = if g.checked.contains(&i) { "✔" } else { "○" };
            println!("     {mark} {}. {} ({})", i + 1, c.name, c.due);
        }

        let mut actions_ok = true;
        for a in &s.actions {
            let done = g.count(&a.name);
            let p = pace(done, a.target, s.start, s.deadline, today);
            println!("   {} {done}/{}  {}", bar(done, a.target, p.behind), a.target, a.name);
            if p.behind {
                actions_ok = false;
                println!("     {}", style(format!(
                    "need {:.1}/wk, doing {:.1}/wk, heading for {}%",
                    p.need_per_week, p.doing_per_week, p.projected)).yellow());
                next.get_or_insert(format!("goal do {}", a.name));
            }
        }
        if behind {
            if actions_ok {
                println!("   {}", style("Actions on pace, outcome isn't. Right actions?").yellow());
            }
            println!("   {}", style(format!("You predicted: {}", s.risk)).dim());
        }
    }
    if let Some(cmd) = next {
        println!("\nNext: {}", style(cmd).cyan());
    }
}

pub fn history(events: &[Event], only: Option<u32>) {
    for e in events {
        let (id, line) = match e {
            Event::New { id, spec } => (*id, format!(
                "{} created '{}' because: {}", spec.start, spec.title, spec.why)),
            Event::Do { id, action, n, date, note } => (*id, format!("{date} {action} +{n} {note}")),
            Event::Got { id, total, date, evidence } => {
                (*id, format!("{date} outcome = {total}: {evidence}"))
            }
            Event::Check { id, index, date, evidence } => {
                (*id, format!("{date} checkpoint {}: {evidence}", index + 1))
            }
            Event::Move { id, deadline, reason } => {
                (*id, format!("moved to {deadline}: {reason}"))
            }
            Event::Kill { id, reason } => (*id, format!("killed: {reason}")),
            Event::Retro { id, text } => (*id, format!("retro: {text}")),
        };
        if only.map_or(true, |o| o == id) {
            println!("#{id}  {line}");
        }
    }
}

pub fn graveyard(goals: &[Goal]) {
    for g in goals.iter().filter(|g| !g.active()) {
        if let Some(r) = &g.killed {
            println!("#{} {} · KILLED: {r}", g.id, g.spec.title);
        } else if let Some(r) = &g.retro {
            let verdict = if g.hit() { "HIT" } else { "MISSED" };
            println!("#{} {} · {verdict}: {r}", g.id, g.spec.title);
        }
    }
}