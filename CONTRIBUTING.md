# Contributing

The [README](README.md) says what each folder is. Each has its own README with a map
of its files. The easiest way to see a change is [the demo](demo/README.md), which
needs no hardware.

## Commit messages

They start with what the change is: `feat:`, `fix:`, `docs:`, `refactor:`, `test:` or
`chore:`, with the project in brackets if it's about one:

    fix(tv-keys): stay in the row

Whatever is on `main` gets built, and mini PCs install it that night. So check first:

## Apps

    cd apps
    cargo fmt
    cargo clippy --all-targets
    cargo test

The web pages are plain HTML, CSS and JavaScript, built into the programs. In debug
builds they are read from disk, so a refresh is enough.

A new button for phones starts with a message in [shared](apps/shared/README.md).
Something new for Claude is a function in `apps/hub/src/mcp.rs`.

## Streaming services

Each one has an entry in `apps/hub/tv-keys/skins.js`. How to try a change in Firefox is
in [the add-on's README](apps/hub/tv-keys/README.md).

## What people say

When "Say something" gets a phrase wrong, add it to the tests at the end of
`apps/hub/src/voice.rs`, then make it pass.

## Couch OS

    cd os
    git add -A
    nix flake check --no-build

That finds mistakes without building anything. `test.bat` runs the whole system in a
virtual machine. Nix only sees files that Git knows about, hence the `git add`.

## Build pipeline

    cd pipeline
    npm install
    npx tsc
    npx wrangler deploy --dry-run

What a build does is in `run.sh`. The version of NixOS is in `wrangler.jsonc` and has
to match `os/flake.nix`.

## Never in a commit

Passwords, Wi-Fi names, or anyone's own `config.json`. Real ones go in
`esphome/secrets.yaml` and `~/.config/couchcommander/`, which stay on the computer.
