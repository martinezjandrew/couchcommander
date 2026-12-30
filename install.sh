#!/bin/sh
# Installs Couch Commander on Ubuntu or Debian: sudo sh install.sh
# In a download from the pipeline it installs the servers that came with it. In a
# copy of the code it builds them first. Safe to run again.
#   --browser   only set up the TV's browser (used by the Docker demo)
set -e
cd "$(dirname "$0")"
[ "$(id -u)" = 0 ] || { echo "Run it with sudo: sudo sh install.sh"; exit 1; }
WHO="${SUDO_USER:-}"

if [ "$1" != --browser ]; then
  [ -n "$WHO" ] || { echo "Run it with sudo from your own account, not as root."; exit 1; }
  command -v firefox-esr >/dev/null || { echo "Install firefox-esr first, see SETUP.md stage 4."; exit 1; }
  apt-get install -y xdotool
  if [ -e couch-hub ]; then
    BUILT=.
  else
    BUILT=target/release
    apt-get install -y build-essential
    # Built as you, not as root
    sudo -u "$WHO" -H sh -lc 'PATH="$HOME/.cargo/bin:$PATH"; command -v cargo >/dev/null || { echo "Install Rust first: sudo apt install rustup && rustup default stable"; exit 1; }; cargo build --release --locked'
  fi
  install -m 755 "$BUILT/couch-hub" "$BUILT/couch-remote" /usr/local/bin/
fi

mkdir -p /opt/couchcommander /etc/firefox/policies
python3 - <<'PY'
import os, zipfile
with zipfile.ZipFile('/opt/couchcommander/tv-keys.xpi', 'w', zipfile.ZIP_DEFLATED) as z:
    for name in sorted(os.listdir('hub/tv-keys')):
        z.write('hub/tv-keys/' + name, name)
PY
install -m 644 hub/policies.json /etc/firefox/policies/policies.json
sed 's/\r$//' hub/open-tv > /usr/local/bin/open-tv
chmod 755 /usr/local/bin/open-tv
[ "$1" = --browser ] && exit 0

# Let your account press keys, through a virtual keyboard
echo uinput > /etc/modules-load.d/couchcommander.conf
modprobe uinput
echo 'KERNEL=="uinput", GROUP="couchcommander", MODE="0660", OPTIONS+="static_node=uinput"' > /etc/udev/rules.d/70-couchcommander.rules
getent group couchcommander >/dev/null || groupadd --system couchcommander
usermod -aG couchcommander "$WHO"
udevadm control --reload && udevadm trigger --name-match=uinput

HOME_DIR=$(getent passwd "$WHO" | cut -d: -f6)
SETTINGS="$HOME_DIR/.config/couchcommander"
install -d -o "$WHO" -g "$WHO" "$HOME_DIR/.config" "$SETTINGS"
[ -e "$SETTINGS/config.json" ] || install -o "$WHO" -g "$WHO" -m 600 hub/config-example.json "$SETTINGS/config.json"
[ -e "$SETTINGS/apps.json" ] || install -o "$WHO" -g "$WHO" -m 644 hub/apps.json "$SETTINGS/apps.json"

# Two services that start when you log in, so they can open things on the
# screen. KillMode keeps Firefox and games open when the hub restarts.
for part in hub remote; do
  cat > "/etc/systemd/user/couch-$part.service" <<UNIT
[Unit]
Description=Couch Commander $part
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=/usr/local/bin/couch-$part
Restart=always
RestartSec=2
KillMode=process

[Install]
WantedBy=graphical-session.target
UNIT
done
systemctl --global enable couch-hub couch-remote
printf '[Desktop Entry]\nType=Application\nName=Couch Commander\nExec=open-tv\n' > /etc/xdg/autostart/couchcommander.desktop
# Which build this is, for couch-update
if [ -e build ]; then install -m 644 build /opt/couchcommander/build; else rm -f /opt/couchcommander/build; fi
echo
echo "Installed. Restart the computer, and the home screen will open by itself."
