# Checks that everything the TV needs is working
FAILED=0
check() {
  if "${@:2}" >/dev/null 2>&1; then
    echo "OK       $1"
  else
    echo "PROBLEM  $1"
    FAILED=1
  fi
}

check "Hub answers" curl -fs -m 5 http://localhost:8090/
check "Remote answers" curl -fs -m 5 http://localhost:8800/
check "Browser is running" pgrep -f 'firefox.*--kiosk'
check "Sound system is running" pgrep -x pipewire
if systemd-detect-virt --quiet; then
  echo "SKIPPED  Video decoding: this is a virtual machine"
else
  check "Video chip decodes H.264" grep 'H264.*VLD' <(vainfo --display drm --device /dev/dri/renderD128 2>/dev/null)
  check "Video chip decodes H.265" grep 'HEVC.*VLD' <(vainfo --display drm --device /dev/dri/renderD128 2>/dev/null)
fi
exit $FAILED
