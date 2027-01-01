//! Couch Commander remote: everything about the phone.
//!
//! Serves the remote to phones on the home network, pairs them with a code
//! shown on the TV, and presses keys on this computer. Anything about the TV
//! itself (apps, inputs, what's on) is the hub's job.

mod hub_link;
mod keys;
mod pairing;

use std::{
    net::{IpAddr, Ipv4Addr, UdpSocket},
    sync::Arc,
    time::Duration,
};

use axum::{
    Router,
    extract::{
        Path, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use rust_embed::RustEmbed;
use serde::Deserialize;
use serde_json::json;
use shared::{AppEdit, ToHub};
use tokio::sync::broadcast::error::RecvError;

use hub_link::HubLink;
use keys::{Act, Keys};
use pairing::Pairing;

const PORT: u16 = 8800;

#[derive(RustEmbed)]
#[folder = "web/"]
struct Web;

struct Remote {
    keys: Keys,
    hub: HubLink,
    pairing: Pairing,
}

/// Messages from phones.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum FromPhone {
    Hello {
        token: Option<String>,
    },
    Code {
        code: String,
    },
    Key {
        key: String,
    },
    /// Typed with no text box selected on the TV, so it goes in as key presses.
    Type {
        text: String,
    },
    Move {
        dx: i16,
        dy: i16,
    },
    Click {
        button: String,
    },
    Scroll {
        steps: i32,
    },
    #[serde(untagged)]
    ForHub(ForHub),
}

/// The part of the hub's messages that phones may send.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ForHub {
    Open { app: String },
    Input { n: u8 },
    Press { device: String, button: String },
    Text { text: String },
    Apps { apps: Vec<AppEdit> },
    Quick { name: String },
    Glide { by: f32 },
    Say { text: String },
    Resume { id: String },
    Forget { id: Option<String> },
    History { on: bool },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let remote = Arc::new(Remote { keys: Keys::find(), hub: HubLink::new(), pairing: Pairing::new()? });
    tokio::spawn(hub_link::follow(remote.clone()));
    let app = Router::new()
        .route("/", get(|| async { shared::page::<Web>("index.html") }))
        .route("/web/{*path}", get(|Path(path): Path<String>| async move { shared::page::<Web>(&path) }))
        .route("/ws", get(phone_socket))
        .with_state(remote);
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, PORT)).await?;
    println!("remote: open {} on a phone", my_url());
    tokio::select! {
        result = axum::serve(listener, app) => result?,
        _ = shared::asked_to_stop() => {}
    }
    Ok(())
}

/// Where phones on the same network can find this.
fn my_url() -> String {
    if let Ok(url) = std::env::var("COUCH_URL")
        && !url.is_empty()
    {
        return url;
    }
    // Sends nothing, just finds which address faces the network
    let address = UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| s.connect("192.0.2.1:9").and_then(|()| s.local_addr()))
        .map_or(IpAddr::V4(Ipv4Addr::LOCALHOST), |a| a.ip());
    format!("http://{address}:{PORT}")
}

async fn phone_socket(
    State(remote): State<Arc<Remote>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let origin = shared::header(&headers, "origin");
    if origin != format!("http://{}", shared::header(&headers, "host")) {
        return StatusCode::FORBIDDEN.into_response(); // some other website, not our remote
    }
    ws.max_message_size(64 * 1024).on_upgrade(async move |mut socket| {
        if remote.let_in(&mut socket).await {
            remote.serve(socket).await;
        }
    })
}

async fn say(socket: &mut WebSocket, message: impl ToString) -> bool {
    socket.send(Message::text(message.to_string())).await.is_ok()
}

/// The next message that makes sense, or none once the phone is gone.
async fn listen(socket: &mut WebSocket) -> Option<FromPhone> {
    loop {
        match socket.recv().await?.ok()? {
            Message::Text(text) => match serde_json::from_str(&text) {
                Ok(message) => return Some(message),
                Err(e) => eprintln!("remote: bad message from a phone: {e}"),
            },
            Message::Close(_) => return None,
            _ => {}
        }
    }
}

impl Remote {
    fn introduce(&self) {
        self.hub.send(ToHub::Remote { url: my_url(), paired: self.pairing.any() });
    }

    /// True once this phone has proved it may control the TV.
    async fn let_in(self: &Arc<Self>, socket: &mut WebSocket) -> bool {
        while let Some(message) = listen(socket).await {
            match message {
                FromPhone::Hello { token } => {
                    if token.is_some_and(|t| self.pairing.knows(&t)) {
                        return true;
                    }
                    self.show_code();
                    if !say(socket, json!({ "type": "pair" })).await {
                        return false;
                    }
                }
                FromPhone::Code { code } => match self.pairing.try_code(&code) {
                    Ok(token) => {
                        self.hub.send(ToHub::Code { code: None });
                        self.introduce();
                        return say(socket, json!({ "type": "token", "token": token })).await;
                    }
                    Err(why) => {
                        if self.pairing.current().is_none() {
                            self.hub.send(ToHub::Code { code: None });
                            self.show_code();
                        }
                        tokio::time::sleep(Duration::from_millis(500)).await;
                        if !say(socket, json!({ "type": "wrong", "text": why })).await {
                            return false;
                        }
                    }
                },
                _ => {} // nothing else counts until it's paired
            }
        }
        false
    }

    /// Put a pairing code on the TV, unless one is up or guessing is locked.
    fn show_code(self: &Arc<Self>) {
        let Some(code) = self.pairing.new_code() else { return };
        println!("remote: pairing code {code}");
        self.hub.send(ToHub::Code { code: Some(code) });
        let remote = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(pairing::CODE_LASTS).await;
            if remote.pairing.current().is_none() {
                remote.hub.send(ToHub::Code { code: None });
            }
        });
    }

    async fn serve(&self, mut socket: WebSocket) {
        let mut feed = self.hub.subscribe();
        if !say(&mut socket, json!({ "type": "welcome" })).await || !say(&mut socket, self.hub.state()).await
        {
            return;
        }
        loop {
            tokio::select! {
                out = feed.recv() => match out {
                    Ok(message) => if !say(&mut socket, message).await { return },
                    Err(RecvError::Lagged(_)) => if !say(&mut socket, self.hub.state()).await { return },
                    Err(RecvError::Closed) => return,
                },
                got = listen(&mut socket) => match got {
                    Some(message) => self.act(message),
                    None => return,
                },
            }
        }
    }

    fn act(&self, message: FromPhone) {
        match message {
            FromPhone::Key { key } if key == "home" => self.hub.send(ToHub::Home),
            // The hub knows if there's a video to pause. No hub, no video.
            FromPhone::Key { key } if key == "play" && self.hub.connected() => self.hub.send(ToHub::Play),
            FromPhone::Key { key } => self.keys.act(Act::Press(key)),
            FromPhone::Type { text } => self.keys.act(Act::Type(text.chars().take(500).collect())),
            FromPhone::Move { dx, dy } => self.keys.act(Act::Move(dx, dy)),
            FromPhone::Click { button } => self.keys.act(Act::Click { right: button == "right" }),
            FromPhone::Scroll { steps } => self.keys.act(Act::Scroll(steps.clamp(-10, 10))),
            FromPhone::ForHub(message) => self.hub.send(match message {
                ForHub::Open { app } => ToHub::Open { app },
                ForHub::Input { n } if (1..=5).contains(&n) => ToHub::Input { n },
                ForHub::Input { .. } => return,
                ForHub::Press { device, button } => ToHub::Press { device, button },
                ForHub::Apps { apps } => ToHub::Apps { apps },
                ForHub::Quick { name } => ToHub::Quick { name },
                ForHub::Say { text } => ToHub::Say { text: text.chars().take(200).collect() },
                ForHub::Resume { id } => ToHub::Resume { id },
                ForHub::Forget { id } => ToHub::Forget { id },
                ForHub::History { on } => ToHub::History { on },
                ForHub::Glide { by } => ToHub::Glide { by: by.clamp(-2.0, 2.0) },
                ForHub::Text { text } => ToHub::Text { text: text.chars().take(2000).collect() },
            }),
            FromPhone::Hello { .. } | FromPhone::Code { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phones_cannot_send_the_remotes_own_messages() {
        let parse = |text| serde_json::from_str::<FromPhone>(text);
        assert!(matches!(
            parse(r#"{"type":"open","app":"Netflix"}"#),
            Ok(FromPhone::ForHub(ForHub::Open { .. }))
        ));
        assert!(matches!(parse(r#"{"type":"key","key":"up"}"#), Ok(FromPhone::Key { .. })));
        assert!(parse(r#"{"type":"remote","url":"http://evil","paired":true}"#).is_err());
        assert!(parse(r#"{"type":"home"}"#).is_err());
        // A program to run is not something a phone can ask for
        let Ok(FromPhone::ForHub(ForHub::Apps { apps })) =
            parse(r#"{"type":"apps","apps":[{"name":"X","run":["rm"]}]}"#)
        else {
            panic!()
        };
        assert_eq!(apps, [AppEdit { name: "X".into(), ..AppEdit::default() }]);
    }
}
