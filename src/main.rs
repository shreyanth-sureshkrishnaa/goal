mod cal;
mod cli;
mod commands;
mod model;
mod pace;
mod rules;
mod store;
mod ui;

use chrono::{Duration, Local, NaiveDate};
use clap::Parser;
use cli::{Cli, Cmd};

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let today = Local::now().date_naive();
    let day = |yesterday: bool| if yesterday { today - Duration::days(1) } else { today };

    if let Some(Cmd::External(args)) = &cli.command {
        return plugin(args);
    }

    let events = store::load()?;
    let goals = model::replay(&events);

    match cli.command {
        None | Some(Cmd::Status) => ui::status(&goals, today),
        Some(Cmd::New) => commands::new(&goals, today)?,
        Some(Cmd::Do { action, note, count, yesterday }) => {
            commands::log(&goals, action, count, note, day(yesterday))?
        }
        Some(Cmd::Got { id, total, evidence, yesterday }) => {
            commands::got(&goals, id, total, evidence, day(yesterday))?
        }
        Some(Cmd::Check { id, number, evidence, yesterday }) => {
            commands::check(&goals, id, number, evidence, day(yesterday))?
        }
        Some(Cmd::Cal { action, month }) => {
            let shown = match month {
                Some(m) => NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d")
                    .map_err(|_| "month must look like 2026-12")?,
                None => today,
            };
            cal::render(&goals, action.as_deref(), shown, today)
        }
        Some(Cmd::Move { id, date, reason }) => commands::shift(&goals, id, date, reason, today)?,
        Some(Cmd::Kill { id, reason }) => commands::kill(&goals, id, reason)?,
        Some(Cmd::Retro { id, text }) => commands::retro(&goals, id, text, today)?,
        Some(Cmd::History { id }) => ui::history(&events, id),
        Some(Cmd::Grave) => ui::graveyard(&goals),
        Some(Cmd::External(_)) => {}
    }
    Ok(())
}

/// `goal foo a b` runs `goal-foo a b`, with GOAL_FILE pointing at the log.
fn plugin(args: &[String]) -> Result<(), String> {
    let (name, rest) = args.split_first().ok_or("missing command")?;
    if name.contains(['/', '\\']) {
        return Err("invalid command name".into());
    }
    let status = std::process::Command::new(format!("goal-{name}"))
        .args(rest)
        .env("GOAL_FILE", store::path()?)
        .status()
        .map_err(|e| format!("unknown command '{name}' ({e}). Try: goal --help"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("goal-{name} failed"))
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{} {e}", console::style("error:").red().bold());
        std::process::exit(1);
    }
}