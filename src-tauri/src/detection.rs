use std::path::PathBuf;

use sysinfo::{ProcessesToUpdate, System};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub executable: Option<PathBuf>,
}

pub struct ProcessDetector {
    system: System,
}

impl ProcessDetector {
    pub fn new() -> Self {
        Self {
            system: System::new_all(),
        }
    }

    pub fn find_discord(&mut self) -> Option<ProcessInfo> {
        self.find_named("Discord.exe", false)
    }

    pub fn find_medal(&mut self) -> Option<ProcessInfo> {
        self.find_named("Medal.exe", false)
    }

    pub fn list_processes(&mut self) -> Vec<String> {
        self.system.refresh_processes(ProcessesToUpdate::All, true);
        let mut names: Vec<String> = self
            .system
            .processes()
            .values()
            .map(|process| process.name().to_string_lossy().into_owned())
            .collect();
        names.sort_by_key(|name| name.to_ascii_lowercase());
        names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        names
    }

    pub fn find_named(&mut self, name: &str, exclude_own: bool) -> Option<ProcessInfo> {
        self.system.refresh_processes(ProcessesToUpdate::All, true);
        let own_pid = std::process::id();
        self.system
            .processes()
            .iter()
            .filter(|(pid, process)| {
                !(exclude_own && pid.as_u32() == own_pid)
                    && process.name().to_string_lossy().eq_ignore_ascii_case(name)
            })
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().into_owned(),
                executable: process.exe().map(PathBuf::from),
            })
            .min_by_key(|process| process.pid)
    }
}

impl Default for ProcessDetector {
    fn default() -> Self {
        Self::new()
    }
}
