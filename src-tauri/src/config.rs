use std::{
    env, fmt, fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MIN_INTERVAL_MS: u64 = 1_000;
pub const MAX_INTERVAL_MS: u64 = 60_000;
pub const MAX_DISCORD_TEXT: usize = 128;
pub const MAX_IMAGE_KEY: usize = 256;
pub const MAX_SERVER_URL: usize = 512;
pub const MAX_SERVER_LABEL: usize = 64;
pub const LEGACY_DATA_DIR_NAME: &str = "Darner Presence";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub fn rank(self) -> u8 {
        match self {
            Self::Error => 0,
            Self::Warn => 1,
            Self::Info => 2,
            Self::Debug => 3,
            Self::Trace => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
            Self::Trace => "TRACE",
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiscordConfig {
    pub application_id: String,
    pub activity_name: String,
    pub details: String,
    pub state: String,
    pub large_image: String,
    pub large_text: String,
    pub small_image: String,
    pub small_text: String,
    pub show_timestamp: bool,
    pub server_url: String,
    pub server_label: String,
}

impl Default for DiscordConfig {
    fn default() -> Self {
        Self {
            application_id: String::new(),
            activity_name: "ABJ".into(),
            details: "Playing with ABJ".into(),
            state: "Rich Presence active".into(),
            large_image: String::new(),
            large_text: String::new(),
            small_image: String::new(),
            small_text: String::new(),
            show_timestamp: true,
            server_url: String::new(),
            server_label: "Join server".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DetectionConfig {
    pub interval_ms: u64,
    pub auto_detection: bool,
}

impl Default for DetectionConfig {
    fn default() -> Self {
        Self {
            interval_ms: 2_000,
            auto_detection: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CaptureConfig {
    pub auto_start_session: bool,
    pub prefer_medal: bool,
    pub capture_mode: String,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            auto_start_session: true,
            prefer_medal: true,
            capture_mode: "auto".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GameIdentityConfig {
    pub enabled: bool,
    pub identity_id: String,
    pub game_name: String,
    pub process_name: String,
    pub discord: DiscordConfig,
    pub capture: CaptureConfig,
}

impl Default for GameIdentityConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            identity_id: "abj.gta6".into(),
            game_name: "Grand Theft Auto VI".into(),
            process_name: "game_scarlett_master.exe".into(),
            discord: DiscordConfig {
                application_id: String::new(),
                activity_name: "Grand Theft Auto VI".into(),
                details: "Playing Grand Theft Auto VI".into(),
                state: "Vice City, Leonida".into(),
                large_image: String::new(),
                large_text: "Grand Theft Auto VI".into(),
                small_image: String::new(),
                small_text: "Tracked by ABJ".into(),
                show_timestamp: true,
                server_url: String::new(),
                server_label: "Join server".into(),
            },
            capture: CaptureConfig::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppearanceConfig {
    pub accent: String,
    pub reduced_effects: bool,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            accent: "#ff4fd8".into(),
            reduced_effects: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    #[default]
    Es,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    pub discord: DiscordConfig,
    pub detection: DetectionConfig,
    pub game_identity: GameIdentityConfig,
    pub appearance: AppearanceConfig,
    pub language: Language,
    pub presence_enabled: bool,
    pub minimize_to_tray: bool,
    pub start_with_windows: bool,
    pub launch_minimized: bool,
    pub log_level: LogLevel,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            discord: DiscordConfig::default(),
            detection: DetectionConfig::default(),
            game_identity: GameIdentityConfig::default(),
            appearance: AppearanceConfig::default(),
            language: Language::default(),
            presence_enabled: true,
            minimize_to_tray: true,
            start_with_windows: false,
            launch_minimized: false,
            log_level: LogLevel::Info,
        }
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ConfigError {
    #[error("Application ID must contain 17 to 20 digits")]
    InvalidApplicationId,
    #[error("{0} is too long")]
    TextTooLong(&'static str),
    #[error("{0} contains invalid control characters")]
    InvalidImageKey(&'static str),
    #[error("Detection interval must be between {MIN_INTERVAL_MS} and {MAX_INTERVAL_MS} ms")]
    InvalidInterval,
    #[error("{0} is required for the game identity")]
    InvalidIdentity(&'static str),
    #[error("The monitored process must be an executable name such as game_scarlett_master.exe")]
    InvalidProcessName,
    #[error("The server link must be a valid https:// URL (max 512 characters)")]
    InvalidServerUrl,
    #[error("The accent color must use the #RRGGBB format")]
    InvalidAccent,
}

impl AppConfig {
    pub fn normalized(mut self) -> Result<Self, ConfigError> {
        self.discord.application_id = self.discord.application_id.trim().to_string();
        self.discord.activity_name = self.discord.activity_name.trim().to_string();
        self.discord.details = self.discord.details.trim().to_string();
        self.discord.state = self.discord.state.trim().to_string();
        self.discord.large_image = self.discord.large_image.trim().to_string();
        self.discord.large_text = self.discord.large_text.trim().to_string();
        self.discord.small_image = self.discord.small_image.trim().to_string();
        self.discord.small_text = self.discord.small_text.trim().to_string();
        self.discord.server_url = self.discord.server_url.trim().to_string();
        self.discord.server_label = self.discord.server_label.trim().to_string();
        self.detection.interval_ms = self
            .detection
            .interval_ms
            .clamp(MIN_INTERVAL_MS, MAX_INTERVAL_MS);

        let identity = &mut self.game_identity;
        identity.identity_id = identity.identity_id.trim().to_string();
        identity.game_name = identity.game_name.trim().to_string();
        identity.process_name = identity.process_name.trim().to_string();
        identity.discord.application_id = identity.discord.application_id.trim().to_string();
        identity.discord.activity_name = identity.discord.activity_name.trim().to_string();
        identity.discord.details = identity.discord.details.trim().to_string();
        identity.discord.state = identity.discord.state.trim().to_string();
        identity.discord.large_image = identity.discord.large_image.trim().to_string();
        identity.discord.large_text = identity.discord.large_text.trim().to_string();
        identity.discord.small_image = identity.discord.small_image.trim().to_string();
        identity.discord.small_text = identity.discord.small_text.trim().to_string();
        identity.discord.server_url = identity.discord.server_url.trim().to_string();
        identity.discord.server_label = identity.discord.server_label.trim().to_string();
        if !matches!(
            identity.capture.capture_mode.as_str(),
            "auto" | "medal" | "desktop"
        ) {
            identity.capture.capture_mode = "auto".into();
        }

        self.appearance.accent = self.appearance.accent.trim().to_lowercase();
        if self.appearance.accent.is_empty() {
            self.appearance.accent = AppearanceConfig::default().accent;
        }

        self.validate()?;
        Ok(self)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        let id = &self.discord.application_id;
        if !id.is_empty()
            && (!id.chars().all(|character| character.is_ascii_digit())
                || !(17..=20).contains(&id.len()))
        {
            return Err(ConfigError::InvalidApplicationId);
        }

        for (value, label) in [
            (&self.discord.activity_name, "Activity name"),
            (&self.discord.details, "Details"),
            (&self.discord.state, "State"),
            (&self.discord.large_text, "Large image text"),
            (&self.discord.small_text, "Small image text"),
        ] {
            if value.chars().count() > MAX_DISCORD_TEXT {
                return Err(ConfigError::TextTooLong(label));
            }
        }

        for (value, label) in [
            (&self.discord.large_image, "Large image key"),
            (&self.discord.small_image, "Small image key"),
        ] {
            if value.chars().count() > MAX_IMAGE_KEY
                || value.chars().any(|character| character.is_control())
            {
                return Err(ConfigError::InvalidImageKey(label));
            }
        }

        validate_server_link(&self.discord)?;

        if !(MIN_INTERVAL_MS..=MAX_INTERVAL_MS).contains(&self.detection.interval_ms) {
            return Err(ConfigError::InvalidInterval);
        }

        let identity = &self.game_identity;
        if identity.identity_id.is_empty() {
            return Err(ConfigError::InvalidIdentity("Identity identifier"));
        }
        if identity.game_name.is_empty() {
            return Err(ConfigError::InvalidIdentity("Game name"));
        }
        if identity.process_name.is_empty()
            || !identity.process_name.ends_with(".exe")
            || identity
                .process_name
                .chars()
                .any(|character| character.is_control() || matches!(character, '/' | '\\' | ':'))
        {
            return Err(ConfigError::InvalidProcessName);
        }

        let id = &identity.discord.application_id;
        if !id.is_empty()
            && (!id.chars().all(|character| character.is_ascii_digit())
                || !(17..=20).contains(&id.len()))
        {
            return Err(ConfigError::InvalidApplicationId);
        }
        for (value, label) in [
            (&identity.discord.large_image, "Game large image key"),
            (&identity.discord.small_image, "Game small image key"),
        ] {
            if value.chars().count() > MAX_IMAGE_KEY
                || value.chars().any(|character| character.is_control())
            {
                return Err(ConfigError::InvalidImageKey(label));
            }
        }

        for (value, label) in [
            (&identity.discord.activity_name, "Game activity name"),
            (&identity.discord.details, "Game details"),
            (&identity.discord.state, "Game state"),
            (&identity.discord.large_text, "Game large image text"),
            (&identity.discord.small_text, "Game small image text"),
        ] {
            if value.chars().count() > MAX_DISCORD_TEXT {
                return Err(ConfigError::TextTooLong(label));
            }
        }

        validate_server_link(&identity.discord)?;

        if !is_valid_accent(&self.appearance.accent) {
            return Err(ConfigError::InvalidAccent);
        }

        Ok(())
    }
}

fn is_valid_accent(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|byte| byte.is_ascii_hexdigit())
}

fn validate_server_link(discord: &DiscordConfig) -> Result<(), ConfigError> {
    if !discord.server_url.is_empty()
        && (!discord.server_url.starts_with("https://")
            || discord.server_url.chars().count() > MAX_SERVER_URL
            || discord.server_url.chars().any(char::is_whitespace))
    {
        return Err(ConfigError::InvalidServerUrl);
    }
    if discord.server_label.chars().count() > MAX_SERVER_LABEL {
        return Err(ConfigError::TextTooLong("Server button label"));
    }
    Ok(())
}

pub fn data_dir() -> PathBuf {
    env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("ABJ")
}

pub fn legacy_data_dir() -> PathBuf {
    env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join(LEGACY_DATA_DIR_NAME)
}

/// Migrates configuration and logs from the previous product name exactly once.
/// The legacy directory is preserved; nothing is deleted.
pub fn migrate_legacy_data() -> Option<String> {
    let legacy = legacy_data_dir();
    let legacy_config = legacy.join("config.json");
    if config_path().exists() || !legacy_config.exists() {
        return None;
    }

    let contents = match fs::read_to_string(&legacy_config) {
        Ok(contents) => contents,
        Err(error) => {
            return Some(format!(
                "Could not read the legacy configuration at {}: {error}",
                legacy_config.display()
            ))
        }
    };
    let mut config: AppConfig = match serde_json::from_str(&contents) {
        Ok(config) => config,
        Err(error) => {
            return Some(format!(
                "The legacy configuration could not be parsed: {error}. Defaults will be used."
            ))
        }
    };

    let process = config.game_identity.process_name.to_ascii_lowercase();
    if process == "darner.exe" || process == "abj.exe" {
        config.game_identity.process_name = GameIdentityConfig::default().process_name;
    }
    if config.game_identity.identity_id == "darner.gta6" {
        config.game_identity.identity_id = "abj.gta6".into();
    }

    if let Err(error) = save_to(&config_path(), &config) {
        return Some(format!(
            "Could not migrate the legacy configuration: {error}"
        ));
    }

    let legacy_logs = legacy.join("logs");
    if legacy_logs.is_dir() {
        let _ = fs::create_dir_all(log_dir());
        if let Ok(entries) = fs::read_dir(&legacy_logs) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|extension| extension.to_str()) == Some("log") {
                    let _ = fs::copy(&path, log_dir().join(entry.file_name()));
                }
            }
        }
    }

    Some(format!(
        "Configuration migrated from {} to {}",
        legacy.display(),
        data_dir().display()
    ))
}

pub fn log_dir() -> PathBuf {
    data_dir().join("logs")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn ensure_directories() -> std::io::Result<()> {
    fs::create_dir_all(data_dir())?;
    fs::create_dir_all(log_dir())?;
    Ok(())
}

pub fn load() -> (AppConfig, Option<String>) {
    let path = config_path();
    match load_from(&path) {
        Ok(Some(config)) => (config, None),
        Ok(None) => (AppConfig::default(), None),
        Err(error) => (
            AppConfig::default(),
            Some(format!(
                "Could not load {}: {error}. Defaults will be used.",
                path.display()
            )),
        ),
    }
}

pub fn load_from(path: &Path) -> Result<Option<AppConfig>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let config: AppConfig = serde_json::from_str(&contents).map_err(|error| error.to_string())?;
    config
        .normalized()
        .map(Some)
        .map_err(|error| error.to_string())
}

pub fn save(config: &AppConfig) -> Result<(), String> {
    save_to(&config_path(), config)
}

pub fn save_to(path: &Path, config: &AppConfig) -> Result<(), String> {
    let config = config
        .clone()
        .normalized()
        .map_err(|error| error.to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_vec_pretty(&config).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, &contents).map_err(|error| error.to_string())?;
    if path.exists() {
        fs::remove_file(path).map_err(|error| error.to_string())?;
    }
    fs::rename(&temporary, path).map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_config() -> AppConfig {
        AppConfig {
            discord: DiscordConfig {
                application_id: "123456789012345678".into(),
                ..DiscordConfig::default()
            },
            ..AppConfig::default()
        }
    }

    #[test]
    fn defaults_are_valid() {
        assert!(AppConfig::default().validate().is_ok());
    }

    #[test]
    fn rejects_non_numeric_application_id() {
        let mut config = valid_config();
        config.discord.application_id = "not-an-id".into();
        assert_eq!(config.validate(), Err(ConfigError::InvalidApplicationId));
    }

    #[test]
    fn rejects_short_application_id() {
        let mut config = valid_config();
        config.discord.application_id = "1234".into();
        assert_eq!(config.validate(), Err(ConfigError::InvalidApplicationId));
    }

    #[test]
    fn accepts_empty_application_id_for_partial_configuration() {
        let mut config = valid_config();
        config.discord.application_id.clear();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn clamps_detection_interval() {
        let mut config = AppConfig::default();
        config.detection.interval_ms = 50;
        let normalized = config.normalized().unwrap();
        assert_eq!(normalized.detection.interval_ms, MIN_INTERVAL_MS);

        config = AppConfig::default();
        config.detection.interval_ms = 999_999;
        let normalized = config.normalized().unwrap();
        assert_eq!(normalized.detection.interval_ms, MAX_INTERVAL_MS);
    }

    #[test]
    fn rejects_oversized_details() {
        let mut config = valid_config();
        config.discord.details = "x".repeat(MAX_DISCORD_TEXT + 1);
        assert_eq!(config.validate(), Err(ConfigError::TextTooLong("Details")));
    }

    #[test]
    fn round_trips_through_disk() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.json");
        let config = valid_config();
        save_to(&path, &config).unwrap();
        assert_eq!(load_from(&path).unwrap(), Some(config));
    }

    #[test]
    fn rejects_invalid_accent_colors() {
        let mut config = valid_config();
        config.appearance.accent = "magenta".into();
        assert_eq!(config.validate(), Err(ConfigError::InvalidAccent));
        config.appearance.accent = "#12345".into();
        assert_eq!(config.validate(), Err(ConfigError::InvalidAccent));
        config.appearance.accent = "#22d3ee".into();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn normalizes_the_accent_color() {
        let mut config = AppConfig::default();
        config.appearance.accent = "  #22D3EE ".into();
        let normalized = config.clone().normalized().unwrap();
        assert_eq!(normalized.appearance.accent, "#22d3ee");

        config.appearance.accent.clear();
        let normalized = config.normalized().unwrap();
        assert_eq!(normalized.appearance.accent, "#ff4fd8");
    }

    #[test]
    fn missing_file_returns_none() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            load_from(&directory.path().join("missing.json")).unwrap(),
            None
        );
    }
}
