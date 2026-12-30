<p align="center"><img src="../assets/logo.svg" width="160" alt="A red couch in a general's hat"></p>

# Couch OS

What the mini PC runs: NixOS set up as a media hub. It starts straight into Couch
Commander, updates itself at night, and goes back to the last good version when an
update breaks something.

| | |
|---|---|
| `settings.nix` | **Start here.** Name, time zone, Jellyfin, Pi-hole |
| `mini-pc.nix` | The computer: disk, startup, network, sign-in |
| `tv.nix` | The screen, the browser, sound, GeForce NOW |
| `updates.nix` | Nightly updates, checks, going back |
| `extras.nix` | What `settings.nix` can switch on |
| `package.nix` | Builds the hub and the remote |
| `usb.nix`, `build-usb.sh` | The USB stick |
| `test-vm.nix`, `test.sh` | The virtual machine |
| `flake.nix`, `flake.lock` | Ties it together, and pins the exact NixOS version |
| `commands/` | `couch-update`, `couch-check`, `couch-rollback` and the rest |

**Try it:** `test.bat` runs it in a virtual machine. **Install it:** `make-usb.bat`
makes the USB stick. Both need Docker Desktop, and are explained in [the setup guide](../docs/setup.md).

**Change it:** edit, check it as [CONTRIBUTING.md](../CONTRIBUTING.md) says, and push. The mini PC installs what's on `main` that night. Nothing is ever changed by
hand on the machine itself, because the next update would undo it.
