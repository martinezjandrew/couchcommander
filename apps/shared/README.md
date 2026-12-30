# Shared

What the [hub](../hub/README.md) and the [remote](../remote/README.md) have in
common, so they can't misunderstand each other:

- `ToHub`: everything the remote can ask the hub for
- `FromHub` and `State`: what the hub says back, which phones draw themselves from
- A little code both use to serve their pages and to stop neatly

To add a button that does something new: add it to `ToHub` here, handle it in
`hub/src/hub.rs`, and allow phones to send it in `ForHub` in `remote/src/main.rs`.
The compiler points out any place you forgot.
