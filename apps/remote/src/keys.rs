//! Presses keys and moves the pointer on this computer.
//!
//! uinput acts like a plugged-in keyboard, so it works on Wayland and X11
//! alike. XTEST is for the Docker demo, which has a screen but no /dev/uinput.

use std::{
    collections::HashMap,
    sync::mpsc::{Sender, channel},
    thread,
    time::Duration,
};

use anyhow::{Context, Result};
use evdev::{AttributeSet, EventType, InputEvent, KeyCode, RelativeAxisCode, uinput::VirtualDevice};
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{
            BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT,
            MOTION_NOTIFY_EVENT,
        },
        xtest::ConnectionExt as _,
    },
    rust_connection::RustConnection,
};

#[derive(Debug)]
pub enum Act {
    Press(String),
    Type(String),
    Move(i16, i16),
    Click { right: bool },
    Scroll(i32),
}

/// Some apps miss a press that has no length.
const HOLD: Duration = Duration::from_millis(20);
const MOUSE_LEFT: KeyCode = KeyCode::BTN_LEFT;
const MOUSE_RIGHT: KeyCode = KeyCode::BTN_RIGHT;

/// The remote's buttons. Shift+Enter is how TV keys knows to make a video full
/// screen: Firefox only allows that after a key like Enter.
fn button(name: &str) -> Option<&'static [KeyCode]> {
    Some(match name {
        "up" => &[KeyCode::KEY_UP],
        "down" => &[KeyCode::KEY_DOWN],
        "left" => &[KeyCode::KEY_LEFT],
        "right" => &[KeyCode::KEY_RIGHT],
        "ok" => &[KeyCode::KEY_ENTER],
        "back" => &[KeyCode::KEY_ESC],
        "full" => &[KeyCode::KEY_LEFTSHIFT, KeyCode::KEY_ENTER],
        "play" => &[KeyCode::KEY_PLAYPAUSE],
        "mute" => &[KeyCode::KEY_MUTE],
        "volume_up" => &[KeyCode::KEY_VOLUMEUP],
        "volume_down" => &[KeyCode::KEY_VOLUMEDOWN],
        "backspace" => &[KeyCode::KEY_BACKSPACE],
        _ => return None,
    })
}

/// The X11 name for each of those keys.
const KEYSYMS: &[(KeyCode, u32)] = &[
    (KeyCode::KEY_UP, 0xff52),
    (KeyCode::KEY_DOWN, 0xff54),
    (KeyCode::KEY_LEFT, 0xff51),
    (KeyCode::KEY_RIGHT, 0xff53),
    (KeyCode::KEY_ENTER, 0xff0d),
    (KeyCode::KEY_ESC, 0xff1b),
    (KeyCode::KEY_LEFTSHIFT, 0xffe1),
    (KeyCode::KEY_BACKSPACE, 0xff08),
    (KeyCode::KEY_PLAYPAUSE, 0x1008_ff14),
    (KeyCode::KEY_MUTE, 0x1008_ff12),
    (KeyCode::KEY_VOLUMEUP, 0x1008_ff13),
    (KeyCode::KEY_VOLUMEDOWN, 0x1008_ff11),
];

/// A US keyboard: each key, its character, and its character with Shift.
const LAYOUT: &[(KeyCode, char, char)] = &[
    (KeyCode::KEY_A, 'a', 'A'),
    (KeyCode::KEY_B, 'b', 'B'),
    (KeyCode::KEY_C, 'c', 'C'),
    (KeyCode::KEY_D, 'd', 'D'),
    (KeyCode::KEY_E, 'e', 'E'),
    (KeyCode::KEY_F, 'f', 'F'),
    (KeyCode::KEY_G, 'g', 'G'),
    (KeyCode::KEY_H, 'h', 'H'),
    (KeyCode::KEY_I, 'i', 'I'),
    (KeyCode::KEY_J, 'j', 'J'),
    (KeyCode::KEY_K, 'k', 'K'),
    (KeyCode::KEY_L, 'l', 'L'),
    (KeyCode::KEY_M, 'm', 'M'),
    (KeyCode::KEY_N, 'n', 'N'),
    (KeyCode::KEY_O, 'o', 'O'),
    (KeyCode::KEY_P, 'p', 'P'),
    (KeyCode::KEY_Q, 'q', 'Q'),
    (KeyCode::KEY_R, 'r', 'R'),
    (KeyCode::KEY_S, 's', 'S'),
    (KeyCode::KEY_T, 't', 'T'),
    (KeyCode::KEY_U, 'u', 'U'),
    (KeyCode::KEY_V, 'v', 'V'),
    (KeyCode::KEY_W, 'w', 'W'),
    (KeyCode::KEY_X, 'x', 'X'),
    (KeyCode::KEY_Y, 'y', 'Y'),
    (KeyCode::KEY_Z, 'z', 'Z'),
    (KeyCode::KEY_0, '0', ')'),
    (KeyCode::KEY_1, '1', '!'),
    (KeyCode::KEY_2, '2', '@'),
    (KeyCode::KEY_3, '3', '#'),
    (KeyCode::KEY_4, '4', '$'),
    (KeyCode::KEY_5, '5', '%'),
    (KeyCode::KEY_6, '6', '^'),
    (KeyCode::KEY_7, '7', '&'),
    (KeyCode::KEY_8, '8', '*'),
    (KeyCode::KEY_9, '9', '('),
    (KeyCode::KEY_MINUS, '-', '_'),
    (KeyCode::KEY_EQUAL, '=', '+'),
    (KeyCode::KEY_LEFTBRACE, '[', '{'),
    (KeyCode::KEY_RIGHTBRACE, ']', '}'),
    (KeyCode::KEY_BACKSLASH, '\\', '|'),
    (KeyCode::KEY_SEMICOLON, ';', ':'),
    (KeyCode::KEY_APOSTROPHE, '\'', '"'),
    (KeyCode::KEY_GRAVE, '`', '~'),
    (KeyCode::KEY_COMMA, ',', '<'),
    (KeyCode::KEY_DOT, '.', '>'),
    (KeyCode::KEY_SLASH, '/', '?'),
    (KeyCode::KEY_SPACE, ' ', ' '),
];

/// The keys that type a character, if this keyboard has it.
fn typed(c: char) -> Option<Vec<KeyCode>> {
    LAYOUT.iter().find_map(|&(key, plain, shifted)| {
        if c == plain {
            Some(vec![key])
        } else if c == shifted {
            Some(vec![KeyCode::KEY_LEFTSHIFT, key])
        } else {
            None
        }
    })
}

/// One way of getting keys into the computer.
trait Output: Send {
    fn key(&mut self, key: KeyCode, down: bool) -> Result<()>;
    fn moved(&mut self, dx: i16, dy: i16) -> Result<()>;
    fn scroll(&mut self, steps: i32) -> Result<()>;
}

/// Does everything in order on its own thread, so holding a key down never
/// holds up anything else.
pub struct Keys(Sender<Act>);

impl Keys {
    pub fn find() -> Self {
        let mut output: Option<Box<dyn Output>> = match Uinput::new() {
            Ok(uinput) => {
                println!("remote: pressing keys with a virtual keyboard");
                Some(Box::new(uinput))
            }
            Err(uinput) => match XTest::new() {
                Ok(xtest) => {
                    println!("remote: pressing keys through X11");
                    Some(Box::new(xtest))
                }
                Err(x11) => {
                    eprintln!(
                        "remote: can't press keys. Is this account in the group that owns /dev/uinput?"
                    );
                    eprintln!("remote: virtual keyboard: {uinput:#}; X11: {x11:#}");
                    None
                }
            },
        };
        let (sender, acts) = channel();
        thread::spawn(move || {
            for act in acts {
                if let Some(output) = &mut output
                    && let Err(e) = perform(output.as_mut(), act)
                {
                    eprintln!("remote: key press failed: {e:#}");
                }
            }
        });
        Self(sender)
    }

    pub fn act(&self, act: Act) {
        let _ = self.0.send(act);
    }
}

fn perform(output: &mut dyn Output, act: Act) -> Result<()> {
    match act {
        Act::Press(name) => button(&name).map_or(Ok(()), |keys| chord(output, keys)),
        Act::Type(text) => text.chars().filter_map(typed).try_for_each(|keys| chord(output, &keys)),
        Act::Move(dx, dy) => output.moved(dx, dy),
        Act::Click { right } => chord(output, &[if right { MOUSE_RIGHT } else { MOUSE_LEFT }]),
        Act::Scroll(steps) => output.scroll(steps),
    }
}

fn chord(output: &mut dyn Output, keys: &[KeyCode]) -> Result<()> {
    for key in keys {
        output.key(*key, true)?;
    }
    thread::sleep(HOLD);
    for key in keys.iter().rev() {
        output.key(*key, false)?;
    }
    Ok(())
}

struct Uinput(VirtualDevice);

impl Uinput {
    fn new() -> Result<Self> {
        let mut keys = AttributeSet::<KeyCode>::new();
        for key in
            KEYSYMS.iter().map(|k| k.0).chain(LAYOUT.iter().map(|k| k.0)).chain([MOUSE_LEFT, MOUSE_RIGHT])
        {
            keys.insert(key);
        }
        let axes: AttributeSet<RelativeAxisCode> =
            [RelativeAxisCode::REL_X, RelativeAxisCode::REL_Y, RelativeAxisCode::REL_WHEEL]
                .into_iter()
                .collect();
        let device = VirtualDevice::builder()?
            .name("Couch Commander")
            .with_keys(&keys)?
            .with_relative_axes(&axes)?
            .build()?;
        Ok(Self(device))
    }
}

impl Output for Uinput {
    fn key(&mut self, key: KeyCode, down: bool) -> Result<()> {
        Ok(self.0.emit(&[InputEvent::new(EventType::KEY.0, key.code(), down.into())])?)
    }

    fn moved(&mut self, dx: i16, dy: i16) -> Result<()> {
        let axis =
            |code: RelativeAxisCode, by: i16| InputEvent::new(EventType::RELATIVE.0, code.0, by.into());
        Ok(self.0.emit(&[axis(RelativeAxisCode::REL_X, dx), axis(RelativeAxisCode::REL_Y, dy)])?)
    }

    fn scroll(&mut self, steps: i32) -> Result<()> {
        Ok(self.0.emit(&[InputEvent::new(EventType::RELATIVE.0, RelativeAxisCode::REL_WHEEL.0, -steps)])?)
    }
}

struct XTest {
    x: RustConnection,
    codes: HashMap<KeyCode, u8>,
}

impl XTest {
    fn new() -> Result<Self> {
        let (x, _) = x11rb::connect(None)?;
        x.xtest_get_version(2, 2)?.reply().context("no XTEST")?;
        let (first, last) = (x.setup().min_keycode, x.setup().max_keycode);
        let map = x.get_keyboard_mapping(first, last - first + 1)?.reply()?;
        let mut by_sym = HashMap::new();
        for (row, code) in map.keysyms.chunks(map.keysyms_per_keycode.into()).zip(first..=last) {
            for sym in row {
                by_sym.entry(*sym).or_insert(code);
            }
        }
        let wanted = KEYSYMS.iter().copied().chain(LAYOUT.iter().map(|&(key, plain, _)| (key, plain as u32)));
        let codes = wanted.filter_map(|(key, sym)| Some((key, *by_sym.get(&sym)?))).collect();
        Ok(Self { x, codes })
    }

    fn send(&self, kind: u8, detail: u8, x: i16, y: i16) -> Result<()> {
        self.x.xtest_fake_input(kind, detail, 0, x11rb::NONE, x, y, 0)?;
        Ok(self.x.flush()?)
    }

    fn mouse(&self, button: u8, down: bool) -> Result<()> {
        self.send(if down { BUTTON_PRESS_EVENT } else { BUTTON_RELEASE_EVENT }, button, 0, 0)
    }
}

impl Output for XTest {
    fn key(&mut self, key: KeyCode, down: bool) -> Result<()> {
        match key {
            MOUSE_LEFT => self.mouse(1, down),
            MOUSE_RIGHT => self.mouse(3, down),
            _ => match self.codes.get(&key) {
                Some(code) => self.send(if down { KEY_PRESS_EVENT } else { KEY_RELEASE_EVENT }, *code, 0, 0),
                None => Ok(()),
            },
        }
    }

    fn moved(&mut self, dx: i16, dy: i16) -> Result<()> {
        self.send(MOTION_NOTIFY_EVENT, 1, dx, dy) // 1 means relative
    }

    fn scroll(&mut self, steps: i32) -> Result<()> {
        let button = if steps > 0 { 5 } else { 4 };
        for _ in 0..steps.abs() {
            self.mouse(button, true)?;
            self.mouse(button, false)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Record(Vec<(KeyCode, bool)>);
    impl Output for Record {
        fn key(&mut self, key: KeyCode, down: bool) -> Result<()> {
            self.0.push((key, down));
            Ok(())
        }
        fn moved(&mut self, _: i16, _: i16) -> Result<()> {
            Ok(())
        }
        fn scroll(&mut self, _: i32) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn shift_wraps_what_it_applies_to() {
        let mut out = Record::default();
        perform(&mut out, Act::Type("aB é".into())).unwrap();
        use KeyCode as K;
        let want = [
            (K::KEY_A, true),
            (K::KEY_A, false),
            (K::KEY_LEFTSHIFT, true),
            (K::KEY_B, true),
            (K::KEY_B, false),
            (K::KEY_LEFTSHIFT, false),
            (K::KEY_SPACE, true),
            (K::KEY_SPACE, false),
        ];
        assert_eq!(out.0, want);
    }

    #[test]
    fn every_button_has_an_x11_key() {
        for name in [
            "up",
            "down",
            "left",
            "right",
            "ok",
            "back",
            "full",
            "play",
            "mute",
            "volume_up",
            "volume_down",
            "backspace",
        ] {
            for key in button(name).unwrap() {
                assert!(KEYSYMS.iter().any(|k| k.0 == *key), "{name}");
            }
        }
        assert!(button("rm -rf").is_none());
    }
}
