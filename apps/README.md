<p align="center"><img src="../assets/logo.svg" width="160" alt="A red couch in a general's hat"></p>

# Apps

The three Rust projects behind Couch Commander, in one Cargo workspace.

- [hub](hub/README.md): the TV
- [remote](remote/README.md): the phone
- [shared](shared/README.md): the messages between them

`Cargo.toml` ties them together and `Cargo.lock` pins every library's exact version. How to
test and format is in [CONTRIBUTING.md](../CONTRIBUTING.md).
