# Gets the newest Couch Commander and NixOS updates.
#   sudo couch-update             get them; they start at the next restart
#   sudo couch-update --restart   the nightly one: not while something plays
REPO="github:martinezjandrew/couchcommander"
STATE=/var/lib/couch
[ "$(id -u)" = 0 ] || { echo "Run it with sudo: sudo couch-update"; exit 1; }

if [ "${1:-}" = --restart ] && grep -qs RUNNING /proc/asound/card*/pcm*p/sub*/status; then
  echo "Something is playing. Trying again tomorrow."
  exit 0
fi

# BUILDS comes from settings.nix. That server says which version passed its
# build, and has our two programs ready-made. It is our own and we reach it over
# https, so what it hands out needs no extra signature.
OPTIONS=()
if [ -n "$BUILDS" ]; then
  VERSION=$(curl -fsSL --retry 3 "$BUILDS/latest") || VERSION=
  if ! [[ "$VERSION" =~ ^([0-9a-f]{40})\ ([0-9a-f]{40})$ ]]; then
    echo "No answer from $BUILDS. Nothing was changed."
    exit 1
  fi
  FLAKE="$REPO/${BASH_REMATCH[1]}?dir=os"
  NIXPKGS="github:NixOS/nixpkgs/${BASH_REMATCH[2]}"
  OPTIONS=(--option extra-substituters "$BUILDS/cache?trusted=true")
else
  FLAKE="$REPO?dir=os"
  NIXPKGS="github:NixOS/nixpkgs/nixos-26.11"
fi

echo "Getting updates. This can take a while."
NEW=$(nix build --refresh --no-link --print-out-paths "${OPTIONS[@]}" \
  --override-input nixpkgs "$NIXPKGS" \
  "$FLAKE#nixosConfigurations.mini-pc.config.system.build.toplevel")

if [ "$NEW" = "$(readlink -f /run/current-system)" ]; then
  echo "Nothing new."
  exit 0
fi
if [ "$NEW" = "$(cat "$STATE/bad" 2>/dev/null)" ]; then
  echo "The newest version didn't work last time. Waiting for a newer one."
  exit 0
fi
nix-env --profile /nix/var/nix/profiles/system --set "$NEW"
"$NEW/bin/switch-to-configuration" boot
if [ "${1:-}" = --restart ]; then
  systemctl reboot
else
  echo "Ready. It starts at the next restart: sudo reboot"
fi
