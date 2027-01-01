//! What the TV is showing, and everything that changes it.

use std::{
    collections::HashMap,
    process::Stdio,
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use serde_json::json;
use shared::{AppButton, AppEdit, Choice, FromHub, Input, State, TextBox, ToHub, Watching};
use tokio::{
    process::Command,
    sync::{
        broadcast::{self, Receiver, Sender},
        oneshot,
    },
};
use url::Url;

use crate::{
    devices,
    files::{self, App, Device},
    history::{History, Playing},
    search,
    voice::{self, Does},
};

pub const PORT: u16 = 8090;
pub const HOME: &str = "http://localhost:8090/";

/// Messages from the home screen and the add-on.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum FromTv {
    /// The page being shown. The home screen itself has no host.
    Page(Page),
    Open {
        app: String,
    },
    /// Play was asked for, but the page has nothing to play.
    Unplayed,
    /// Sent every few seconds while a video plays.
    Watching(Playing),
    Resume {
        id: String,
    },
    /// Answers read_page.
    Read {
        id: u64,
        page: serde_json::Value,
    },
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Page {
    host: String,
    title: String,
    editing: Option<TextBox>,
    #[serde(default)]
    quick: Vec<String>,
}

#[derive(Default)]
struct Now {
    page: Page,
    /// Last HDMI input asked for. Infrared can't confirm it.
    input: Option<u8>,
    remote: Option<(String, bool)>,
    code: Option<String>,
    /// Buttons by box, and whether the box is answering.
    boxes: HashMap<String, (Vec<String>, bool)>,
    /// Who is waiting for a page to describe itself.
    reading: HashMap<u64, oneshot::Sender<serde_json::Value>>,
    reads: u64,
}

pub struct Hub {
    pub http: reqwest::Client,
    screens: Sender<String>,
    add_ons: Sender<String>,
    remotes: Sender<String>,
    now: Mutex<Now>,
    history: Mutex<History>,
}

type Joined = (Vec<String>, Receiver<String>);

impl Hub {
    pub fn new() -> Self {
        let feed = || broadcast::channel(64).0;
        Self {
            http: devices::client(),
            screens: feed(),
            add_ons: feed(),
            remotes: feed(),
            now: Mutex::default(),
            history: Mutex::new(History::load()),
        }
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().expect("nothing panics while holding this")
    }

    // ── who's connected ──
    pub fn add_on_joined(&self) -> Joined {
        (vec![self.code_card()], self.add_ons.subscribe())
    }

    pub fn screen_joined(&self) -> Joined {
        (vec![self.invitation()], self.screens.subscribe())
    }

    pub fn remote_joined(&self) -> Joined {
        (vec![text(&self.state())], self.remotes.subscribe())
    }

    pub fn add_on_left(&self) {
        if self.add_ons.receiver_count() == 0 {
            self.now().page = Page::default();
            self.share_state();
        }
    }

    pub fn remote_left(&self) {
        if self.remotes.receiver_count() == 0 {
            self.now().code = None;
            let _ = self.add_ons.send(self.code_card());
        }
    }

    fn code_card(&self) -> String {
        json!({ "type": "code", "code": self.now().code }).to_string()
    }

    /// Tells the home screen whether to show how to get the remote.
    fn invitation(&self) -> String {
        let (url, paired) = self.now().remote.clone().unwrap_or((String::new(), true));
        json!({ "type": "remote", "url": url, "paired": paired }).to_string()
    }

    pub fn remote_url(&self) -> String {
        self.now().remote.clone().map_or(HOME.into(), |(url, _)| url)
    }

    // ── telling everyone ──
    fn notice(&self, message: impl ToString, bad: bool) {
        let notice = text(&FromHub::Notice { text: message.to_string(), bad });
        let _ = self.remotes.send(notice.clone());
        let _ = self.screens.send(notice);
    }

    fn share_state(&self) {
        let _ = self.remotes.send(text(&self.state()));
    }

    fn state(&self) -> FromHub {
        FromHub::State(Box::new(self.status()))
    }

    pub fn status(&self) -> State {
        let apps = files::apps().unwrap_or_default();
        let devices = files::config().map(|c| c.devices).unwrap_or_default();
        let switch = devices.iter().find(|d| !d.inputs.is_empty());
        let watching = self.watching(&apps);
        let history = self.history().on;
        let now = self.now();

        let home = switch.and_then(|s| s.home_input);
        let away = now.input.filter(|n| Some(*n) != home);
        let input_name =
            |n: u8| switch.and_then(|s| s.inputs.get(&n).cloned()).unwrap_or_else(|| format!("HDMI {n}"));
        let app = match away {
            Some(n) => apps.iter().find(|a| a.input == Some(n)),
            None => apps.iter().find(|a| a.url.as_deref().is_some_and(|url| same_site(url, &now.page.host))),
        };
        let on = match (app, away) {
            (Some(app), _) => app.name.clone(),
            (None, Some(n)) => input_name(n),
            (None, None) if now.page.title.is_empty() => "Home".into(),
            (None, None) => now.page.title.clone(),
        };

        State {
            hub: true,
            on,
            color: app.and_then(|a| a.color.clone()),
            editing: now.page.editing.clone().filter(|_| away.is_none()),
            // The names come from websites, so within reason
            quick: match away {
                Some(_) => vec![],
                None => now.page.quick.iter().take(6).map(|q| q.chars().take(40).collect()).collect(),
            },
            apps: apps
                .iter()
                .map(|a| AppButton {
                    name: a.name.clone(),
                    color: a.color.clone(),
                    url: a.url.clone(),
                    input: a.input,
                })
                .collect(),
            inputs: match switch {
                Some(_) => {
                    (1..=5).map(|n| Input { n, name: input_name(n), on: now.input == Some(n) }).collect()
                }
                None => vec![],
            },
            devices: devices
                .iter()
                .map(|d| {
                    let (buttons, online) = now.boxes.get(&d.host).cloned().unwrap_or_default();
                    let extra = |b: &String| d.inputs.is_empty() || !b.starts_with("Input ");
                    shared::Device {
                        name: d.name.clone(),
                        online,
                        buttons: buttons.into_iter().filter(extra).collect(),
                    }
                })
                .collect(),
            watching,
            history,
        }
    }

    // ── what was watched ──
    fn history(&self) -> MutexGuard<'_, History> {
        self.history.lock().expect("nothing panics while holding this")
    }

    pub fn watching(&self, apps: &[App]) -> Vec<Watching> {
        let app = |host: &str| apps.iter().find(|a| a.url.as_deref().is_some_and(|url| same_site(url, host)));
        let entry = |w: &crate::history::Watched| {
            let on = match app(&w.host) {
                Some(app) => app.name.clone(),
                None => w.host.trim_start_matches("www.").into(),
            };
            Watching {
                id: w.id.clone(),
                title: if w.title.is_empty() { on.clone() } else { w.title.clone() },
                detail: w.detail.clone(),
                color: app(&w.host).and_then(|a| a.color.clone()),
                picture: w.picture.clone(),
                progress: w.progress,
                on,
            }
        };
        self.history().items.iter().take(15).map(entry).collect()
    }

    fn change_history(&self, change: impl FnOnce(&mut History) -> bool) -> Result<()> {
        {
            let mut history = self.history();
            if !change(&mut history) {
                return Ok(());
            }
            history.save().map_err(|e| {
                eprintln!("hub: can't save the history: {e:#}");
                anyhow!("The computer couldn't save that")
            })?;
        }
        self.share_state();
        Ok(())
    }

    /// Forgets one thing, or everything.
    pub fn forget(&self, id: Option<&str>) -> Result<()> {
        self.change_history(|history| {
            history.items.retain(|w| id.is_some_and(|id| w.id != id));
            true
        })?;
        self.redraw();
        Ok(())
    }

    pub async fn resume(&self, id: &str) -> Result<()> {
        let url = self.history().items.iter().find(|w| w.id == id).map(|w| w.url.clone());
        self.visit(&url.context("That isn't in the list any more")?).await
    }

    /// The home screen shows the apps and what was watched.
    fn redraw(&self) {
        let _ = self.screens.send(json!({ "type": "apps" }).to_string());
    }

    // ── infrared boxes ──
    pub fn found_buttons(&self, host: &str, found: Option<Vec<String>>) {
        {
            let mut now = self.now();
            let known = now.boxes.entry(host.into()).or_default();
            known.1 = found.is_some();
            if let Some(buttons) = found {
                known.0 = buttons;
            }
        }
        self.share_state();
    }

    pub fn lost(&self, host: &str) -> bool {
        self.now().boxes.get(host).is_some_and(|(buttons, online)| !online && !buttons.is_empty())
    }

    async fn press(&self, device: &Device, button: &str) -> Result<()> {
        devices::press(&self.http, device, button).await.map_err(|e| {
            eprintln!("hub: {}: {button}: {e:#}", device.name);
            anyhow!("{}: {e}", device.name)
        })
    }

    pub async fn press_named(&self, device: &str, button: &str) -> Result<()> {
        let devices = files::config()?.devices;
        let device =
            devices.iter().find(|d| d.name == device).context("That device isn't in config.json any more")?;
        self.press(device, button).await
    }

    pub async fn set_input(&self, n: u8) -> Result<()> {
        let devices = files::config()?.devices;
        let switch = devices
            .iter()
            .find(|d| !d.inputs.is_empty())
            .context("No HDMI switch is set up in config.json")?;
        self.press(switch, &format!("Input {n}")).await?;
        self.now().input = Some(n);
        self.share_state();
        Ok(())
    }

    /// Put this computer back on the screen.
    async fn come_home(&self) -> Result<()> {
        let home = files::config()?.devices.iter().find(|d| !d.inputs.is_empty()).and_then(|d| d.home_input);
        match home {
            Some(n) => self.set_input(n).await,
            None => Ok(()),
        }
    }

    // ── programs and pages ──
    async fn show(&self, url: &str) -> Result<()> {
        self.show_and_search(url, None).await
    }

    async fn show_and_search(&self, url: &str, search: Option<&str>) -> Result<()> {
        let running =
            self.add_ons.send(json!({ "type": "go", "url": url, "search": search }).to_string()).is_ok();
        run(&["open-tv", if running { "--front" } else { url }]).await
    }

    /// Back to the home screen, on this computer's input.
    pub async fn go_home(&self) -> Result<()> {
        self.visit(HOME).await
    }

    /// Any page, on this computer's input.
    pub async fn visit(&self, url: &str) -> Result<()> {
        // Both at once, so a slow switch doesn't hold up the page
        let (home, show) = tokio::join!(self.come_home(), self.show(url));
        home.and(show)
    }

    /// Looks for something in one of the apps.
    pub async fn search(&self, app: &str, text: &str) -> Result<()> {
        let apps = files::apps()?;
        let app = apps.iter().find(|a| a.name == app).context("There is no such app")?;
        let (url, typed) = app
            .url
            .as_deref()
            .and_then(|url| search::address(url, text))
            .with_context(|| format!("I don't know how to search {}", app.name))?;
        let (home, show) = tokio::join!(self.come_home(), self.show_and_search(&url, typed.as_deref()));
        home.and(show)
    }

    /// What the page on the TV has on it, for Claude.
    pub async fn read_page(&self, find: Option<&str>) -> Result<serde_json::Value> {
        let (answer, page) = oneshot::channel();
        let id = {
            let mut now = self.now();
            now.reads += 1;
            let id = now.reads;
            now.reading.insert(id, answer);
            id
        };
        let asked = self.tell_page(json!({ "type": "read", "id": id, "find": find }));
        let page = match asked {
            Ok(()) => tokio::time::timeout(Duration::from_secs(8), page).await,
            Err(e) => {
                self.now().reading.remove(&id);
                return Err(e);
            }
        };
        self.now().reading.remove(&id);
        match page {
            Ok(Ok(page)) if !page.is_null() => Ok(page),
            _ => bail!("The page didn't answer. It may still be loading"),
        }
    }

    pub async fn open(&self, name: &str) -> Result<()> {
        let apps = files::apps()?;
        let app = apps.iter().find(|a| a.name == name).context("That app isn't in apps.json any more")?;
        if let Some(n) = app.input {
            return self.set_input(n).await;
        }
        let start = async {
            match (&app.run, &app.url) {
                (Some(command), _) => {
                    let command: Vec<&str> = command.iter().map(String::as_str).collect();
                    run(&command).await.map_err(|_| anyhow!("{name} isn't installed on this computer"))
                }
                (_, Some(url)) => self.show(url).await,
                _ => bail!("{name} has nothing to open in apps.json"),
            }
        };
        let (home, start) = tokio::join!(self.come_home(), start);
        home.and(start)
    }

    pub fn save_apps(&self, apps: Vec<AppEdit>) -> Result<()> {
        files::save_apps(apps)?;
        self.share_state();
        self.redraw();
        Ok(())
    }

    /// Something for the page on the TV. Fails if there is no browser to tell.
    pub fn tell_page(&self, message: serde_json::Value) -> Result<()> {
        self.add_ons.send(message.to_string()).ok().context("The TV's browser isn't running")?;
        Ok(())
    }

    /// Only the remote can press keys. Fails if it isn't there.
    pub fn press_key(&self, key: &str) -> Result<()> {
        let key = text(&FromHub::Key { key: key.into() });
        self.remotes.send(key).ok().context("The remote's server isn't running")?;
        Ok(())
    }

    /// Plays or pauses. None does the other one.
    fn play(&self, want: Option<bool>) {
        if self.tell_page(json!({ "type": "play", "want": want })).is_err() {
            let _ = self.press_key("play");
        }
    }

    // ── saying things ──
    /// Does what someone said, and answers with what that was.
    async fn say(&self, said: &str) -> Result<String> {
        Ok(match voice::understand(said, &self.status()) {
            Does::Home => self.go_home().await.map(|()| "Home".into())?,
            Does::Press(key, times) => {
                for i in 0..times {
                    if i > 0 {
                        tokio::time::sleep(Duration::from_millis(200)).await;
                    }
                    self.press_key(key)?;
                }
                let name = key.replace('_', " ");
                if times > 1 { format!("Pressed {name} {times} times") } else { format!("Pressed {name}") }
            }
            Does::Play(want) => {
                self.play(want);
                if want == Some(false) { "Pausing".into() } else { "Playing".into() }
            }
            Does::Scroll(by) => {
                self.tell_page(json!({ "type": "glide", "by": by }))?;
                "Scrolling".into()
            }
            Does::Open(name) => self.open(&name).await.map(|()| format!("Opening {name}"))?,
            Does::Input(n) => self.set_input(n).await.map(|()| format!("Switching to input {n}"))?,
            Does::Quick(name) => {
                self.tell_page(json!({ "type": "quick", "name": name }))?;
                name
            }
            Does::Button { device, button } => {
                self.press_named(&device, &button).await.map(|()| format!("{device}: {button}"))?
            }
            Does::Search { app, text } => {
                self.search(&app, &text).await.map(|()| format!("Searching {app} for {text}"))?
            }
            Does::Resume(id) => {
                let title = self.status().watching.into_iter().find(|w| w.id == id).map(|w| w.title);
                self.resume(&id).await.map(|()| format!("Opening {}", title.unwrap_or_default()))?
            }
            Does::Ask(question, choices) => {
                self.answer(question, true, choices);
                return Ok(String::new());
            }
            Does::Sorry(why) => bail!(why),
        })
    }

    fn answer(&self, message: String, ok: bool, choices: Vec<Choice>) {
        let _ = self.remotes.send(text(&FromHub::Heard { text: message, ok, choices }));
    }

    // ── messages ──
    /// Do something slow without holding up the next button.
    fn start(self: &Arc<Self>, job: impl Future<Output = Result<()>> + Send + 'static) {
        let hub = self.clone();
        tokio::spawn(async move {
            if let Err(e) = job.await {
                hub.notice(e, true);
            }
        });
    }

    pub fn from_remote(self: &Arc<Self>, message: ToHub) {
        let hub = self.clone();
        match message {
            ToHub::Home => self.start(async move { hub.go_home().await }),
            ToHub::Open { app } => self.start(async move { hub.open(&app).await }),
            ToHub::Input { n } => self.start(async move { hub.set_input(n).await }),
            ToHub::Press { device, button } => {
                self.start(async move { hub.press_named(&device, &button).await })
            }
            ToHub::Play => self.play(None),
            ToHub::Say { text } => {
                tokio::spawn(async move {
                    match hub.say(&text).await {
                        Ok(done) if done.is_empty() => {} // asked a question instead
                        Ok(done) => hub.answer(done, true, vec![]),
                        Err(e) => hub.answer(e.to_string(), false, vec![]),
                    }
                });
            }
            ToHub::Resume { id } => self.start(async move { hub.resume(&id).await }),
            ToHub::Forget { id } => self.start(async move { hub.forget(id.as_deref()) }),
            ToHub::History { on } => self.start(async move {
                hub.change_history(|history| {
                    *history = History { on, items: vec![] };
                    true
                })?;
                hub.redraw();
                Ok(())
            }),
            ToHub::Text { text } => {
                let _ = self.tell_page(json!({ "type": "text", "text": text }));
            }
            ToHub::Glide { by } => {
                let _ = self.tell_page(json!({ "type": "glide", "by": by }));
            }
            ToHub::Quick { name } => {
                let _ = self.tell_page(json!({ "type": "quick", "name": name }));
            }
            ToHub::Apps { apps } => self.start(async move { hub.save_apps(apps) }),
            ToHub::Remote { url, paired } => {
                self.now().remote = Some((url, paired));
                let _ = self.screens.send(self.invitation());
            }
            ToHub::Code { code } => {
                self.now().code = code;
                let _ = self.add_ons.send(self.code_card());
            }
        }
    }

    pub fn from_tv(self: &Arc<Self>, message: FromTv) {
        match message {
            FromTv::Page(page) => {
                self.now().page = page;
                self.share_state();
            }
            FromTv::Open { app } => {
                let hub = self.clone();
                self.start(async move { hub.open(&app).await });
            }
            FromTv::Unplayed => {
                let _ = self.press_key("play");
            }
            FromTv::Watching(video) => {
                let _ = self.change_history(|history| history.saw(video)); // it says so itself
            }
            FromTv::Resume { id } => {
                let hub = self.clone();
                self.start(async move { hub.resume(&id).await });
            }
            FromTv::Read { id, page } => {
                if let Some(answer) = self.now().reading.remove(&id) {
                    let _ = answer.send(page);
                }
            }
        }
    }
}

fn text(message: &FromHub) -> String {
    serde_json::to_string(message).expect("messages always serialize")
}

/// True for www.netflix.com and netflix.com, say.
fn same_site(url: &str, host: &str) -> bool {
    fn site(host: &str) -> Vec<&str> {
        let mut parts: Vec<&str> = host.rsplit('.').take(2).collect();
        parts.reverse();
        parts
    }
    !host.is_empty()
        && Url::parse(url).is_ok_and(|url| url.host_str().is_some_and(|other| site(other) == site(host)))
}

/// Start a program and leave it running. Fails if it isn't installed.
async fn run(command: &[&str]) -> Result<()> {
    let [program, arguments @ ..] = command else { bail!("nothing to run") };
    if let ["flatpak", "run", app, ..] = command {
        // Flatpak starts fine and then complains, so look first
        let known =
            Command::new("flatpak").args(["info", app]).stdout(Stdio::null()).stderr(Stdio::null()).status();
        if !known.await?.success() {
            bail!("no such Flatpak");
        }
    }
    let mut child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .process_group(0)
        .spawn()?;
    tokio::spawn(async move { child.wait().await });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_sites_not_lookalikes() {
        assert!(same_site("https://www.netflix.com/browse", "www.netflix.com"));
        assert!(same_site("https://play.hbomax.com", "auth.hbomax.com"));
        assert!(!same_site("https://www.netflix.com", "notnetflix.com"));
        assert!(!same_site("https://www.netflix.com", ""));
    }

    #[tokio::test]
    async fn missing_programs_are_an_error() {
        assert!(run(&["no-such-program-here"]).await.is_err());
        assert!(run(&["true"]).await.is_ok());
    }
}
