//! ESPHome boxes that send infrared. Each one lists its own buttons, so adding
//! a button to the box's firmware is all it takes for phones to show it.

use std::{collections::HashMap, sync::Arc, time::Duration};

use anyhow::{Context, Result, bail};
use futures_util::StreamExt;
use md5::{Digest, Md5};
use reqwest::{Client, Method, Response, StatusCode, header};
use serde::Deserialize;
use tokio::time::{Instant, sleep, timeout};
use url::Url;

use crate::{
    files::{self, Device},
    hub::Hub,
};

pub fn client() -> Client {
    Client::builder()
        .connect_timeout(Duration::from_secs(3))
        .no_proxy()
        .pool_max_idle_per_host(0) // the boxes have few connections to spare
        .build()
        .expect("a plain HTTP client")
}

pub async fn press(http: &Client, device: &Device, button: &str) -> Result<()> {
    let path = ["button", button, "press"];
    let ask = ask(http, device, Method::POST, &path);
    let answer = timeout(Duration::from_secs(5), ask).await.context("it didn't answer")??;
    if answer.status() == StatusCode::NOT_FOUND {
        bail!("it has no button called {button}");
    }
    if !answer.status().is_success() {
        bail!("error {}", answer.status().as_u16());
    }
    Ok(())
}

/// ESPHome sends everything a box has as soon as someone listens to /events.
pub async fn buttons(http: &Client, device: &Device) -> Result<Vec<String>> {
    let answer = timeout(Duration::from_secs(5), ask(http, device, Method::GET, &["events"]))
        .await
        .context("it didn't answer")??;
    if !answer.status().is_success() {
        bail!("error {}", answer.status().as_u16());
    }
    let mut events = answer.bytes_stream();
    let (mut found, mut text) = (Vec::new(), Vec::new());
    let end = Instant::now() + Duration::from_secs(6);
    // Done when it goes quiet: after the list, there is only the odd update.
    while let Ok(Some(Ok(bytes))) = timeout(Duration::from_millis(1200), events.next()).await {
        text.extend_from_slice(&bytes);
        while let Some(line) = text.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = text.drain(..=line).collect();
            if let Some(name) = button_in(&line)
                && !found.contains(&name)
            {
                found.push(name);
            }
        }
        if Instant::now() > end {
            break;
        }
    }
    Ok(found)
}

fn button_in(line: &[u8]) -> Option<String> {
    #[derive(Deserialize)]
    struct Entity {
        id: String,
        name: Option<String>,
    }
    let entity: Entity = serde_json::from_slice(line.trim_ascii().strip_prefix(b"data:")?).ok()?;
    // "button/Input 1" now, "button-input_1" in older versions
    (entity.id.starts_with("button/") || entity.id.starts_with("button-")).then_some(entity.name?)
}

pub async fn keep_finding_buttons(hub: Arc<Hub>) {
    let mut next: HashMap<String, Instant> = HashMap::new();
    loop {
        for device in files::config().map(|c| c.devices).unwrap_or_default() {
            let due = next.get(&device.host).is_none_or(|at| Instant::now() >= *at);
            // One that stopped answering gets asked again soon
            if !due && !hub.lost(&device.host) {
                continue;
            }
            let found = buttons(&hub.http, &device).await;
            if let Err(e) = &found {
                eprintln!("hub: {}: {e:#}", device.name);
            }
            let wait = if found.is_ok() { 600 } else { 10 };
            next.insert(device.host.clone(), Instant::now() + Duration::from_secs(wait));
            hub.found_buttons(&device.host, found.ok());
        }
        sleep(Duration::from_secs(5)).await;
    }
}

/// Send a request, logging in if the box asks for it.
async fn ask(http: &Client, device: &Device, method: Method, path: &[&str]) -> Result<Response> {
    let mut url =
        Url::parse(&format!("http://{}", device.host)).context("its host in config.json is wrong")?;
    url.path_segments_mut().ok().context("its host in config.json is wrong")?.clear().extend(path);
    let send = |login: Option<String>| {
        let mut request = http.request(method.clone(), url.clone());
        if method == Method::POST {
            request = request.header(header::CONTENT_LENGTH, 0);
        }
        if let Some(login) = login {
            request = request.header(header::AUTHORIZATION, login);
        }
        async move { request.send().await.context("it didn't answer") }
    };
    let answer = send(None).await?;
    if answer.status() != StatusCode::UNAUTHORIZED {
        return Ok(answer);
    }
    let challenge = shared::header(answer.headers(), "www-authenticate").to_string();
    let nonce = format!("{:016x}", rand::random::<u64>());
    let login = digest_login(&challenge, device, method.as_str(), url.path(), &nonce)
        .context("it wants a kind of login this doesn't know")?;
    let answer = send(Some(login)).await?;
    if answer.status() == StatusCode::UNAUTHORIZED {
        bail!("its password in config.json is wrong");
    }
    Ok(answer)
}

/// HTTP digest login (RFC 2617), which is what ESPHome's web server uses.
fn digest_login(challenge: &str, device: &Device, method: &str, uri: &str, cnonce: &str) -> Option<String> {
    let fields: HashMap<&str, &str> = challenge
        .strip_prefix("Digest ")?
        .split(',')
        .filter_map(|f| f.trim().split_once('='))
        .map(|(k, v)| (k, v.trim_matches('"')))
        .collect();
    let (realm, nonce) = (fields.get("realm")?, fields.get("nonce")?);
    let md5 = |text: String| format!("{:x}", Md5::digest(text));
    let user = &device.username;
    let secret = md5(format!("{user}:{realm}:{}", device.password));
    let request = md5(format!("{method}:{uri}"));
    let response = md5(format!("{secret}:{nonce}:00000001:{cnonce}:auth:{request}"));
    let opaque = fields.get("opaque").map(|o| format!(r#", opaque="{o}""#)).unwrap_or_default();
    Some(format!(
        r#"Digest username="{user}", realm="{realm}", nonce="{nonce}", uri="{uri}", qop=auth, nc=00000001, cnonce="{cnonce}", response="{response}"{opaque}"#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_buttons_from_old_and_new_firmware() {
        let new = br#"data: {"id":"button/Input 1","domain":"button","name":"Input 1"}"#;
        let old = b"data: {\"id\":\"button-power_on\",\"name\":\"Power on\"}\r\n";
        let sensor = br#"data: {"id":"text_sensor/Last input sent","name":"Last input sent"}"#;
        assert_eq!(button_in(new).as_deref(), Some("Input 1"));
        assert_eq!(button_in(old).as_deref(), Some("Power on"));
        assert_eq!(button_in(sensor), None);
        assert_eq!(button_in(b"event: ping"), None);
    }

    #[test]
    fn digest_matches_the_example_in_the_rfc() {
        let device = Device {
            name: String::new(),
            host: String::new(),
            username: "Mufasa".into(),
            password: "Circle Of Life".into(),
            inputs: Default::default(),
            home_input: None,
        };
        let challenge = r#"Digest realm="testrealm@host.com", qop="auth,auth-int", nonce="dcd98b7102dd2f0e8b11d0f600bfb0c093", opaque="5ccc069c403ebaf9f0171e9517f40e41""#;
        let login = digest_login(challenge, &device, "GET", "/dir/index.html", "0a4f113b").unwrap();
        assert!(login.contains(r#"response="6629fae49393a05397450978507c4ef1""#), "{login}");
    }
}
