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
| `test-vm.nix`, `test-os.sh` | The virtual machine |
| `commands/` | `couch-update`, `couch-check`, `couch-rollback` and the rest |

**Try it:** `test-os.bat` runs it in a virtual machine. **Install it:** `make-usb.bat`
makes the USB stick. Both need Docker Desktop, and are explained in the setup guide.

**Change it:** edit, then

    git add -A && nix flake check --no-build

and push. The mini PC installs what's on `main` that night. Nothing is ever changed by
hand on the machine itself, because the next update would undo it.
