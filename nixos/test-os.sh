#!/bin/sh
# Runs inside the nixos/nix container, started by test-os.bat
set -e
mkdir -p /tmp/code
cd /src
cp -r flake.nix flake.lock Cargo.toml Cargo.lock hub remote shared nixos /tmp/code/
export NIX_CONFIG="experimental-features = nix-command flakes"
cd /tmp
nix build "path:/tmp/code#test-vm" --out-link /tmp/vm --print-build-logs
nix build "path:/tmp/code#novnc" --out-link /tmp/novnc --print-build-logs
[ -e /dev/kvm ] || echo "No hardware help for virtual machines here, so this will be very slow."
/tmp/novnc/bin/novnc --listen 6081 --vnc localhost:5900 >/tmp/novnc.log 2>&1 &
echo "STARTING THE VIRTUAL MACHINE"
QEMU_KERNEL_PARAMS="couch.url=$COUCH_URL console=ttyS0" NIX_DISK_IMAGE=/tmp/disk.qcow2 exec /tmp/vm/bin/run-*-vm
