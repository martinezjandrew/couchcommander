//! What was watched and how far, for Continue watching. It stays on this
//! computer, in one file, and only holds what isn't finished.

use std::{fs, io::Write, os::unix::fs::OpenOptionsExt};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::files;

const KEEP: usize = 30;
/// Seconds. Anything shorter is a trailer, an ad or a clip.
const SHORTEST: f64 = 5.0 * 60.0;
const LONGEST: f64 = 24.0 * 3600.0;
/// Seconds of watching before something new counts.
const INTERESTED: f64 = 120.0;

/// What the add-on says about a video that is playing.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Playing {
    /// Its address without extras, the same every time.
    pub id: String,
    /// The address that opens it where it was.
    pub url: String,
    pub host: String,
    pub title: String,
    pub detail: String,
    pub picture: String,
    /// False if the title is only what the page calls itself.
    pub certain: bool,
    pub series: bool,
    /// The page it was opened from, often the show's.
    pub before: Option<String>,
    pub watched: f64,
    pub position: f64,
    pub length: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Watched {
    pub id: String,
    pub url: String,
    pub host: String,
    pub title: String,
    pub detail: String,
    pub picture: Option<String>,
    /// From 0 to 1.
    pub progress: f32,
    pub certain: bool,
    pub series: bool,
    pub before: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct History {
    pub on: bool,
    pub items: Vec<Watched>,
}

impl Default for History {
    fn default() -> Self {
        Self { on: true, items: vec![] }
    }
}

impl History {
    pub fn load() -> Self {
        let text = fs::read_to_string(files::path("COUCH_HISTORY", "history.json"));
        text.ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let file = files::path("COUCH_HISTORY", "history.json");
        fs::create_dir_all(file.parent().context("no folder")?)?;
        let new = file.with_extension("json.new");
        let mut out =
            fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&new)?;
        out.write_all(serde_json::to_string_pretty(self)?.as_bytes())?;
        Ok(fs::rename(new, file)?)
    }

    /// True if this changed anything.
    pub fn saw(&mut self, video: Playing) -> bool {
        let sound = (SHORTEST..LONGEST).contains(&video.length) && (0.0..=LONGEST).contains(&video.position);
        if !self.on || !sound || !is_web(&video.url) {
            return false;
        }
        let short = |text: &str, n: usize| text.trim().chars().take(n).collect::<String>();
        let (mut title, mut detail) = (short(&video.title, 120), short(&video.detail, 120));
        let before = self.items.iter().find(|w| w.id == video.id).cloned();
        // A video we know can start at zero before the site jumps to where it was
        if video.watched < if before.is_some() { 10.0 } else { INTERESTED } {
            return false;
        }
        if let Some(before) = &before
            && (title.is_empty() || before.certain && !video.certain)
        {
            (title, detail) = (before.title.clone(), before.detail.clone());
        }
        // Another episode takes the place of the last one
        let same_show = |w: &Watched| w.host == video.host && !title.is_empty() && w.title == title;
        self.items.retain(|w| w.id != video.id && !same_show(w));

        let mut now = Watched {
            id: video.id,
            url: video.url,
            host: video.host,
            picture: Some(video.picture).filter(|p| p.starts_with("https://") && p.len() < 2000),
            progress: (video.position / video.length).min(1.0) as f32,
            certain: video.certain || before.as_ref().is_some_and(|b| b.certain),
            series: video.series || before.as_ref().is_some_and(|b| b.series),
            before: video.before.filter(|page| is_web(page)),
            title,
            detail,
        };
        if let Some(before) = before {
            now.picture = now.picture.or(before.picture);
            now.before = now.before.or(before.before);
        }
        if now.progress > 0.95 {
            // Done. The next episode is probably on the page this came from.
            match now.before.clone().filter(|_| now.series) {
                Some(page) => {
                    now.url = page;
                    now.detail = "Next episode".into();
                    now.progress = 0.0;
                }
                None => return true,
            }
        }
        self.items.insert(0, now);
        self.items.truncate(KEEP);
        true
    }
}

fn is_web(url: &str) -> bool {
    url.len() < 2000 && Url::parse(url).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn episode(n: u8, minute: f64) -> Playing {
        Playing {
            id: format!("https://tv.com/watch/{n}"),
            url: format!("https://tv.com/watch/{n}"),
            host: "tv.com".into(),
            title: "Show".into(),
            detail: format!("E{n}"),
            picture: "https://tv.com/p.jpg".into(),
            certain: true,
            series: true,
            before: Some("https://tv.com/show".into()),
            watched: 200.0,
            position: minute * 60.0,
            length: 50.0 * 60.0,
        }
    }
    fn list(history: &History) -> Vec<(&str, &str, f32)> {
        history.items.iter().map(|w| (&w.title[..], &w.detail[..], w.progress)).collect()
    }

    #[test]
    fn remembers_what_is_worth_it() {
        let mut history = History::default();
        assert!(!history.saw(Playing { watched: 60.0, ..episode(1, 1.0) }), "only just started");
        assert!(!history.saw(Playing { length: 100.0, position: 50.0, ..episode(1, 1.0) }), "a trailer");
        assert!(!history.saw(Playing { length: f64::NAN, ..episode(1, 1.0) }));
        assert!(!history.saw(Playing { url: "javascript:alert(1)".into(), ..episode(1, 1.0) }));
        assert!(history.saw(episode(1, 25.0)));
        assert_eq!(list(&history), [("Show", "E1", 0.5)]);

        assert!(!history.saw(Playing { watched: 5.0, ..episode(1, 0.0) }), "the site hasn't jumped yet");
        assert!(history.saw(Playing {
            watched: 10.0,
            title: "".into(),
            detail: "".into(),
            ..episode(1, 30.0)
        }));
        assert_eq!(list(&history), [("Show", "E1", 0.6)], "keeps the title it knew");

        history.on = false;
        assert!(!history.saw(episode(2, 25.0)));
    }

    #[test]
    fn one_entry_per_show_until_it_is_finished() {
        let mut history = History::default();
        let film = |minute: f64| Playing {
            id: "https://tv.com/film".into(),
            title: "Film".into(),
            detail: "".into(),
            series: false,
            ..episode(9, minute)
        };
        history.saw(episode(1, 25.0));
        history.saw(film(10.0));
        history.saw(episode(2, 25.0));
        assert_eq!(list(&history), [("Show", "E2", 0.5), ("Film", "", 0.2)]);

        // Resumed from the home screen, before the player shows the title
        let resumed = |minute| Playing {
            before: None,
            certain: false,
            series: false,
            title: "TV".into(),
            ..episode(2, minute)
        };
        history.saw(resumed(30.0));
        assert_eq!(list(&history)[0], ("Show", "E2", 0.6));
        history.saw(resumed(49.0));
        assert_eq!(list(&history)[0], ("Show", "Next episode", 0.0));
        assert_eq!(history.items[0].url, "https://tv.com/show");
        history.saw(film(49.0));
        assert_eq!(list(&history).len(), 1, "a finished film goes away");
    }
}
