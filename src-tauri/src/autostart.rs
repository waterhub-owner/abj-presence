use std::{env, path::Path};

use serde::Serialize;

const VALUE_NAME: &str = "ABJ";
const LEGACY_VALUE_NAME: &str = "Darner Presence";

#[cfg(windows)]
pub fn cleanup_legacy() {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey_with_flags(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        winreg::enums::KEY_SET_VALUE,
    ) {
        match key.delete_value(LEGACY_VALUE_NAME) {
            Ok(()) => crate::logging::info("autostart", "Removed the legacy startup entry"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => crate::logging::warn(
                "autostart",
                format!("Could not remove the legacy startup entry: {error}"),
            ),
        }
    }
}

#[cfg(not(windows))]
pub fn cleanup_legacy() {}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutostartStatus {
    pub enabled: bool,
    pub supported: bool,
    pub command: Option<String>,
}

pub fn quote_command(path: &Path) -> String {
    format!("\"{}\"", path.display())
}

#[cfg(windows)]
pub fn status() -> AutostartStatus {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let command = hkcu
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .and_then(|key| key.get_value::<String, _>(VALUE_NAME))
        .ok();
    AutostartStatus {
        enabled: command
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty()),
        supported: true,
        command,
    }
}

#[cfg(not(windows))]
pub fn status() -> AutostartStatus {
    AutostartStatus {
        enabled: false,
        supported: false,
        command: None,
    }
}

#[cfg(windows)]
pub fn set_enabled(enabled: bool) -> Result<AutostartStatus, String> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .map_err(|error| error.to_string())?;

    if enabled {
        let executable = env::current_exe().map_err(|error| error.to_string())?;
        key.set_value(VALUE_NAME, &quote_command(&executable))
            .map_err(|error| error.to_string())?;
    } else {
        match key.delete_value(VALUE_NAME) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }

    Ok(status())
}

#[cfg(not(windows))]
pub fn set_enabled(_enabled: bool) -> Result<AutostartStatus, String> {
    Ok(status())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_paths_with_spaces() {
        let command = quote_command(Path::new(r"C:\Program Files\ABJ\ABJ.exe"));
        assert_eq!(command, r#""C:\Program Files\ABJ\ABJ.exe""#);
    }
}
