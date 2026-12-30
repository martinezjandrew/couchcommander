#!/bin/sh
# Boots a real Linux desktop on a virtual screen, then Couch Commander on top of it.
export DISPLAY=:1 HOME="${HOME:-/home/demo}"
rm -f /tmp/.X1-lock /tmp/.X11-unix/X1
Xvnc :1 -geometry 1280x720 -depth 24 -SecurityTypes None -localhost -AlwaysShared \
     -desktop "Mini PC" >/tmp/xvnc.log 2>&1 &
i=0; while [ ! -e /tmp/.X11-unix/X1 ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done
# Skip XFCE's "choose a panel" question on first start
mkdir -p "$HOME/.config/xfce4/xfconf/xfce-perchannel-xml"
[ -e "$HOME/.config/xfce4/xfconf/xfce-perchannel-xml/xfce4-panel.xml" ] || \
  cp /etc/xdg/xfce4/panel/default.xml "$HOME/.config/xfce4/xfconf/xfce-perchannel-xml/xfce4-panel.xml"
# One workspace, so a stray scroll or shortcut can't leave the hub behind
cat > "$HOME/.config/xfce4/xfconf/xfce-perchannel-xml/xfwm4.xml" <<'XML'
<?xml version="1.0" encoding="UTF-8"?>
<channel name="xfwm4" version="1.0"><property name="general" type="empty">
  <property name="workspace_count" type="int" value="1"/>
  <property name="scroll_workspaces" type="bool" value="false"/>
  <property name="wrap_workspaces" type="bool" value="false"/>
</property></channel>
XML
dbus-launch --exit-with-session xfce4-session >/tmp/desktop.log 2>&1 &
websockify --web "${NOVNC:-/usr/share/novnc}" 6080 localhost:5901 >/tmp/novnc.log 2>&1 &

cd "$(dirname "$0")/.."
python3 demo/room.py >/tmp/room.log 2>&1 &
# Each server comes back by itself if it stops, like it would on the mini PC
keep() { while :; do "$@"; echo "$1 stopped, starting it again"; sleep 1; done; }
export COUCH_CONFIG="$PWD/demo/config.json" COUCH_HUB_HOST="${COUCH_HUB_HOST:-127.0.0.1}"
keep couch-hub &

# Once the desktop is up: no Sticky Keys (five presses of Shift turn it on),
# then the TV's browser
(
  i=0; while [ -z "$(xdotool search --onlyvisible --class xfdesktop 2>/dev/null)" ] && [ $i -lt 60 ]; do sleep 0.5; i=$((i+1)); done
  sleep 1; xkbset -a -sticky
  exec open-tv
) >/tmp/tv.log 2>&1 &
keep couch-remote
