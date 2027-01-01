//! The one connection to the hub. Comes back by itself when the hub does.

use std::{sync::Arc, sync::Mutex, time::Duration};

use futures_util::{SinkExt, StreamExt};
use shared::{FromHub, State, ToHub};
use tokio::sync::{broadcast, mpsc};
use tokio_tungstenite::{connect_async, tungstenite::Message};

use crate::{Remote, keys::Act};

pub struct HubLink {
    to_hub: Mutex<Option<mpsc::UnboundedSender<ToHub>>>,
    phones: broadcast::Sender<String>,
    state: Mutex<State>,
}

impl HubLink {
    pub fn new() -> Self {
        Self { to_hub: Mutex::default(), phones: broadcast::channel(64).0, state: Mutex::default() }
    }

    /// Dropped if the hub isn't there: a button press is no use later.
    pub fn send(&self, message: ToHub) {
        if let Some(hub) = &*self.to_hub.lock().unwrap() {
            let _ = hub.send(message);
        }
    }

    pub fn connected(&self) -> bool {
        self.state.lock().unwrap().hub
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.phones.subscribe()
    }

    pub fn state(&self) -> String {
        text(FromHub::State(Box::new(self.state.lock().unwrap().clone())))
    }

    fn set_state(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state.lock().unwrap());
        let _ = self.phones.send(self.state());
    }
}

fn text(message: FromHub) -> String {
    serde_json::to_string(&message).expect("messages always serialize")
}

pub async fn follow(remote: Arc<Remote>) {
    let hub = std::env::var("COUCH_HUB").unwrap_or("ws://localhost:8090".into());
    loop {
        if let Ok((socket, _)) = connect_async(format!("{hub}/ws/remote")).await {
            println!("remote: connected to the hub");
            let (mut out, mut incoming) = socket.split();
            let (sender, mut queue) = mpsc::unbounded_channel();
            *remote.hub.to_hub.lock().unwrap() = Some(sender);
            remote.introduce();
            if let Some(code) = remote.pairing.current() {
                remote.hub.send(ToHub::Code { code: Some(code) });
            }
            loop {
                tokio::select! {
                    Some(message) = queue.recv() => {
                        let message = serde_json::to_string(&message).expect("messages always serialize");
                        if out.send(Message::text(message)).await.is_err() { break }
                    }
                    got = incoming.next() => match got {
                        Some(Ok(Message::Text(text))) => match serde_json::from_str(&text) {
                            Ok(message) => heard(&remote, message),
                            Err(e) => eprintln!("remote: bad message from the hub: {e}"),
                        },
                        Some(Ok(_)) => {}
                        Some(Err(_)) | None => break,
                    },
                }
            }
            *remote.hub.to_hub.lock().unwrap() = None;
            remote.hub.set_state(|s| {
                s.hub = false;
                s.editing = None;
            });
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

fn heard(remote: &Remote, message: FromHub) {
    match message {
        FromHub::Key { key } => remote.keys.act(Act::Press(key)),
        FromHub::State(state) => remote.hub.set_state(|s| *s = *state),
        notice @ (FromHub::Notice { .. } | FromHub::Heard { .. }) => {
            let _ = remote.hub.phones.send(text(notice));
        }
    }
}
