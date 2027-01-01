# Hub

Everything about the TV. A small Rust server that shows the home screen, opens
apps, switches HDMI inputs, and knows what's on.

It answers only to the computer it runs on, on port 8090. Phones never talk to it:
they go through the [remote](../remote/README.md).

| | |
|---|---|
| `src/main.rs` | The web server, and who may connect |
| `src/hub.rs` | What's on, and everything that changes it |
| `src/files.rs` | `apps.json` and `config.json`: reading, checking, saving |
| `src/history.rs` | Continue watching |
| `src/voice.rs` | Turns "open Netflix" into something to do |
| `src/search.rs` | How to search each service |
| `src/mcp.rs` | What Claude can do, at `/mcp` |
| `src/devices.rs` | The infrared boxes (ESPHome) |
| `web/` | The home screen |
| `apps.json` | The apps everyone starts with |
| `config-example.json` | How to tell it about an HDMI switch or projector |
| `tv-keys/` | The Firefox add-on, see [its README](tv-keys/README.md) |
| `policies.json`, `open-tv` | Firefox's settings, and what puts it on the screen |

Someone's own apps and devices are in `~/.config/couchcommander/`, read fresh every
time, so changes there need no restart. Phones can arrange apps but never choose a
program to run.

    cargo run -p couch-hub        then open http://localhost:8090

| Setting | For |
|---|---|
| `COUCH_APPS`, `COUCH_CONFIG` | Other places for those two files |
| `COUCH_HUB_HOST` | `0.0.0.0` inside Docker only. It has no passwords |
