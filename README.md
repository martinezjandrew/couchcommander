<p align="center"><img src="assets/logo.svg" width="220" alt="A red couch in a general's hat"></p>

# Couch Commander

A home theater you run from your phone. No mouse, no pile of remotes.

| | |
|---|---|
| [hub](hub/README.md) | The TV: home screen, apps, HDMI inputs |
| [hub/tv-keys](hub/tv-keys/README.md) | Firefox add-on that makes websites work with a d-pad |
| [remote](remote/README.md) | The phone: the remote, pairing, key presses |
| [shared](shared/README.md) | Messages between those two |
| [nixos](nixos/README.md) | Couch OS, the system the mini PC runs |
| [esphome](esphome/README.md) | Firmware for the infrared sender |
| [demo](demo/README.md) | A pretend living room, to try it without hardware |
| [pipeline](pipeline/README.md) | Builds on Cloudflare |

- **Hub** (`hub/`): everything about the TV. The home screen, opening apps,
  switching HDMI inputs, and `tv-keys`, a Firefox ESR add-on that lets a d-pad
  drive ordinary websites.
- **Remote** (`remote/`): everything about the phone. The remote itself, pairing,
  and pressing keys on the computer.

They are two small Rust servers that talk over one local connection, so either can
restart without the other. `shared/` holds the messages they send each other.

    phone  --Wi-Fi-->  remote :8800  -->  hub :8090  -->  Firefox on the TV
                            |                 |
                       presses keys      XIAO -> infrared -> HDMI switch

**Couch OS** is what the mini PC runs: NixOS set up as a media hub, described in
`nixos/`. It starts straight into Couch Commander, updates itself at night, and
goes back to the last good version if an update breaks something. `test-os.bat`
tries it in a virtual machine, and `make-usb.bat` makes a USB stick to install it.

Also here: firmware config for the infrared sender (`esphome/`), a build pipeline
on Cloudflare (`pipeline/`), and `install.sh` for running it on Ubuntu or Debian.

## Try it without any hardware

Needs Docker Desktop. On Windows, double-click `start-demo.bat`. Anywhere else:

    docker compose -f docker-compose.dev.yml up -d --build demo

Open http://localhost:8766 for a pretend living room. Open
http://YOUR-COMPUTER-IP:8800 on a phone on the same Wi-Fi, and type the 4 digits
the TV shows.

## Add an app

On the phone: scroll the row of apps to the end and tap **Edit**. Pick a service,
type any web address, or add something on another HDMI input. The TV shows it right
away.

By hand, in `~/.config/couchcommander/apps.json`, you can also add a program. Phones
can move and rename those, but never choose what runs. What you start with is in
`hub/apps.json`, and what phones offer in `remote/web/catalog.json`.

    { "name": "Twitch", "color": "#5b3a9e", "url": "https://www.twitch.tv" }

| Instead of `url` | For |
|---|---|
| `"input": 3` | Something on another HDMI input |
| `"run": ["steam"]` | A program on the computer |

## Make a website feel at home on the TV

`hub/tv-keys/skins.js` has an entry for each streaming service: what to hide, what to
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

## Work on it

    cargo test
    cargo clippy --all-targets
    nix flake check --no-build      the mini PC's system

Commit messages start with what they are: `feat:`, `fix:`, `docs:`, `refactor:`,
`test:` or `chore:`, with the project in brackets if it's about one, as in
`fix(tv-keys): stay in the row`.

The web pages are plain HTML, CSS and JavaScript, built into the programs. In debug
builds they are read from disk, so a refresh is enough.

## Set up the real thing

Follow [SETUP.md](SETUP.md) one stage at a time. Hardware, decisions and
addresses are in [NOTES.md](NOTES.md).

## Status

The demo works. Not tested yet: the real infrared sender and switch, the mini PC,
the NixOS install, and the d-pad on the actual streaming sites.

## Safety

- A phone needs the code on the TV before it can do anything.
- The hub answers only to its own computer.
- Traffic from the phone is not encrypted beyond your Wi-Fi's password. Use it at
  home, and never open these ports to the internet.
- Real passwords go in `.env`, `esphome/secrets.yaml` and
  `~/.config/couchcommander/config.json`, none of which are in this repo.

## Credits

The font is Bricolage Grotesque, under the SIL Open Font License. The switch's
infrared codes come from [Flipper-IRDB](https://github.com/Lucaslhm/Flipper-IRDB).

Licensed under the [MIT License](LICENSE).
