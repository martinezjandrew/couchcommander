# Remote

Everything about the phone. A small Rust server that shows the remote on phones in
the house, pairs them, and presses keys on this computer. What's on the TV is the
[hub](../hub/README.md)'s job, and the remote passes that on.

| | |
|---|---|
| `src/main.rs` | The web server, and what phones may ask for |
| `src/pairing.rs` | The 4 digits on the TV. 5 wrong tries lock it for a minute |
| `src/keys.rs` | A virtual keyboard and mouse |
| `src/hub_link.rs` | The one connection to the hub |
| `web/` | The remote itself: plain HTML, CSS and JavaScript |
| `web/catalog.json` | The services offered under Edit > Add an app |

    cargo run -p couch-remote     then open http://localhost:8800

A new phone can do nothing until it's paired. What it gets then is kept only as a
hash, so the file of paired phones is no use to anyone. The connection itself isn't
encrypted: it is for a home network, never for the internet.

| Setting | For |
|---|---|
| `COUCH_URL` | The address in the QR code, if it can't find the right one |
| `COUCH_HUB` | Where the hub is. Normally on the same computer |
| `COUCH_DATA` | Where paired phones are kept |

Pressing keys needs access to `/dev/uinput`, or an X11 screen.
