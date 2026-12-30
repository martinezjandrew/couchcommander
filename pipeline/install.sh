#!/bin/sh
# Installs Couch Commander on an ordinary Ubuntu or Debian desktop. Comes in the
# pipeline's download, next to the two servers: sudo sh install.sh. Safe to run
# again. Couch OS doesn't use this.
set -e
cd "$(dirname "$0")"
[ "$(id -u)" = 0 ] || { echo "Run it with sudo: sudo sh install.sh"; exit 1; }
WHO="${SUDO_USER:-}"

[ -n "$WHO" ] || { echo "Run it with sudo from your own account, not as root."; exit 1; }
command -v firefox-esr >/dev/null || { echo "Install firefox-esr first, from packages.mozilla.org."; exit 1; }
apt-get install -y xdotool
install -m 755 couch-hub couch-remote /usr/local/bin/

mkdir -p /opt/couchcommander /etc/firefox/policies
python3 - <<'PY'
import os, zipfile
with zipfile.ZipFile('/opt/couchcommander/tv-keys.xpi', 'w', zipfile.ZIP_DEFLATED) as z:
    for name in sorted(os.listdir('hub/tv-keys')):
        if not name.endswith('.md'):
            z.write('hub/tv-keys/' + name, name)
PY
install -m 644 hub/policies.json /etc/firefox/policies/policies.json
sed 's/\r$//' hub/open-tv > /usr/local/bin/open-tv
chmod 755 /usr/local/bin/open-tv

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
install -m 644 build /opt/couchcommander/build
echo
echo "Installed. Restart the computer, and the home screen will open by itself."
