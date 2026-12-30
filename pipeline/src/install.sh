#!/bin/sh
# Installs or updates Couch Commander:   curl -fsSL ORIGIN/install | sh
# Once installed:                        couch-update
# Go to a certain build:                 couch-update 12
set -e
FROM="ORIGIN"

main() {
  BUILD="${1:-$(curl -fsSL "$FROM/latest")}"
  case "$BUILD" in '' | *[!0-9]*) echo "Give a build number, like: couch-update 12"; exit 1 ;; esac
  if [ "$(cat /opt/couchcommander/build 2>/dev/null)" = "$BUILD" ]; then
    echo "Already on build $BUILD."
    exit 0
  fi
  TMP=$(mktemp -d)
  trap 'rm -rf "$TMP"' EXIT
  echo "Getting build $BUILD"
  curl -fsSL "$FROM/builds/$BUILD/couchcommander.tar.gz" -o "$TMP/couch.tar.gz"
  tar -xzf "$TMP/couch.tar.gz" -C "$TMP"
  sudo sh "$TMP/couchcommander/install.sh"
  printf '#!/bin/sh\ncurl -fsSL %s/install | sh -s -- "$@"\n' "$FROM" | sudo tee /usr/local/bin/couch-update >/dev/null
  sudo chmod 755 /usr/local/bin/couch-update
}
main "$@"
