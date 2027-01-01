//! Couch Commander hub: everything about the TV.
//!
//! Serves the home screen, opens apps, switches HDMI inputs, and follows what
//! the TV's browser is showing through the TV keys add-on. Only this computer
//! can reach it: phones go through the remote, which connects here too.
//!
//!   /            the home screen
//!   /ws/tv       the home screen and the add-on
//!   /ws/remote   the remote's server
//!   /mcp         Claude, see mcp.rs

mod devices;
mod files;
mod history;
mod hub;
mod mcp;
mod search;
mod voice;

use std::{net::Ipv4Addr, sync::Arc};

use axum::{
    Json, Router,
    extract::{
        Path, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use qrcode::{QrCode, render::svg};
use rust_embed::RustEmbed;
use serde_json::json;
use tokio::sync::broadcast::{Receiver, error::RecvError};

use hub::{HOME, Hub, PORT};

#[derive(RustEmbed)]
#[folder = "web/"]
struct Web;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 0.0.0.0 is only for the Docker demo, where the port is published to
    // localhost. Anywhere else the hub must stay on this computer.
    let host = match std::env::var("COUCH_HUB_HOST") {
        Ok(host) => host.parse()?,
        Err(_) => Ipv4Addr::LOCALHOST,
    };
    let hub = Arc::new(Hub::new());
    tokio::spawn(devices::keep_finding_buttons(hub.clone()));

    let app = Router::new()
        .route("/", get(|| async { shared::page::<Web>("index.html") }))
        .route("/web/{*path}", get(|Path(path): Path<String>| async move { shared::page::<Web>(&path) }))
        .route("/data", get(data))
        .route("/qr.svg", get(qr))
        .route("/ws/tv", get(tv_socket))
        .route("/ws/remote", get(remote_socket))
        .route_service("/mcp", mcp::service(hub.clone()))
        .with_state(hub);
    let listener = tokio::net::TcpListener::bind((host, PORT)).await?;
    println!("hub: ready on {HOME}");
    tokio::select! {
        result = axum::serve(listener, app) => result?,
        _ = shared::asked_to_stop() => {}
    }
    Ok(())
}

async fn data(State(hub): State<Arc<Hub>>) -> Response {
    Json(match files::apps() {
        Ok(apps) => json!({ "apps": apps, "watching": hub.watching(&apps) }),
        Err(e) => json!({ "error": e.to_string() }),
    })
    .into_response()
}

async fn qr(State(hub): State<Arc<Hub>>) -> Response {
    let Ok(code) = QrCode::new(hub.remote_url()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let image = code.render::<svg::Color>().min_dimensions(400, 400).build();
    ([(header::CONTENT_TYPE, "image/svg+xml"), (header::CACHE_CONTROL, "no-cache")], image).into_response()
}

async fn tv_socket(State(hub): State<Arc<Hub>>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    let origin = shared::header(&headers, "origin");
    if origin.starts_with("moz-extension://") {
        ws.on_upgrade(async move |socket| {
            let (hello, feed) = hub.add_on_joined();
            talk(socket, hello, feed, |m| hub.from_tv(m)).await;
            hub.add_on_left();
        })
    } else if origin == HOME.trim_end_matches('/') {
        ws.on_upgrade(async move |socket| {
            let (hello, feed) = hub.screen_joined();
            talk(socket, hello, feed, |m| hub.from_tv(m)).await;
        })
    } else {
        StatusCode::FORBIDDEN.into_response() // some website open on the TV
    }
}

async fn remote_socket(State(hub): State<Arc<Hub>>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    if headers.contains_key("origin") {
        return StatusCode::FORBIDDEN.into_response(); // browsers always send one, our remote doesn't
    }
    ws.on_upgrade(async move |socket| {
        let (hello, feed) = hub.remote_joined();
        talk(socket, hello, feed, |m| hub.from_remote(m)).await;
        hub.remote_left();
    })
}

/// Pass messages both ways until either side is gone.
async fn talk<M: serde::de::DeserializeOwned>(
    mut socket: WebSocket,
    hello: Vec<String>,
    mut feed: Receiver<String>,
    mut handle: impl FnMut(M),
) {
    for message in hello {
        if socket.send(Message::text(message)).await.is_err() {
            return;
        }
    }
    loop {
        tokio::select! {
            out = feed.recv() => match out {
                Ok(message) => if socket.send(Message::text(message)).await.is_err() { return },
                Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            },
            got = socket.recv() => match got {
                Some(Ok(Message::Text(text))) => match serde_json::from_str(&text) {
                    Ok(message) => handle(message),
                    Err(e) => eprintln!("hub: bad message: {e}"),
                },
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return,
                Some(Ok(_)) => {}
            },
        }
    }
}
