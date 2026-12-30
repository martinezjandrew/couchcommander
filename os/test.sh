#!/bin/sh
# Runs inside the nixos/nix container, started by test.bat
set -e
mkdir -p /tmp/code/apps /tmp/code/os
cp -r /src/apps/Cargo.toml /src/apps/Cargo.lock /src/apps/hub /src/apps/remote /src/apps/shared /tmp/code/apps/
cp -r /src/os/*.nix /src/os/flake.lock /src/os/commands /tmp/code/os/
export NIX_CONFIG="experimental-features = nix-command flakes"
cd /tmp
nix build "path:/tmp/code?dir=os#test-vm" --out-link /tmp/vm --print-build-logs
nix build "path:/tmp/code?dir=os#novnc" --out-link /tmp/novnc --print-build-logs
[ -e /dev/kvm ] || echo "No hardware help for virtual machines here, so this will be very slow."
/tmp/novnc/bin/novnc --listen 6081 --vnc localhost:5900 >/tmp/novnc.log 2>&1 &
echo "STARTING THE VIRTUAL MACHINE"
QEMU_KERNEL_PARAMS="couch.url=$COUCH_URL" NIX_DISK_IMAGE=/tmp/disk.qcow2 exec /tmp/vm/bin/run-*-vm
