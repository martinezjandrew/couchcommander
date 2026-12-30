# Shows the TV's browser.
#   open-tv --front   bring it to the front
#   open-tv URL       also open this page
swaymsg -q workspace tv
if [ "${1:-}" != --front ]; then
  exec firefox-esr --kiosk "${1:-http://localhost:8090/}"
fi
