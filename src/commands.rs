use crate::model::*;
use crate::{rules, store, ui};
use chrono::NaiveDate as Date;

type Res = Result<(), String>;

fn words(given: Vec<String>, prompt: &str) -> Result<String, String> {
    if given.is_empty() { ui::text(prompt) } else { Ok(given.join(" ")) }
}

fn goal(goals: &[Goal], id: Option<u32>, keep: impl Fn(&Goal) -> bool) -> Result<&Goal, String> {
    let list: Vec<&Goal> = goals.iter().filter(|g| g.active() && keep(g)).collect();
    if let Some(id) = id {
        return list.into_iter().find(|g| g.id == id).ok_or(format!("goal {id} isn't available"));
    }
    let names: Vec<String> = list.iter().map(|g| format!("#{} {}", g.id, g.spec.title)).collect();
    let i = ui::pick("Which goal", &names)?;
    Ok(list[i])
}

pub fn new(goals: &[Goal], today: Date) -> Res {
    if goals.iter().filter(|g| g.active()).count() >= MAX_ACTIVE {
        return Err(format!("{MAX_ACTIVE} goals already active. Retro or kill one."));
    }
    let title = ui::text("What will you finish")?;
    let deadline = loop {
        match rules::parse_deadline(&ui::text("By when (30d, 6w, YYYY-MM-DD)")?, today) {
            Ok(d) => break d,
            Err(e) => println!("  {e}"),
        }
    };
    let outcome = ui::text("What proves it worked (e.g. case studies live)")?;
    let target = ui::number("How many (1 for yes/no)", None, 1, 1_000_000)?;
    let why = ui::text("Why does this matter")?;
    let risk = ui::text("Why might it fail")?;

    let mut checkpoints = Vec::new();
    if target == 1 {
        println!("Yes/no outcomes need dated checkpoints.");
        let mut earliest = today;
        for i in 1..=ui::number("How many checkpoints", Some(2), 2, 4)? {
            let name = ui::text(&format!("Checkpoint {i}"))?;
            let due = loop {
                match ui::text("  Due (YYYY-MM-DD)")?.parse::<Date>() {
                    Ok(d) if d >= earliest && d <= deadline => break d,
                    _ => println!("  pick a date from {earliest} to {deadline}"),
                }
            };
            earliest = due;
            checkpoints.push(Checkpoint { name, due });
        }
    }

    let mut actions: Vec<Action> = Vec::new();
    let count = ui::number("How many actions drive this", Some(2), 1, 5)?;
    while actions.len() < count as usize {
        let name = ui::text("Action as an output (e.g. drafts-written)")?
            .to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-");
        let taken = actions.iter().any(|a| a.name == name)
            || goals.iter()
                .filter(|g| g.active())
                .any(|g| g.spec.actions.iter().any(|a| a.name == name));
        if rules::is_vague(&name) {
            println!("  Too vague. What will exist afterwards that didn't before?");
        } else if taken {
            println!("  That name is already in use.");
        } else {
            let target = ui::number("  How many", None, 1, 1_000_000)?;
            actions.push(Action { name, target });
        }
    }

    println!("\n{title}\n  due {deadline}\n  {outcome}: {target}");
    for a in &actions {
        println!("  {}: {}", a.name, a.target);
    }
    if !ui::confirm("Create this goal")? {
        println!("Nothing saved.");
        return Ok(());
    }

    let id = goals.iter().map(|g| g.id).max().unwrap_or(0) + 1;
    let spec = Spec {
        title, start: today, deadline, outcome, target, why, risk, actions, checkpoints,
    };
    store::append(&Event::New { id, spec })?;
    println!("Created goal #{id}.");
    Ok(())
}

pub fn log(
    goals: &[Goal],
    action: Option<String>,
    count: Option<u32>,
    note: Vec<String>,
    date: Date,
) -> Res {
    let open: Vec<(&Goal, &Action)> = goals.iter()
        .filter(|g| g.active() && rules::open_on(g, date).is_ok())
        .flat_map(|g| g.spec.actions.iter().map(move |a| (g, a)))
        .collect();
    let guided = action.is_none();
    let (g, name) = match action {
        Some(wanted) => {
            let (g, a) = open.iter()
                .find(|(_, a)| a.name == wanted)
                .ok_or(format!("can't log '{wanted}' for {date}. Run: goal"))?;
            (*g, a.name.clone())
        }
        None => {
            let names: Vec<String> = open.iter()
                .map(|(g, a)| format!("{} ({}/{}) · {}",
                    a.name, g.count(&a.name), a.target, g.spec.title))
                .collect();
            let (g, a) = open[ui::pick("What did you produce", &names)?];
            (g, a.name.clone())
        }
    };
    let n = match count {
        Some(n) => n,
        None if guided => ui::number("How many", Some(1), 1, 1000)?,
        None => 1,
    };
    let note = if guided && note.is_empty() {
        ui::optional("Note or link (enter to skip)")?
    } else {
        note.join(" ")
    };
    let total = g.count(&name) + n;
    store::append(&Event::Do { id: g.id, action: name.clone(), n, date, note })?;
    println!("✔ {name} +{n} on {date} (total {total})");
    Ok(())
}

pub fn got(
    goals: &[Goal],
    id: Option<u32>,
    total: Option<u32>,
    evidence: Vec<String>,
    date: Date,
) -> Res {
    let g = goal(goals, id, |g| rules::open_on(g, date).is_ok())?;
    let total = match total {
        Some(t) => t,
        None => ui::number(&format!("New total for {}", g.spec.outcome), None, 0, 1_000_000)?,
    };
    let evidence = words(evidence, "Evidence")?;
    store::append(&Event::Got { id: g.id, total, date, evidence })?;
    println!("✔ outcome {total}/{}", g.spec.target);
    Ok(())
}

pub fn check(
    goals: &[Goal],
    id: Option<u32>,
    number: Option<usize>,
    evidence: Vec<String>,
    date: Date,
) -> Res {
    let g = goal(goals, id, |g| {
        rules::open_on(g, date).is_ok() && g.checked.len() < g.spec.checkpoints.len()
    })?;
    let open: Vec<usize> = (0..g.spec.checkpoints.len())
        .filter(|i| !g.checked.contains(i))
        .collect();
    let index = match number {
        Some(n) => *open.iter().find(|i| **i + 1 == n).ok_or("no such open checkpoint")?,
        None => {
            let names: Vec<String> = open.iter()
                .map(|i| g.spec.checkpoints[*i].name.clone())
                .collect();
            open[ui::pick("Which checkpoint", &names)?]
        }
    };
    let evidence = words(evidence, "Evidence")?;
    store::append(&Event::Check { id: g.id, index, date, evidence })?;
    println!("✔ checkpoint done");
    Ok(())
}

pub fn shift(
    goals: &[Goal],
    id: Option<u32>,
    to: Option<String>,
    reason: Vec<String>,
    today: Date,
) -> Res {
    let g = goal(goals, id, |g| {
        rules::open_on(g, today).is_ok() && g.spec.deadline == g.original_deadline
    })?;
    let to = match to {
        Some(t) => t,
        None => ui::text("New deadline (30d, 6w, YYYY-MM-DD)")?,
    };
    let deadline = rules::parse_deadline(&to, today)?;
    if g.spec.checkpoints.iter().any(|c| c.due > deadline) {
        return Err("deadline can't be before a checkpoint".into());
    }
    let reason = words(reason, "Why move it")?;
    store::append(&Event::Move { id: g.id, deadline, reason })?;
    println!("✔ moved to {deadline}. This was your only move.");
    Ok(())
}

pub fn kill(goals: &[Goal], id: Option<u32>, reason: Vec<String>) -> Res {
    let g = goal(goals, id, |_| true)?;
    let reason = words(reason, "Why are you killing it")?;
    if ui::confirm(&format!("Kill '{}' for good", g.spec.title))? {
        store::append(&Event::Kill { id: g.id, reason })?;
        println!("✔ killed");
    }
    Ok(())
}

pub fn retro(goals: &[Goal], id: Option<u32>, text: Vec<String>, today: Date) -> Res {
    let g = goal(goals, id, |g| g.ended(today))?;
    let text = words(text, "What did you learn")?;
    store::append(&Event::Retro { id: g.id, text })?;
    println!("✔ closed, slot freed");
    Ok(())
}