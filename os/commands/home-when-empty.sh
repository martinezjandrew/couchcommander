# Without this, quitting a game would leave you looking at a black screen
swaymsg --raw --monitor --type subscribe '["window"]' |
  jq --unbuffered --raw-output .change |
  while read -r change; do
    [ "$change" = close ] || continue
    left=$(swaymsg --raw --type get_tree |
      jq '[.. | objects | select(.type? == "workspace" and .name == "apps") | .. | objects | select(.pid?)] | length')
    [ "$left" -gt 0 ] || swaymsg -q workspace tv
  done
