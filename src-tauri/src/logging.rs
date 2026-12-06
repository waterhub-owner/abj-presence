use std::{
    collections::VecDeque,
    fmt::Write as _,
    fs::{self, OpenOptions},
    io::Write as _,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{Duration, SystemTime},
};

use chrono::{Local, SecondsFormat};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::config::LogLevel;

const MAX_BUFFERED_ENTRIES: usize = 1_000;
const LOG_RETENTION_DAYS: u64 = 14;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: u64,
    pub timestamp: String,
    pub level: LogLevel,
    pub component: String,
    pub message: String,
}

struct Logger {
    level: LogLevel,
    directory: PathBuf,
    entries: VecDeque<LogEntry>,
    next_id: u64,
    app: Option<AppHandle>,
}

static LOGGER: OnceLock<Mutex<Logger>> = OnceLock::new();

pub fn init(level: LogLevel, directory: PathBuf) -> Result<(), String> {
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    prune_old_logs(&directory);
    let logger = Logger {
        level,
        directory,
        entries: VecDeque::new(),
        next_id: 1,
        app: None,
    };
    match LOGGER.set(Mutex::new(logger)) {
        Ok(()) => Ok(()),
        Err(_) => {
            set_level(level);
            Ok(())
        }
    }
}

pub fn attach_app(app: AppHandle) {
    if let Some(lock) = LOGGER.get() {
        if let Ok(mut logger) = lock.lock() {
            logger.app = Some(app);
        }
    }
}

pub fn set_level(level: LogLevel) {
    if let Some(lock) = LOGGER.get() {
        if let Ok(mut logger) = lock.lock() {
            logger.level = level;
        }
    }
}

pub fn log(level: LogLevel, component: &str, message: impl Into<String>) {
    let Some(lock) = LOGGER.get() else {
        eprintln!("[{}] {component}: {}", level.label(), message.into());
        return;
    };
    let Ok(mut logger) = lock.lock() else {
        return;
    };
    if level.rank() > logger.level.rank() {
        return;
    }

    let now = Local::now();
    let id = logger.next_id;
    logger.next_id = logger.next_id.saturating_add(1);
    let entry = LogEntry {
        id,
        timestamp: now.to_rfc3339_opts(SecondsFormat::Millis, false),
        level,
        component: component.to_string(),
        message: message.into(),
    };

    logger.entries.push_front(entry.clone());
    while logger.entries.len() > MAX_BUFFERED_ENTRIES {
        logger.entries.pop_back();
    }

    if let Err(error) = append_to_file(&logger.directory, &now, &entry) {
        eprintln!("Could not write ABJ log: {error}");
    }

    let app = logger.app.clone();
    drop(logger);

    if let Some(app) = app {
        let _ = app.emit("abj://log", entry);
    }
}

pub fn warn(component: &str, message: impl Into<String>) {
    log(LogLevel::Warn, component, message);
}

pub fn info(component: &str, message: impl Into<String>) {
    log(LogLevel::Info, component, message);
}

pub fn debug(component: &str, message: impl Into<String>) {
    log(LogLevel::Debug, component, message);
}

pub fn entries(limit: usize) -> Vec<LogEntry> {
    LOGGER
        .get()
        .and_then(|lock| {
            lock.lock()
                .ok()
                .map(|logger| logger.entries.iter().take(limit).cloned().collect())
        })
        .unwrap_or_default()
}

pub fn clear() -> Result<(), String> {
    let Some(lock) = LOGGER.get() else {
        return Ok(());
    };
    let mut logger = lock
        .lock()
        .map_err(|_| "Log buffer is unavailable".to_string())?;
    logger.entries.clear();
    let directory = logger.directory.clone();
    drop(logger);

    if directory.exists() {
        for entry in fs::read_dir(&directory).map_err(|error| error.to_string())? {
            let entry = entry.map_err(|error| error.to_string())?;
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) == Some("log") {
                fs::remove_file(path).map_err(|error| error.to_string())?;
            }
        }
    }
    info("logging", "Log files cleared by the user");
    Ok(())
}

fn append_to_file(
    directory: &Path,
    now: &chrono::DateTime<Local>,
    entry: &LogEntry,
) -> std::io::Result<()> {
    fs::create_dir_all(directory)?;
    let path = directory.join(format!("abj-presence-{}.log", now.format("%Y-%m-%d")));
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    let mut line = String::new();
    let _ = writeln!(
        line,
        "[{}] {:5} {}: {}",
        now.format("%Y-%m-%d %H:%M:%S"),
        entry.level.label(),
        entry.component,
        entry.message
    );
    file.write_all(line.as_bytes())
}

fn prune_old_logs(directory: &Path) {
    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(LOG_RETENTION_DAYS * 24 * 60 * 60))
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("log") {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let Ok(modified) = metadata.modified() else {
            continue;
        };
        if modified < cutoff {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_line_contains_level_component_and_message() {
        let now = Local::now();
        let entry = LogEntry {
            id: 1,
            timestamp: now.to_rfc3339(),
            level: LogLevel::Warn,
            component: "discord".into(),
            message: "pipe not found".into(),
        };
        let mut line = String::new();
        let _ = writeln!(
            line,
            "[{}] {:5} {}: {}",
            now.format("%Y-%m-%d %H:%M:%S"),
            entry.level.label(),
            entry.component,
            entry.message
        );
        assert!(line.contains("WARN"));
        assert!(line.contains("discord: pipe not found"));
    }
}
