//! The two files people edit. Read fresh every time, so an edit shows up
//! without a restart.

use std::{collections::BTreeMap, env, fs, io::ErrorKind, path::PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// One tile. Besides its name it has either a website, an HDMI input, or a
/// program to run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct App {
    pub name: String,
    pub color: Option<String>,
    pub note: Option<String>,
    pub url: Option<String>,
    pub input: Option<u8>,
    pub run: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub devices: Vec<Device>,
}

/// An ESPHome box, such as the XIAO. Its buttons are found by asking it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    pub name: String,
    pub host: String,
    #[serde(default = "admin")]
    pub username: String,
    #[serde(default)]
    pub password: String,
    /// Names for its "Input 1", "Input 2" buttons, if it runs an HDMI switch.
    #[serde(default)]
    pub inputs: BTreeMap<u8, String>,
    /// The HDMI input this computer is plugged into.
    pub home_input: Option<u8>,
}

fn admin() -> String {
    "admin".into()
}

fn path(variable: &str, name: &str) -> PathBuf {
    env::var_os(variable).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config/couchcommander").join(name)
    })
}

pub fn apps() -> Result<Vec<App>> {
    #[derive(Deserialize)]
    struct File {
        apps: Vec<App>,
    }
    let text = match fs::read_to_string(path("COUCH_APPS", "apps.json")) {
        Err(e) if e.kind() == ErrorKind::NotFound => include_str!("../apps.json").into(),
        text => text.context("apps.json can't be read")?,
    };
    let file: File =
        serde_json::from_str(&text).map_err(|e| anyhow::anyhow!("apps.json has a mistake: {e}"))?;
    Ok(file.apps)
}

pub fn config() -> Result<Config> {
    match fs::read_to_string(path("COUCH_CONFIG", "config.json")) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Config::default()),
        text => serde_json::from_str(&text.context("config.json can't be read")?)
            .map_err(|e| anyhow::anyhow!("config.json has a mistake: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_files_are_valid() {
        let apps: serde_json::Value = serde_json::from_str(include_str!("../apps.json")).unwrap();
        for app in serde_json::from_value::<Vec<App>>(apps["apps"].clone()).unwrap() {
            let ways = [app.url.is_some(), app.input.is_some(), app.run.is_some()];
            assert_eq!(ways.iter().filter(|w| **w).count(), 1, "{}", app.name);
        }
        let config: Config = serde_json::from_str(include_str!("../config-example.json")).unwrap();
        assert_eq!(config.devices[0].inputs[&1], "Mini PC");
    }
}
