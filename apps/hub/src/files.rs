//! The two files people edit, by hand or from a phone. Read fresh every time, so
//! an edit shows up without a restart.

use std::{collections::BTreeMap, env, fs, io::ErrorKind, path::PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use shared::AppEdit;
use url::Url;

/// One tile. Besides its name it has either a website, an HDMI input, or a
/// program to run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct App {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
struct AppsFile {
    apps: Vec<App>,
}

/// The tiles you start with.
const STARTERS: &str = include_str!("../apps.json");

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

pub fn path(variable: &str, name: &str) -> PathBuf {
    env::var_os(variable).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config/couchcommander").join(name)
    })
}

pub fn apps() -> Result<Vec<App>> {
    let text = match fs::read_to_string(path("COUCH_APPS", "apps.json")) {
        Err(e) if e.kind() == ErrorKind::NotFound => STARTERS.into(),
        text => text.context("apps.json can't be read")?,
    };
    let file: AppsFile =
        serde_json::from_str(&text).map_err(|e| anyhow::anyhow!("apps.json has a mistake: {e}"))?;
    Ok(file.apps)
}

/// Saves what a phone made of the home screen.
pub fn save_apps(edits: Vec<AppEdit>) -> Result<()> {
    let apps = edited(edits, &apps()?)?;
    let file = path("COUCH_APPS", "apps.json");
    let save = || -> Result<()> {
        fs::create_dir_all(file.parent().context("no folder")?)?;
        let new = file.with_extension("json.new");
        fs::write(&new, serde_json::to_string_pretty(&AppsFile { apps })? + "\n")?;
        Ok(fs::rename(new, &file)?) // all or nothing, if the power goes
    };
    save().map_err(|e| {
        eprintln!("hub: can't save {}: {e:#}", file.display());
        anyhow::anyhow!("The computer couldn't save that")
    })
}

/// Checks a phone's list and turns it into tiles. Errors are for the phone.
fn edited(edits: Vec<AppEdit>, now: &[App]) -> Result<Vec<App>> {
    let starters = serde_json::from_str::<AppsFile>(STARTERS)?.apps;
    if edits.is_empty() {
        bail!("Keep at least one app");
    }
    if edits.len() > 60 {
        bail!("That's too many apps");
    }
    let mut apps: Vec<App> = vec![];
    for edit in edits {
        let name = edit.name.split_whitespace().collect::<Vec<_>>().join(" ");
        if name.is_empty() || name.chars().count() > 30 {
            bail!("Give it a name of up to 30 letters");
        }
        if apps.iter().any(|a| a.name.to_lowercase() == name.to_lowercase()) {
            bail!("There's already an app called {name}");
        }
        let before = edit.was.and_then(|was| now.iter().chain(&starters).find(|a| a.name == was));
        let url = match edit.url {
            // Left alone, so whoever wrote it by hand knows best
            Some(url) if before.is_some_and(|b| b.url.as_ref() == Some(&url)) => Some(url),
            Some(url) => Some(web_address(&url)?),
            None => None,
        };
        let run = before.and_then(|b| b.run.clone()).filter(|_| url.is_none() && edit.input.is_none());
        match (&url, edit.input, &run) {
            (Some(_), None, None) | (None, Some(1..=5), None) | (None, None, Some(_)) => {}
            _ => bail!("{name} needs a web address or an input"),
        }
        let color = edit
            .color
            .filter(|c| c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()));
        let note = before.filter(|b| b.url == url && b.input == edit.input).and_then(|b| b.note.clone());
        apps.push(App { name, color, note, url, input: edit.input, run });
    }
    Ok(apps)
}

pub fn web_address(typed: &str) -> Result<String> {
    let typed = typed.trim();
    let url = if typed.contains("://") { typed.to_string() } else { format!("https://{typed}") };
    let good = url.len() <= 500
        && Url::parse(&url).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https") && url.host_str().is_some_and(|host| host.contains('.'))
        });
    if !good {
        bail!("That doesn't look like a web address");
    }
    Ok(url)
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

    fn site(name: &str, url: &str) -> AppEdit {
        AppEdit { name: name.into(), url: Some(url.into()), ..AppEdit::default() }
    }

    #[test]
    fn phones_can_arrange_apps_but_not_choose_programs() {
        let run = Some(vec!["game".to_string()]);
        let now = [
            App { name: "Game".into(), run: run.clone(), ..App::default() },
            App {
                name: "Disney+".into(),
                url: Some("https://d.com".into()),
                note: Some("Hi".into()),
                ..App::default()
            },
        ];
        let was = |was: &str, name: &str| AppEdit {
            was: Some(was.into()),
            name: name.into(),
            ..AppEdit::default()
        };

        let disney = AppEdit { url: Some("https://d.com".into()), ..was("Disney+", "Disney+") };
        let apps =
            edited(vec![disney, was("Game", " My   game "), site("Twitch", " twitch.tv ")], &now).unwrap();
        assert_eq!(apps.iter().map(|a| &a.name[..]).collect::<Vec<_>>(), ["Disney+", "My game", "Twitch"]);
        assert_eq!(apps[0].note.as_deref(), Some("Hi"));
        assert_eq!(apps[1].run, run, "renaming keeps the program");
        assert_eq!(apps[2].url.as_deref(), Some("https://twitch.tv"));

        // A removed starter can come back, program and all
        let back = edited(vec![was("GeForce NOW", "GeForce NOW")], &[]).unwrap();
        assert!(back[0].run.is_some());

        let refused = |edits| edited(edits, &now).unwrap_err().to_string();
        assert!(refused(vec![]).contains("at least one"));
        assert!(refused(vec![was("nothing", "New")]).contains("needs"));
        assert!(refused(vec![site("A", "a.com"), site("a", "b.com")]).contains("already"));
        assert!(refused(vec![site(" ", "a.com")]).contains("name"));
        for bad in ["javascript://a.b/%0aalert(1)", "file:///etc/passwd", "netflix", "", "https://"] {
            assert!(refused(vec![site("A", bad)]).contains("web address"), "{bad}");
        }
        assert!(refused(vec![AppEdit { input: Some(9), ..was("", "TV") }]).contains("needs"));
        let odd = AppEdit { color: Some("red;}".into()), ..site("A", "a.com") };
        assert_eq!(edited(vec![odd], &now).unwrap()[0].color, None);
    }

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
