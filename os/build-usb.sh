#!/bin/sh
# Runs inside the nixos/nix container, started by make-usb.bat
set -e
mkdir -p /tmp/code/apps /tmp/code/os
cp -r /src/apps/Cargo.toml /src/apps/Cargo.lock /src/apps/hub /src/apps/remote /src/apps/shared /tmp/code/apps/
cp -r /src/os/*.nix /src/os/flake.lock /src/os/commands /tmp/code/os/
export NIX_CONFIG="experimental-features = nix-command flakes"
nix build "path:/tmp/code?dir=os#usb" --out-link /tmp/usb --print-build-logs
echo "Copying it to your folder"
cp -L /tmp/usb/iso/couch-os.iso /src/os/couch-os.iso
