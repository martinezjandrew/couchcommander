//! What the hub and the remote have in common: the messages between them, and
//! how both serve their web pages.

use axum::{
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};

/// The remote asks the hub for things.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ToHub {
    /// Back to the home screen, on this computer's HDMI input.
    Home,
    /// Play or pause whatever the TV is playing.
    Play,
    /// Something a person said or typed, such as "open Netflix".
    Say {
        text: String,
    },
    /// Go on with something in State's `watching`.
    Resume {
        id: String,
    },
    /// Forget one of them, or all.
    Forget {
        id: Option<String>,
    },
    /// Whether to remember what gets watched. Off forgets it all.
    History {
        on: bool,
    },
    Open {
        app: String,
    },
    Input {
        n: u8,
    },
    /// Scroll the page by this many screens, down if above zero.
    Glide {
        by: f32,
    },
    /// One of the buttons in State's `quick`.
    Quick {
        name: String,
    },
    /// A button on one of the infrared boxes.
    Press {
        device: String,
        button: String,
    },
    /// Everything that should be in the text box selected on the TV.
    Text {
        text: String,
    },
    /// What the home screen should show, in this order.
    Apps {
        apps: Vec<AppEdit>,
    },
    /// Where phones find the remote, and whether any phone is paired yet.
    Remote {
        url: String,
        paired: bool,
    },
    /// Pairing code to show on the TV, or none to take it down.
    Code {
        code: Option<String>,
    },
}

/// A tile as a phone wants it. It can't name a program to run: a tile that had
/// one before keeps it, which the hub sees by its old name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AppEdit {
    /// What it was called, if it isn't new.
    pub was: Option<String>,
    pub name: String,
    pub color: Option<String>,
    pub url: Option<String>,
    pub input: Option<u8>,
}

/// The hub tells the remote things. Phones get State and Notice as they are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum FromHub {
    /// Press a key: only the remote can.
    Key {
        key: String,
    },
    State(Box<State>),
    Notice {
        text: String,
        bad: bool,
    },
    /// What came of Say. With choices it's a question.
    Heard {
        text: String,
        ok: bool,
        choices: Vec<Choice>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub label: String,
    /// What to Say to choose it.
    pub say: String,
}

/// Everything a remote needs to draw itself.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// False when the remote has lost the hub.
    pub hub: bool,
    /// What's on the TV, and its color.
    pub on: String,
    pub color: Option<String>,
    /// The text box selected on the TV, if there is one.
    pub editing: Option<TextBox>,
    /// Buttons for what's on right now, such as "Skip intro".
    #[serde(default)]
    pub quick: Vec<String>,
    pub apps: Vec<AppButton>,
    pub inputs: Vec<Input>,
    pub devices: Vec<Device>,
    /// Unfinished things, the last one first.
    #[serde(default)]
    pub watching: Vec<Watching>,
    /// Whether it remembers what gets watched.
    #[serde(default)]
    pub history: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Watching {
    pub id: String,
    pub title: String,
    /// The episode or the channel, if it has one.
    pub detail: String,
    /// The app it is in.
    pub on: String,
    pub color: Option<String>,
    pub picture: Option<String>,
    /// From 0 to 1.
    pub progress: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextBox {
    pub id: u64,
    pub label: String,
    pub value: String,
    pub password: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppButton {
    pub name: String,
    pub color: Option<String>,
    pub url: Option<String>,
    pub input: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Input {
    pub n: u8,
    pub name: String,
    pub on: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Device {
    pub name: String,
    pub online: bool,
    pub buttons: Vec<String>,
}

/// Serve a file built into the program.
pub fn page<Files: RustEmbed>(path: &str) -> Response {
    match Files::get(path) {
        Some(file) => (
            [(header::CONTENT_TYPE, file.metadata.mimetype()), (header::CACHE_CONTROL, "no-cache")],
            file.data,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

pub fn header<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
    headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or_default()
}

/// Ctrl+C, or systemd and Docker asking us to stop.
pub async fn asked_to_stop() {
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("can listen for signals");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}
