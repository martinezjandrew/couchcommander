//! Which phones may control the TV. A new one has to type the code on the
//! screen, which proves it is in the room.

use std::{
    fs,
    io::{ErrorKind, Write},
    os::unix::fs::OpenOptionsExt,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

pub const CODE_LASTS: Duration = Duration::from_secs(120);
const TRIES: u8 = 5;
/// No new code for this long after too many wrong guesses.
const LOCKED_FOR: Duration = Duration::from_secs(60);

struct Code {
    digits: String,
    made: Instant,
    tries: u8,
}

#[derive(Default)]
struct Inner {
    /// Only hashes are kept, so the file can't be used to get in.
    phones: Vec<String>,
    code: Option<Code>,
    locked: Option<Instant>,
}

pub struct Pairing {
    file: PathBuf,
    inner: Mutex<Inner>,
}

fn hash(token: &str) -> String {
    format!("{:x}", Sha256::digest(token))
}

impl Inner {
    fn code(&mut self) -> Option<&mut Code> {
        self.code.take_if(|c| c.made.elapsed() > CODE_LASTS);
        self.code.as_mut()
    }

    fn locked(&self) -> bool {
        self.locked.is_some_and(|since| since.elapsed() < LOCKED_FOR)
    }
}

impl Pairing {
    pub fn new() -> Result<Self> {
        let folder = std::env::var_os("COUCH_DATA").map(PathBuf::from).unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share/couchcommander")
        });
        Self::at(folder.join("phones.json"))
    }

    fn at(file: PathBuf) -> Result<Self> {
        let phones = match fs::read(&file) {
            Err(e) if e.kind() == ErrorKind::NotFound => vec![],
            text => {
                serde_json::from_slice(&text?).with_context(|| format!("{} is damaged", file.display()))?
            }
        };
        Ok(Self { file, inner: Mutex::new(Inner { phones, ..Default::default() }) })
    }

    pub fn any(&self) -> bool {
        !self.inner.lock().unwrap().phones.is_empty()
    }

    pub fn knows(&self, token: &str) -> bool {
        self.inner.lock().unwrap().phones.contains(&hash(token))
    }

    pub fn current(&self) -> Option<String> {
        self.inner.lock().unwrap().code().map(|c| c.digits.clone())
    }

    /// A new code to show, if there isn't one up already.
    pub fn new_code(&self) -> Option<String> {
        let mut inner = self.inner.lock().unwrap();
        if inner.locked() || inner.code().is_some() {
            return None;
        }
        let digits = format!("{:04}", rand::random_range(0..10_000));
        inner.code = Some(Code { digits: digits.clone(), made: Instant::now(), tries: TRIES });
        Some(digits)
    }

    /// A token for the phone to keep, or what to tell its owner.
    pub fn try_code(&self, guess: &str) -> Result<String, String> {
        let mut inner = self.inner.lock().unwrap();
        if inner.locked() {
            return Err("Too many tries. Wait a minute, then try again.".into());
        }
        let Some(code) = inner.code() else {
            return Err("That code ran out. There's a new one on the TV.".into());
        };
        if code.digits != guess {
            code.tries -= 1;
            if code.tries == 0 {
                inner.code = None;
                inner.locked = Some(Instant::now());
            }
            return Err("That's not the code on the TV.".into());
        }
        inner.code = None;
        let token = format!("{:032x}", rand::random::<u128>());
        inner.phones.push(hash(&token));
        self.save(&inner.phones).map_err(|e| {
            eprintln!("remote: can't save paired phones: {e:#}");
            "The computer couldn't save this phone.".to_string()
        })?;
        Ok(token)
    }

    fn save(&self, phones: &[String]) -> Result<()> {
        fs::create_dir_all(self.file.parent().context("no folder")?)?;
        let new = self.file.with_extension("new");
        let mut file =
            fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&new)?;
        file.write_all(&serde_json::to_vec(phones)?)?;
        file.sync_all()?;
        Ok(fs::rename(new, &self.file)?) // all or nothing, if the power goes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(name: &str) -> Pairing {
        let file = std::env::temp_dir().join(format!("couch-test-{name}-{}/phones.json", std::process::id()));
        let _ = fs::remove_file(&file);
        Pairing::at(file).unwrap()
    }

    #[test]
    fn right_code_pairs_once_and_is_remembered() {
        let pairing = fresh("right");
        let code = pairing.new_code().unwrap();
        assert_eq!(pairing.new_code(), None, "one code at a time");
        let token = pairing.try_code(&code).unwrap();
        assert!(pairing.try_code(&code).is_err(), "codes work once");
        assert!(pairing.knows(&token) && !pairing.knows("something else"));
        assert!(Pairing::at(pairing.file.clone()).unwrap().knows(&token), "survives a restart");
        assert!(!fs::read_to_string(&pairing.file).unwrap().contains(&token));
    }

    #[test]
    fn guessing_locks_it() {
        let pairing = fresh("guess");
        let code = pairing.new_code().unwrap();
        for _ in 0..TRIES {
            assert!(pairing.try_code("nope").is_err());
        }
        assert!(pairing.try_code(&code).unwrap_err().starts_with("Too many"));
        assert_eq!(pairing.new_code(), None);
    }
}
