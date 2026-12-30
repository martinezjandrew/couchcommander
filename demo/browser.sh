#!/bin/sh
# Sets up the demo's Firefox: its settings, our add-on, and open-tv
set -e
cd "$(dirname "$0")/../apps/hub"
mkdir -p /opt/couchcommander /etc/firefox/policies
python3 - <<'PY'
import os, zipfile
with zipfile.ZipFile('/opt/couchcommander/tv-keys.xpi', 'w', zipfile.ZIP_DEFLATED) as z:
    for name in sorted(os.listdir('tv-keys')):
        if not name.endswith('.md'):
            z.write('tv-keys/' + name, name)
PY
install -m 644 policies.json /etc/firefox/policies/policies.json
sed 's/\r$//' open-tv > /usr/local/bin/open-tv
chmod 755 /usr/local/bin/open-tv
