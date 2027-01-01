//! Turns "put on Netflix please" into something to do. Plain rules, no AI: the
//! first words say what, the rest is matched with the names the TV has. When it
//! isn't sure it asks, because a wrong guess could turn the projector off.

use shared::{Choice, State};

use crate::search;

#[derive(Debug, Clone, PartialEq)]
pub enum Does {
    Home,
    /// A key of the remote, and how often.
    Press(&'static str, u8),
    /// True to play, false to pause, or the other one.
    Play(Option<bool>),
    Scroll(f32),
    Open(String),
    Input(u8),
    Quick(String),
    Button {
        device: String,
        button: String,
    },
    Search {
        app: String,
        text: String,
    },
    Resume(String),
    /// Not sure, so here are the likely ones.
    Ask(String, Vec<Choice>),
    Sorry(String),
}

const POLITE: &[&str] = &[
    "hey",
    "hi",
    "please",
    "can you",
    "could you",
    "would you",
    "will you",
    "i want to",
    "i wanna",
    "i want",
    "lets",
    "let us",
    "go ahead and",
    "just",
    "now",
    "couch commander",
    "okay",
    "ok",
];
const AFTERWARDS: &[&str] = &["please", "now", "thanks", "thank you", "for me", "on the tv", "on tv"];
const NUMBERS: &[&str] =
    &["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
/// What people call them, and what we do.
const NICKNAMES: &[(&str, &str)] = &[
    ("amazon", "prime video"),
    ("amazon prime", "prime video"),
    ("yt", "youtube"),
    ("disney", "disney plus"),
    ("g force", "geforce now"),
];

/// Lowercase words only, with + and & said out loud.
fn plain(text: &str) -> String {
    let spoken: String = text
        .to_lowercase()
        .replace('+', " plus ")
        .replace('&', " and ")
        .replace(['\'', '’'], "")
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    spoken.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Takes a whole word or words off the front.
fn after<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(start)?;
    if rest.is_empty() { Some(rest) } else { rest.strip_prefix(' ') }
}
fn before<'a>(text: &'a str, end: &str) -> Option<&'a str> {
    text.strip_suffix(end)?.strip_suffix(' ')
}

fn clean(text: &str) -> String {
    let text = plain(text);
    let mut rest = &text[..];
    while let Some(less) = POLITE.iter().find_map(|w| after(rest, w).filter(|r| !r.is_empty())) {
        rest = less;
    }
    while let Some(less) = AFTERWARDS.iter().find_map(|w| before(rest, w)) {
        rest = less;
    }
    rest.into()
}

fn number(word: &str) -> Option<u8> {
    match word {
        "once" => Some(1),
        "twice" | "to" | "too" => Some(2),
        "for" => Some(4),
        _ => NUMBERS.iter().position(|n| *n == word).map(|n| n as u8).or_else(|| word.parse().ok()),
    }
}

/// "3", "by three", "3 times", or nothing for once.
fn times(rest: &str, usual: u8) -> Option<u8> {
    let rest = after(rest, "by").unwrap_or(rest);
    let rest = before(rest, "times").or(before(rest, "time")).unwrap_or(rest);
    if rest.is_empty() { Some(usual) } else { number(rest).filter(|n| (1..=20).contains(n)) }
}

/// 1 when they are the same, towards 0 the more they differ. Spaces don't
/// count, since phones write "net flix" and "you tube".
fn alike(heard: &str, name: &str) -> f32 {
    let (heard_words, name_words): (Vec<_>, Vec<_>) = (heard.split(' ').collect(), name.split(' ').collect());
    let sound = |text: &str| text.replace(' ', "").replace("cks", "x").replace("ck", "k").replace("ph", "f");
    let (a, b) = (sound(heard), sound(name));
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    if a == b {
        return 1.0;
    }
    // "HBO" for HBO Max, "the projector" for Optoma projector
    if heard.len() > 2 && heard_words.iter().all(|w| name_words.contains(w)) {
        return 0.9;
    }
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = i;
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let swap = corner + usize::from(x != y);
            corner = row[j + 1];
            row[j + 1] = swap.min(corner + 1).min(row[j] + 1);
        }
    }
    if a.len().min(b.len()) < 4 { 0.0 } else { 1.0 - row[b.len()] as f32 / a.len().max(b.len()) as f32 }
}

/// The names that are close enough, best first. Only one if it's clearly that.
fn matches<T: Clone>(heard: &str, things: &[(String, T)]) -> Vec<(String, T)> {
    let heard = ["the ", "my ", "a "].iter().find_map(|w| heard.strip_prefix(w)).unwrap_or(heard);
    let heard = NICKNAMES.iter().find(|(nick, _)| *nick == heard).map_or(heard, |(_, name)| name);
    let mut found: Vec<(f32, &(String, T))> = things
        .iter()
        .map(|thing| (alike(heard, &plain(&thing.0)), thing))
        .filter(|(score, _)| *score >= 0.72)
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let sure = found.len() > 1 && found[0].0 - found[1].0 > 0.08;
    found.into_iter().take(if sure { 1 } else { 4 }).map(|(_, thing)| thing.clone()).collect()
}

fn choice(label: &str, say: String) -> Choice {
    Choice { label: label.into(), say }
}

/// One match is done, more are a question, none is for the next rule.
fn pick(found: Vec<(String, Does)>, verb: &str) -> Option<Does> {
    match &found[..] {
        [] => None,
        [(_, does)] => Some(does.clone()),
        _ => {
            let choices = found.iter().map(|(name, _)| choice(name, format!("{verb} {name}"))).collect();
            Some(Does::Ask("Which one?".into(), choices))
        }
    }
}

pub fn understand(text: &str, tv: &State) -> Does {
    let said = clean(text);
    button(&said)
        .or_else(|| offered(&said, tv))
        .or_else(|| keep_watching(&said, tv))
        .or_else(|| searching(&said, tv))
        .or_else(|| device(&said, tv))
        .or_else(|| input(&said, tv))
        .or_else(|| opening(&said, tv))
        .unwrap_or_else(|| Does::Sorry("I didn't get that".into()))
}

/// What the remote's own buttons do.
fn button(said: &str) -> Option<Does> {
    let said = after(said, "press").or(after(said, "hit")).filter(|rest| !rest.is_empty()).unwrap_or(said);
    Some(match said {
        "home" | "go home" | "home screen" | "main menu" | "go to the home screen" | "go to home" => {
            Does::Home
        }
        "back" | "go back" => Does::Press("back", 1),
        "ok" | "okay" | "select" | "enter" | "click" | "choose that" => Does::Press("ok", 1),
        "play" | "unpause" | "press play" | "keep playing" => Does::Play(Some(true)),
        "pause" | "pause it" | "pause that" | "stop" | "hold on" | "wait" => Does::Play(Some(false)),
        "mute" | "unmute" | "mute it" | "sound off" | "sound on" => Does::Press("mute", 1),
        "full screen" | "fullscreen" | "make it full screen" => Does::Press("full", 1),
        "louder" | "turn it up" => Does::Press("volume_up", 2),
        "quieter" | "turn it down" => Does::Press("volume_down", 2),
        _ => {
            let keys = [
                ("volume up", "volume_up", 2),
                ("turn up the volume", "volume_up", 2),
                ("turn the volume up", "volume_up", 2),
                ("turn it up", "volume_up", 2),
                ("volume down", "volume_down", 2),
                ("turn down the volume", "volume_down", 2),
                ("turn the volume down", "volume_down", 2),
                ("turn it down", "volume_down", 2),
                ("go back", "back", 1),
                ("back", "back", 1),
                ("up", "up", 1),
                ("down", "down", 1),
                ("left", "left", 1),
                ("right", "right", 1),
            ];
            let said = after(said, "go").filter(|_| !said.starts_with("go back")).unwrap_or(said);
            if let Some(rest) = after(said, "scroll down") {
                return times(rest, 1).map(|n| Does::Scroll(0.8 * f32::from(n)));
            }
            if let Some(rest) = after(said, "scroll up") {
                return times(rest, 1).map(|n| Does::Scroll(-0.8 * f32::from(n)));
            }
            let (rest, key, usual) = keys.iter().find_map(|(w, key, n)| Some((after(said, w)?, *key, *n)))?;
            Does::Press(key, times(rest, usual)?)
        }
    })
}

/// "Skip intro", while the TV offers it.
fn offered(said: &str, tv: &State) -> Option<Does> {
    if let Some(name) = tv.quick.iter().find(|name| plain(name) == said) {
        return Some(Does::Quick(name.clone()));
    }
    let skip = after(said, "skip").is_some();
    if skip || matches!(said, "next" | "next episode" | "play the next episode" | "next one") {
        let start = if skip { "Skip" } else { "Next" };
        return Some(match tv.quick.iter().find(|name| name.starts_with(start)) {
            Some(name) => Does::Quick(name.clone()),
            None if skip => Does::Sorry("There's nothing to skip right now".into()),
            None => Does::Sorry("The TV isn't offering a next episode right now".into()),
        });
    }
    None
}

fn shows(tv: &State) -> Vec<(String, Does)> {
    tv.watching.iter().map(|w| (w.title.clone(), Does::Resume(w.id.clone()))).collect()
}

fn keep_watching(said: &str, tv: &State) -> Option<Does> {
    let verbs =
        ["keep watching", "continue watching", "continue", "resume", "finish", "go back to", "carry on"];
    let what = verbs.iter().find_map(|verb| after(said, verb))?;
    if what.is_empty() || matches!(what, "that" | "it" | "my show" | "the show" | "the movie") {
        // With something on it means go on, otherwise the last thing
        return Some(match tv.watching.first() {
            _ if tv.on != "Home" => Does::Play(Some(true)),
            Some(last) => Does::Resume(last.id.clone()),
            None => Does::Sorry("There's nothing to continue yet".into()),
        });
    }
    pick(matches(what, &shows(tv)), "continue watching")
}

fn apps(tv: &State) -> Vec<(String, Does)> {
    tv.apps.iter().map(|a| (a.name.clone(), Does::Open(a.name.clone()))).collect()
}

/// An app that can be searched, if the words name exactly one.
fn service(heard: &str, tv: &State) -> Option<String> {
    let all: Vec<(String, ())> = search::apps(tv).map(|name| (name.into(), ())).collect();
    match &matches(heard, &all)[..] {
        [(name, ())] => Some(name.clone()),
        _ => None,
    }
}

fn search_in(text: &str, tv: &State) -> Does {
    // "dune on netflix". The last " on " counts, for "attack on titan on hulu"
    if let Some((what, place)) = text.rsplit_once(" on ").or(text.rsplit_once(" in "))
        && let Some(app) = service(place, tv)
    {
        return Does::Search { app, text: what.into() };
    }
    if search::apps(tv).any(|name| name == tv.on) {
        return Does::Search { app: tv.on.clone(), text: text.into() };
    }
    let choices: Vec<Choice> =
        search::apps(tv).take(8).map(|name| choice(name, format!("search {name} for {text}"))).collect();
    match choices.len() {
        0 => Does::Sorry("None of your apps can be searched".into()),
        _ => Does::Ask(format!("Where should I look for {text}?"), choices),
    }
}

fn searching(said: &str, tv: &State) -> Option<Does> {
    let verbs = ["search for", "search", "look up", "look for", "find me", "find"];
    let rest = verbs.iter().find_map(|verb| after(said, verb)).filter(|rest| !rest.is_empty())?;
    // "search netflix for dune"
    if let Some((place, what)) = rest.split_once(" for ")
        && let Some(app) = service(place, tv)
    {
        return Some(Does::Search { app, text: what.into() });
    }
    Some(search_in(rest, tv))
}

/// "Turn off the projector", or any button: "press ARC on or off on HDMI switch".
fn device(said: &str, tv: &State) -> Option<Does> {
    let mut wants = None;
    for (way, start) in [("on", "turn on"), ("off", "turn off"), ("on", "power on"), ("off", "power off")] {
        wants = wants.or_else(|| Some((way, after(said, start).filter(|rest| !rest.is_empty())?)));
    }
    for (way, start) in [("on", "turn"), ("off", "turn"), ("on", "switch"), ("off", "switch")] {
        wants = wants.or_else(|| Some((way, before(after(said, start)?, way)?)));
    }
    if let Some((way, name)) = wants {
        let all: Vec<(String, &shared::Device)> = tv.devices.iter().map(|d| (d.name.clone(), d)).collect();
        let found = matches(name, &all);
        let [(_, device)] = &found[..] else {
            return Some(Does::Sorry(match found.len() {
                0 => format!("I can't turn {way} {name}"),
                _ => "Which device? Say its whole name".into(),
            }));
        };
        let named = |want: &str| device.buttons.iter().find(|b| plain(b) == want);
        let button = named(&format!("power {way}"))
            .or(named(way))
            .or(named(&format!("turn {way}")))
            .or(named("power"));
        return Some(match button {
            Some(button) => Does::Button { device: device.name.clone(), button: button.clone() },
            None => Does::Sorry(format!("{} has no button for that", device.name)),
        });
    }
    let rest = after(said, "press").or(after(said, "push"))?;
    let all: Vec<(String, Does)> = tv
        .devices
        .iter()
        .flat_map(|d| {
            d.buttons.iter().map(|b| (b.clone(), Does::Button { device: d.name.clone(), button: b.clone() }))
        })
        .filter(|(name, does)| match does {
            Does::Button { device, .. } => {
                plain(name) == rest || format!("{} on {}", plain(name), plain(device)) == rest
            }
            _ => false,
        })
        .collect();
    match &all[..] {
        [(_, does)] => Some(does.clone()),
        _ => Some(Does::Sorry("I don't know that button".into())),
    }
}

fn input(said: &str, tv: &State) -> Option<Does> {
    let verbs =
        ["switch to", "switch input to", "change to", "change input to", "change the input to", "go to"];
    let verb = verbs.iter().find_map(|verb| after(said, verb));
    let rest = verb.unwrap_or(said);
    if let Some(n) = after(rest, "input").or(after(rest, "hdmi")) {
        let n = number(n).filter(|n| tv.inputs.iter().any(|input| input.n == *n));
        return Some(n.map_or(Does::Sorry("There's no such input".into()), Does::Input));
    }
    verb?;
    let inputs =
        tv.inputs.iter().filter(|i| !i.name.starts_with("HDMI ")).map(|i| (i.name.clone(), Does::Input(i.n)));
    // An app on that input comes first, so its name isn't asked about twice
    let mut all = apps(tv);
    let extra: Vec<_> =
        inputs.filter(|(name, _)| !all.iter().any(|(app, _)| plain(app) == plain(name))).collect();
    all.extend(extra);
    pick(matches(rest, &all), "switch to").or_else(|| Some(Does::Sorry(format!("I don't know {rest}"))))
}

fn opening(said: &str, tv: &State) -> Option<Does> {
    let verbs = [
        "open up", "open", "launch", "start", "put on", "pull up", "bring up", "show me", "show", "watch",
        "play",
    ];
    let Some((verb, rest)) = verbs.iter().find_map(|verb| Some((*verb, after(said, verb)?))) else {
        // Just a name
        return pick(matches(said, &apps(tv)), "open")
            .or_else(|| pick(matches(said, &shows(tv)), "continue watching"));
    };
    if rest.is_empty() {
        return None;
    }
    if let Some(does) = pick(matches(rest, &apps(tv)), "open") {
        return Some(does);
    }
    if let Some(does) = pick(matches(rest, &shows(tv)), "continue watching") {
        return Some(does);
    }
    match verb {
        "watch" | "play" | "put on" | "pull up" | "find" => Some(search_in(rest, tv)),
        _ => Some(Does::Sorry(format!("You have no app called {rest}"))),
    }
}

#[cfg(test)]
mod tests {
    use shared::{AppButton, Device, Input, Watching};

    use super::*;

    fn tv() -> State {
        let app = |name: &str, url: Option<&str>, input| AppButton {
            name: name.into(),
            color: None,
            url: url.map(Into::into),
            input,
        };
        State {
            hub: true,
            on: "Home".into(),
            apps: vec![
                app("Netflix", Some("https://www.netflix.com/browse"), None),
                app("Disney+", Some("https://www.disneyplus.com/home"), None),
                app("YouTube", Some("https://www.youtube.com"), None),
                app("YouTube TV", Some("https://tv.youtube.com"), None),
                app("HBO Max", Some("https://play.hbomax.com"), None),
                app("Prime Video", Some("https://www.amazon.com/gp/video/storefront"), None),
                app("GeForce NOW", None, None),
                app("UHD player", None, Some(2)),
            ],
            inputs: [(1, "Mini PC"), (2, "UHD player"), (3, "onn box"), (4, "HDMI 4")]
                .map(|(n, name)| Input { n, name: name.into(), on: n == 1 })
                .into(),
            devices: vec![
                Device {
                    name: "HDMI switch".into(),
                    online: true,
                    buttons: vec!["Power on".into(), "Power off".into()],
                },
                Device {
                    name: "Projector".into(),
                    online: true,
                    buttons: vec!["Power".into(), "Source".into()],
                },
            ],
            watching: vec![
                Watching { id: "st".into(), title: "Stranger Things".into(), ..Watching::default() },
                Watching { id: "bear".into(), title: "The Bear".into(), ..Watching::default() },
            ],
            ..State::default()
        }
    }
    fn open(name: &str) -> Does {
        Does::Open(name.into())
    }
    fn search(app: &str, text: &str) -> Does {
        Does::Search { app: app.into(), text: text.into() }
    }
    fn power(device: &str, button: &str) -> Does {
        Does::Button { device: device.into(), button: button.into() }
    }

    /// Add what it got wrong here, then make it pass.
    #[test]
    fn understands() {
        for (said, does) in [
            ("Open Netflix.", open("Netflix")),
            ("Hey, can you put on Disney plus please?", open("Disney+")),
            ("open net flicks", open("Netflix")),
            ("disney", open("Disney+")),
            ("play HBO", open("HBO Max")),
            ("open you tube", open("YouTube")),
            ("open YouTube TV", open("YouTube TV")),
            ("amazon prime", open("Prime Video")),
            ("launch G Force now", open("GeForce NOW")),
            ("go home", Does::Home),
            ("Go back", Does::Press("back", 1)),
            ("OK", Does::Press("ok", 1)),
            ("okay go back 3 times", Does::Press("back", 3)),
            ("pause", Does::Play(Some(false))),
            ("play", Does::Play(Some(true))),
            ("volume up five", Does::Press("volume_up", 5)),
            ("volume up", Does::Press("volume_up", 2)),
            ("Turn it down please", Does::Press("volume_down", 2)),
            ("go down two", Does::Press("down", 2)),
            ("scroll down", Does::Scroll(0.8)),
            ("switch to the UHD player", open("UHD player")),
            ("switch to the on box", Does::Input(3)),
            ("switch to onn box", Does::Input(3)),
            ("HDMI 4", Does::Input(4)),
            ("switch to input two", Does::Input(2)),
            ("search YouTube for lo-fi beats", search("YouTube", "lo fi beats")),
            ("search for Dune on Netflix", search("Netflix", "dune")),
            ("play Dune on HBO", search("HBO Max", "dune")),
            ("watch attack on titan on netflix", search("Netflix", "attack on titan")),
            ("keep watching", Does::Resume("st".into())),
            ("watch stranger things", Does::Resume("st".into())),
            ("continue watching the bear", Does::Resume("bear".into())),
            ("turn off the projector", power("Projector", "Power")),
            ("turn the HDMI switch on", power("HDMI switch", "Power on")),
            ("press source", power("Projector", "Source")),
        ] {
            assert_eq!(understand(said, &tv()), does, "{said}");
        }
    }

    #[test]
    fn asks_or_gives_up_instead_of_guessing() {
        let asks = |said: &str| match understand(said, &tv()) {
            Does::Ask(_, choices) => choices,
            other => panic!("{said}: {other:?}"),
        };
        let places = asks("play oppenheimer");
        assert_eq!(places[0], choice("Netflix", "search Netflix for oppenheimer".into()));
        // Whatever it suggests has to work when it's tapped
        for suggestion in places {
            assert!(matches!(understand(&suggestion.say, &tv()), Does::Search { .. }), "{}", suggestion.say);
        }
        for said in [
            "",
            "blah blah",
            "turn on the lights",
            "turn off",
            "open hulu",
            "skip intro",
            "input 9",
            "volume up 500",
            "press everything",
        ] {
            assert!(
                matches!(understand(said, &tv()), Does::Sorry(_)),
                "{said}: {:?}",
                understand(said, &tv())
            );
        }
    }

    #[test]
    fn depends_on_what_is_on() {
        let on = State { on: "Netflix".into(), quick: vec!["Skip intro".into()], ..tv() };
        assert_eq!(understand("skip it", &on), Does::Quick("Skip intro".into()));
        assert_eq!(understand("search dune", &on), search("Netflix", "dune"));
        assert_eq!(understand("continue", &on), Does::Play(Some(true)));
    }
}
