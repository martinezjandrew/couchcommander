#!/bin/sh
# Runs inside the nixos/nix container, started by make-usb.bat
set -e
mkdir -p /tmp/code
cd /src
cp -r flake.nix flake.lock Cargo.toml Cargo.lock hub remote shared nixos /tmp/code/
export NIX_CONFIG="experimental-features = nix-command flakes"
nix build "path:/tmp/code#usb" --out-link /tmp/usb --print-build-logs
echo "Copying it to your folder"
cp -L /tmp/usb/iso/couchcommander-usb.iso /src/couchcommander-usb.iso
