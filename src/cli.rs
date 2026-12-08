use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "goal", version, about = "Finite goals, measured by output.")]
#[command(after_help = "Leave out any argument and you'll be asked for it.")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Cmd>,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// Show active goals (default)
    Status,
    /// Create a goal, step by step
    New,
    /// Log output for an action
    Do {
        action: Option<String>,
        note: Vec<String>,
        #[arg(short = 'n', long, value_parser = clap::value_parser!(u32).range(1..=1000))]
        count: Option<u32>,
        /// Log for yesterday
        #[arg(short, long)]
        yesterday: bool,
    },
    /// Set the outcome total, with evidence
    Got {
        id: Option<u32>,
        total: Option<u32>,
        evidence: Vec<String>,
        #[arg(short, long)]
        yesterday: bool,
    },
    /// Tick a checkpoint
    Check {
        id: Option<u32>,
        number: Option<usize>,
        evidence: Vec<String>,
        #[arg(short, long)]
        yesterday: bool,
    },
    /// Month view of actions
    Cal {
        action: Option<String>,
        /// YYYY-MM
        #[arg(short, long)]
        month: Option<String>,
    },
    /// Move a deadline (once per goal)
    Move { id: Option<u32>, date: Option<String>, reason: Vec<String> },
    /// Abandon a goal, with a reason
    Kill { id: Option<u32>, reason: Vec<String> },
    /// Close an ended goal
    Retro { id: Option<u32>, text: Vec<String> },
    /// Everything you've logged
    History { id: Option<u32> },
    /// Closed goals
    Grave,
    #[command(external_subcommand)]
    External(Vec<String>),
}