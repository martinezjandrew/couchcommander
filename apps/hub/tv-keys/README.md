# TV keys

A Firefox add-on that makes ordinary websites work with arrows, OK and Back.

- **Any website:** arrows move a highlight between things you can press, and rows of
  thumbnails slide along by themselves. While a video fills the screen, OK plays and
  pauses, and left and right skip.
- **Streaming services:** `skins.js` adds what each one needs: what to hide, what to
  highlight first, how big to draw it, and buttons for the phone such as Skip intro.
- **The phone:** `background.js` tells the hub what's showing, and does what it asks,
  such as typing or scrolling.

| | |
|---|---|
| `tv-keys.js` | The highlight, moving, video keys. Runs in every page |
| `watching.js` | What is playing, and describing a page to Claude |
| `skins.js` | One entry per service. Its first lines explain each field |
| `background.js` | The line to the hub |

## Add or fix a service
Edit its entry in `skins.js`. Every line is optional, and one that stops matching is
skipped, so a site's redesign never makes it worse than plain arrows. The entries
were written without access to the real sites, so corrections are very welcome.

To try it: in Firefox, open `about:debugging`, This Firefox, Load Temporary Add-on,
and pick `manifest.json`. The hub has to be running for the phone parts.

The add-on isn't signed by Mozilla, so for good it needs Firefox ESR or Developer
Edition with `xpinstall.signatures.required` off. Couch OS and the demo do that.
