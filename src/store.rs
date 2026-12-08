use crate::model::Event;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

pub fn path() -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("GOAL_FILE") {
        return Ok(p.into());
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("set GOAL_FILE or HOME")?;
    Ok(PathBuf::from(home).join(".goal.jsonl"))
}

pub fn load() -> Result<Vec<Event>, String> {
    let text = match fs::read_to_string(path()?) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e.to_string()),
    };
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| serde_json::from_str(l).map_err(|e| format!("log line {}: {e}", i + 1)))
        .collect()
}

pub fn append(event: &Event) -> Result<(), String> {
    let line = serde_json::to_string(event).map_err(|e| e.to_string())?;
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path()?)
        .map_err(|e| e.to_string())?;
    writeln!(f, "{line}").map_err(|e| e.to_string())
}