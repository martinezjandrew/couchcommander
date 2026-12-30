# Gets the newest Couch Commander and NixOS updates.
#   sudo couch-update             get them; they start at the next restart
#   sudo couch-update --restart   the nightly one: not while something plays
FLAKE="github:martinezjandrew/couchcommander?dir=os"
STATE=/var/lib/couch
[ "$(id -u)" = 0 ] || { echo "Run it with sudo: sudo couch-update"; exit 1; }

if [ "${1:-}" = --restart ] && grep -qs RUNNING /proc/asound/card*/pcm*p/sub*/status; then
  echo "Something is playing. Trying again tomorrow."
  exit 0
fi

echo "Getting updates. This can take a while."
NEW=$(nix build --refresh --no-link --print-out-paths \
  --override-input nixpkgs github:NixOS/nixpkgs/nixos-26.11 \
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
