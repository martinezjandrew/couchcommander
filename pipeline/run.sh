#!/bin/sh
# Runs inside the container. Builds the hub and the remote, then all of Couch OS
# around them. Only the first two are saved: NixOS offers the rest ready-made.
# http://storage.internal is answered by our Worker, which puts files in R2.
export NIX_CONFIG="experimental-features = nix-command flakes"
SAVE="curl -fsS --retry 3 -o /dev/null -T"
OUT="${OUT:-/tmp/out}"
mkdir -p "$OUT"

build() {
  nix build "github:$REPO/$COMMIT?dir=os#$1" --out-link "$OUT/$1" --print-build-logs \
    --override-input nixpkgs "github:NixOS/nixpkgs/$NIXPKGS"
}

all() {
  set -e
  echo "Couch Commander $COMMIT with NixOS $NIXPKGS"
  build default
  build mini-pc
  date -u
  df -h /

  nix copy --to "file://$OUT/cache" "$OUT/default"
  cd "$OUT/cache"
  # A .narinfo promises that its file is there, so those go last
  for file in nar/* *.narinfo; do $SAVE "$file" "http://storage.internal/cache/$file"; done
  $SAVE /dev/null http://storage.internal/ok
}

(all) > "$OUT/log.txt" 2>&1 &
BUILD=$!
(sleep 5400; echo "Took too long" >> "$OUT/log.txt"; kill $BUILD) 2>/dev/null &
wait $BUILD
CODE=$?
tail -n 40 "$OUT/log.txt"
$SAVE "$OUT/log.txt" http://storage.internal/log.txt
exit $CODE
