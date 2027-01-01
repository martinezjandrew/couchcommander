//! How to search each service: most have an address for the results, the rest
//! only a page with a search box, which the add-on types into.

use shared::State;
use url::Url;

/// The words go where the address says {}.
const SERVICES: &[(&str, &str)] = &[
    ("music.youtube.com", "https://music.youtube.com/search?q={}"),
    ("youtube.com", "https://www.youtube.com/results?search_query={}"),
    ("netflix.com", "https://www.netflix.com/search?q={}"),
    ("amazon.com", "https://www.amazon.com/s?i=instant-video&k={}"),
    ("primevideo.com", "https://www.primevideo.com/search?phrase={}"),
    ("spotify.com", "https://open.spotify.com/search/{}"),
    ("twitch.tv", "https://www.twitch.tv/search?term={}"),
    ("tubitv.com", "https://tubitv.com/search/{}"),
    ("crunchyroll.com", "https://www.crunchyroll.com/search?q={}"),
    ("tv.apple.com", "https://tv.apple.com/search?term={}"),
    ("disneyplus.com", "https://www.disneyplus.com/browse/search"),
    ("hbomax.com", "https://play.hbomax.com/search"),
    ("hulu.com", "https://www.hulu.com/search"),
    ("peacocktv.com", "https://www.peacocktv.com/watch/search"),
    ("paramountplus.com", "https://www.paramountplus.com/search/"),
];

/// The address, and what to type once it's there, if anything.
pub fn address(app_url: &str, text: &str) -> Option<(String, Option<String>)> {
    let url = Url::parse(app_url).ok()?;
    let host = url.host_str()?;
    let at = |site: &str| host == site || host.strip_suffix(site).is_some_and(|rest| rest.ends_with('.'));
    let (_, template) = SERVICES.iter().find(|(site, _)| at(site))?;
    if !template.contains("{}") {
        return Some((template.to_string(), Some(text.into())));
    }
    let words: String = url::form_urlencoded::byte_serialize(text.as_bytes()).collect();
    Some((template.replace("{}", &words.replace('+', "%20")), None))
}

/// The apps that can be searched.
pub fn apps(state: &State) -> impl Iterator<Item = &str> {
    state
        .apps
        .iter()
        .filter(|a| a.url.as_deref().is_some_and(|url| address(url, "").is_some()))
        .map(|a| &a.name[..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_hold_any_words() {
        let at = |app: &str, text: &str| address(app, text);
        assert_eq!(
            at("https://www.youtube.com", "lo-fi & chill?").unwrap().0,
            "https://www.youtube.com/results?search_query=lo-fi%20%26%20chill%3F"
        );
        assert!(at("https://open.spotify.com", "a/../b").unwrap().0.ends_with("/search/a%2F..%2Fb"));
        assert_eq!(at("https://www.disneyplus.com/home", "moana").unwrap().1.as_deref(), Some("moana"));
        assert!(at("https://www.amazon.com/gp/video/storefront", "x").is_some());
        assert!(at("https://notyoutube.com", "x").is_none());
    }
}
