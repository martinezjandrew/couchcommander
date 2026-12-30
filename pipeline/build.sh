#!/bin/sh
# Tests and builds both servers, then packs them with an installer into
# apps/target/couchcommander.tar.gz. The pipeline runs this on every merge to main.
set -e
cd "$(dirname "$0")/../apps"
cargo fmt --check
cargo test --release --locked
cargo build --release --locked

OUT="${CARGO_TARGET_DIR:-target}"
PACK="$OUT/pack/couchcommander"
rm -rf "$OUT/pack"
mkdir -p "$PACK/hub"
cp ../pipeline/install.sh ../LICENSE "$OUT/release/couch-hub" "$OUT/release/couch-remote" "$PACK/"
cp -r hub/apps.json hub/config-example.json hub/open-tv hub/policies.json hub/tv-keys "$PACK/hub/"
echo "${BUILD:-local}" > "$PACK/build"
tar -czf "$OUT/couchcommander.tar.gz" -C "$OUT/pack" --owner=0 --group=0 couchcommander
