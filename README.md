<p align="center"><img src="assets/logo.svg" width="220" alt="A red couch in a general's hat"></p>

# Couch Commander

A home theater you run from your phone. No mouse, no pile of remotes.

| | |
|---|---|
| [hub](apps/hub/README.md) | The TV: home screen, apps, HDMI inputs |
| [tv-keys](apps/hub/tv-keys/README.md) | Firefox add-on that makes websites work with a d-pad |
| [remote](apps/remote/README.md) | The phone: the remote, pairing, key presses |
| [shared](apps/shared/README.md) | Messages between those two |
| [os](os/README.md) | Couch OS, the system the mini PC runs |
| [esphome](esphome/README.md) | Firmware for the infrared sender |
| [demo](demo/README.md) | A pretend living room, to try it without hardware |
| [pipeline](pipeline/README.md) | Builds on Cloudflare |

The hub and the remote are two small Rust servers that talk over one local
connection, so either can restart without the other.

    phone  --Wi-Fi-->  remote :8800  -->  hub :8090  -->  Firefox on the TV
                            |                 |
                       presses keys      XIAO -> infrared -> HDMI switch

**Couch OS** is what the mini PC runs: NixOS set up as a media hub, described in
`os/`. It starts straight into Couch Commander, updates itself at night, and
goes back to the last good version if an update breaks something. `test.bat`
tries it in a virtual machine, and `make-usb.bat` makes a USB stick to install it.

## Try it without any hardware

Needs Docker Desktop. On Windows, double-click `start.bat` in `demo/`. Anywhere else:

    docker compose -f demo/compose.yml up -d --build

Open http://localhost:8766 for a pretend living room. Open
http://YOUR-COMPUTER-IP:8800 on a phone on the same Wi-Fi, and type the 4 digits
the TV shows.

## Add an app

On the phone: scroll the row of apps to the end and tap **Edit**. Pick a service,
type any web address, or add something on another HDMI input. The TV shows it right
away.

By hand, in `~/.config/couchcommander/apps.json`, you can also add a program. Phones
can move and rename those, but never choose what runs. What you start with is in
`apps/hub/apps.json`, and what phones offer in `apps/remote/web/catalog.json`.

    { "name": "Twitch", "color": "#5b3a9e", "url": "https://www.twitch.tv" }

| Instead of `url` | For |
|---|---|
| `"input": 3` | Something on another HDMI input |
| `"run": ["steam"]` | A program on the computer |

## Make a website feel at home on the TV

`apps/hub/tv-keys/skins.js` has an entry for each streaming service: what to hide, what to
highlight first, how big to draw it, and which buttons to put on the phone, such as
Skip intro, Next episode or whose profile to open. Every line is optional. When a
site changes and one stops matching, the d-pad works as on any other website.

Those entries were written without access to the real sites, so expect to adjust
them. GeForce NOW is a program rather than a website, so it has none.

## Add a device

Any ESPHome box with the web server turned on can join: a XIAO aimed at the
projector, another for the lights. List it in `config.json`, and its buttons show
up on the phone by themselves:

    { "name": "Projector", "host": "projector.local", "password": "..." }

## Continue watching

The TV's home screen has a row with what you haven't finished, from every streaming
site, and the phone has the same list. Something shows up after two minutes of watching
and goes away when it's done. It opens the same page again, and most services go on
where you were.

It only sees what plays in the TV's browser: not another HDMI input, and not what you
watch elsewhere. The list stays on the computer, in
`~/.config/couchcommander/history.json`. Turn it off, which also clears it, under Edit
on the phone.

## Say something

Tap "Say something" on the phone, then the microphone on its keyboard:

| Say | It does |
|---|---|
| "open Netflix" | Opens one of your apps |
| "search YouTube for lo-fi" | Shows the results |
| "play Dune" | Goes on with it, or asks where to look |
| "keep watching" | Opens the last thing that isn't finished |
| "pause", "go back", "volume up five" | Presses that button |
| "switch to the UHD player", "input 2" | Switches the HDMI input |
| "turn off the projector" | Presses the device's button |
| "skip intro" | Does that, while the TV offers it |

These are plain rules in `apps/hub/src/voice.rs`, no AI. The phone's own keyboard turns
speech into text.

## Let Claude use the TV

The hub speaks MCP, so Claude Code on the same computer can open apps, press buttons,
type, switch inputs, arrange your apps, and look at the screen and the page on it:

    claude mcp add --scope user --transport http couch http://localhost:8090/mcp

Then ask for things like "put on something from my YouTube subscriptions" or "add
Twitch to the TV". It only answers programs on the computer it runs on. Like phones, it
can't choose programs to run, and it leaves password boxes to you.

## Set up the real thing

Follow [the setup guide](docs/setup.md) one stage at a time. Hardware, decisions and
addresses are in [the notes](docs/notes.md).

## Status

The demo works. Not tested yet: the real infrared sender and switch, the mini PC,
the NixOS install, and the d-pad on the actual streaming sites.

## Safety

- A phone needs the code on the TV before it can do anything.
- The hub answers only to its own computer.
- Traffic from the phone is not encrypted beyond your Wi-Fi's password. Use it at
  home, and never open these ports to the internet.
- Real passwords go in `esphome/secrets.yaml` and
  `~/.config/couchcommander/config.json`, none of which are in this repo.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

The font is Bricolage Grotesque, under the SIL Open Font License. The switch's
infrared codes come from [Flipper-IRDB](https://github.com/Lucaslhm/Flipper-IRDB).

Licensed under the [MIT License](LICENSE).
