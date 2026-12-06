use std::{env, fs, path::PathBuf, time::Duration};

use serde::Serialize;
use serde_json::Value;

const API_LATEST: &str = "https://api.github.com/repos/waterhub-owner/abj-presence/releases/latest";
const DOWNLOAD_PREFIX: &str = "https://github.com/waterhub-owner/abj-presence/releases/download/";
const USER_AGENT: &str = "ABJ-Updater";
const MAX_INSTALLER_BYTES: u64 = 200 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub notes: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub published_at: Option<String>,
}

pub fn parse_version(value: &str) -> Vec<u64> {
    value
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let latest = parse_version(latest);
    let current = parse_version(current);
    for index in 0..latest.len().max(current.len()) {
        let left = latest.get(index).copied().unwrap_or(0);
        let right = current.get(index).copied().unwrap_or(0);
        if left != right {
            return left > right;
        }
    }
    false
}

pub fn parse_release(current: &str, release: &Value) -> UpdateInfo {
    let tag = release
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let latest_version = tag.trim_start_matches(['v', 'V']).to_string();
    let assets = release
        .get("assets")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let installer = assets.iter().find(|asset| {
        let name = asset
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        name.starts_with("ABJ-Setup") && name.ends_with(".exe")
    });
    let asset_name = installer
        .and_then(|asset| asset.get("name"))
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let asset_url = installer
        .and_then(|asset| asset.get("browser_download_url"))
        .and_then(Value::as_str)
        .map(ToString::to_string);

    UpdateInfo {
        current_version: current.to_string(),
        latest_version: latest_version.clone(),
        update_available: !latest_version.is_empty() && is_newer(&latest_version, current),
        release_url: release
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        notes: release
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .chars()
            .take(4000)
            .collect(),
        asset_name,
        asset_url,
        published_at: release
            .get("published_at")
            .and_then(Value::as_str)
            .map(ToString::to_string),
    }
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|error| format!("Could not create the HTTP client: {error}"))
}

pub fn check(current: &str) -> Result<UpdateInfo, String> {
    let response = client()?
        .get(API_LATEST)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|error| format!("Could not contact GitHub: {error}"))?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err("No public release has been published yet.".into());
    }
    let response = response
        .error_for_status()
        .map_err(|error| format!("GitHub returned an error: {error}"))?;
    let release: Value = response
        .json()
        .map_err(|error| format!("Could not read the GitHub response: {error}"))?;
    Ok(parse_release(current, &release))
}

fn validate_installer_url(url: &str, name: &str) -> Result<(), String> {
    if !url.starts_with(DOWNLOAD_PREFIX) {
        return Err("The installer URL does not belong to the ABJ repository.".into());
    }
    if !name.starts_with("ABJ-Setup")
        || !name.ends_with(".exe")
        || !name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
    {
        return Err("The installer asset name is not valid.".into());
    }
    Ok(())
}

pub fn download(url: &str, name: &str) -> Result<PathBuf, String> {
    validate_installer_url(url, name)?;
    let response = client()?
        .get(url)
        .send()
        .map_err(|error| format!("Could not download the update: {error}"))?
        .error_for_status()
        .map_err(|error| format!("GitHub rejected the download: {error}"))?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_INSTALLER_BYTES)
    {
        return Err("The installer is larger than the allowed limit.".into());
    }
    let bytes = response
        .bytes()
        .map_err(|error| format!("Could not read the installer: {error}"))?;
    if bytes.len() < 2 || &bytes[0..2] != b"MZ" {
        return Err("The downloaded file is not a Windows executable.".into());
    }

    let directory = env::temp_dir().join("ABJ-Update");
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = directory.join(name);
    fs::write(&path, &bytes).map_err(|error| error.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn compares_versions_numerically() {
        assert!(is_newer("1.0.1", "1.0.0"));
        assert!(!is_newer("v1.2.0", "1.10.0"));
        assert!(is_newer("1.10.0", "1.2.0"));
        assert!(is_newer("2.0.0", "1.99.99"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0.0", "1.0.1"));
        assert!(!is_newer("v1.0", "1.0.0"));
    }

    #[test]
    fn parses_versions_with_prefixes_and_suffixes() {
        assert_eq!(parse_version("v1.2.3"), vec![1, 2, 3]);
        assert_eq!(parse_version("1.2.3-beta.4"), vec![1, 2, 3, 4]);
        assert_eq!(parse_version("junk"), Vec::<u64>::new());
    }

    #[test]
    fn parses_a_github_release() {
        let release = json!({
            "tag_name": "v1.2.0",
            "html_url": "https://github.com/waterhub-owner/abj-presence/releases/tag/v1.2.0",
            "body": "Notes",
            "published_at": "2026-12-06T00:00:00Z",
            "assets": [
                { "name": "ABJ-Setup-1.2.0.exe", "browser_download_url": "https://github.com/waterhub-owner/abj-presence/releases/download/v1.2.0/ABJ-Setup-1.2.0.exe" },
                { "name": "ABJ-1.2.0-portable.zip", "browser_download_url": "https://github.com/waterhub-owner/abj-presence/releases/download/v1.2.0/ABJ-1.2.0-portable.zip" }
            ]
        });
        let info = parse_release("1.1.0", &release);
        assert!(info.update_available);
        assert_eq!(info.latest_version, "1.2.0");
        assert_eq!(info.asset_name.as_deref(), Some("ABJ-Setup-1.2.0.exe"));
        assert!(info
            .asset_url
            .as_deref()
            .unwrap()
            .ends_with("ABJ-Setup-1.2.0.exe"));
    }

    #[test]
    fn same_version_is_not_an_update() {
        let release = json!({ "tag_name": "v1.0.0", "assets": [] });
        let info = parse_release("1.0.0", &release);
        assert!(!info.update_available);
        assert!(info.asset_name.is_none());
    }

    #[test]
    fn rejects_installer_urls_outside_the_repository() {
        assert!(
            validate_installer_url("https://evil.example/ABJ-Setup.exe", "ABJ-Setup.exe").is_err()
        );
        assert!(validate_installer_url(
            "https://github.com/other/repo/releases/download/v1/ABJ-Setup.exe",
            "ABJ-Setup.exe"
        )
        .is_err());
        assert!(validate_installer_url(
            "https://github.com/waterhub-owner/abj-presence/releases/download/v1/ABJ-Setup.exe",
            "ABJ-Setup.exe"
        )
        .is_ok());
    }

    #[test]
    fn rejects_suspicious_asset_names() {
        assert!(validate_installer_url(
            "https://github.com/waterhub-owner/abj-presence/releases/download/v1/x.exe",
            "x.exe"
        )
        .is_err());
        assert!(validate_installer_url(
            "https://github.com/waterhub-owner/abj-presence/releases/download/v1/ABJ-Setup.exe",
            "ABJ-Setup.exe:evil"
        )
        .is_err());
    }
}
