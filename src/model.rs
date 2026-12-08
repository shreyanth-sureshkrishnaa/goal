use chrono::NaiveDate as Date;
use serde::{Deserialize, Serialize};

pub const MAX_ACTIVE: usize = 4;

#[derive(Serialize, Deserialize, Clone)]
pub struct Action {
    pub name: String,
    pub target: u32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Checkpoint {
    pub name: String,
    pub due: Date,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Spec {
    pub title: String,
    pub start: Date,
    pub deadline: Date,
    pub outcome: String,
    pub target: u32,
    pub why: String,
    pub risk: String,
    pub actions: Vec<Action>,
    pub checkpoints: Vec<Checkpoint>,
}

/// One line in the log. State is never stored, only replayed.
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    New { id: u32, spec: Spec },
    Do { id: u32, action: String, n: u32, date: Date, note: String },
    Got { id: u32, total: u32, date: Date, evidence: String },
    Check { id: u32, index: usize, date: Date, evidence: String },
    Move { id: u32, deadline: Date, reason: String },
    Kill { id: u32, reason: String },
    Retro { id: u32, text: String },
}

pub struct Goal {
    pub id: u32,
    pub spec: Spec,
    pub original_deadline: Date,
    pub got: u32,
    pub done: Vec<(String, u32, Date)>,
    pub checked: Vec<usize>,
    pub killed: Option<String>,
    pub retro: Option<String>,
}

impl Goal {
    /// Active goals hold a slot, including ended ones awaiting a retro.
    pub fn active(&self) -> bool {
        self.killed.is_none() && self.retro.is_none()
    }
    pub fn hit(&self) -> bool {
        self.got >= self.spec.target
    }
    pub fn ended(&self, today: Date) -> bool {
        self.hit() || today > self.spec.deadline
    }
    pub fn count(&self, action: &str) -> u32 {
        self.done.iter().filter(|d| d.0 == action).map(|d| d.1).sum()
    }
}

pub fn replay(events: &[Event]) -> Vec<Goal> {
    let mut goals: Vec<Goal> = Vec::new();
    for e in events {
        if let Event::New { id, spec } = e {
            goals.push(Goal {
                id: *id,
                original_deadline: spec.deadline,
                spec: spec.clone(),
                got: 0,
                done: vec![],
                checked: vec![],
                killed: None,
                retro: None,
            });
            continue;
        }
        let id = match e {
            Event::New { id, .. } | Event::Do { id, .. } | Event::Got { id, .. }
            | Event::Check { id, .. } | Event::Move { id, .. } | Event::Kill { id, .. }
            | Event::Retro { id, .. } => *id,
        };
        let Some(g) = goals.iter_mut().find(|g| g.id == id) else { continue };
        match e {
            Event::Do { action, n, date, .. } => g.done.push((action.clone(), *n, *date)),
            Event::Got { total, .. } => g.got = *total,
            Event::Check { index, .. } => g.checked.push(*index),
            Event::Move { deadline, .. } => g.spec.deadline = *deadline,
            Event::Kill { reason, .. } => g.killed = Some(reason.clone()),
            Event::Retro { text, .. } => g.retro = Some(text.clone()),
            Event::New { .. } => {}
        }
    }
    goals
}