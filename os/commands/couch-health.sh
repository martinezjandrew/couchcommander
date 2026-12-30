# Runs after every start. See updates.nix.
STATE=/var/lib/couch
NOW=$(readlink -f /run/current-system)

for _ in $(seq 20); do
  if couch-check; then
    echo "$NOW" > "$STATE/good"
    exit 0
  fi
  sleep 10
done

GOOD=$(cat "$STATE/good" 2>/dev/null || true)
if [ ! -e "$GOOD" ] || [ "$GOOD" = "$NOW" ]; then
  echo "Something is wrong, but there is no other version known to be good."
  exit 1
fi
echo "This version doesn't work. Going back to the last good one."
echo "$NOW" > "$STATE/bad"
nix-env --profile /nix/var/nix/profiles/system --set "$GOOD"
"$GOOD/bin/switch-to-configuration" boot
systemctl reboot
