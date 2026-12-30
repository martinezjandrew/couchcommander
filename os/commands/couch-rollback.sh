# Goes back to an older version of the system
[ "$(id -u)" = 0 ] || { echo "Run it with sudo: sudo couch-rollback"; exit 1; }
PROFILE=/nix/var/nix/profiles/system

nixos-rebuild list-generations
echo
read -r -p "Number to go back to, or Enter to stop: " NUMBER
[ -n "$NUMBER" ] || exit 0
[ -e "$PROFILE-$NUMBER-link" ] || { echo "There is no version $NUMBER."; exit 1; }

# So the nightly update doesn't bring this one straight back
mkdir -p /var/lib/couch
readlink -f /run/current-system > /var/lib/couch/bad
nix-env --profile "$PROFILE" --switch-generation "$NUMBER"
"$PROFILE/bin/switch-to-configuration" boot
echo "Done. It starts at the next restart: sudo reboot"
