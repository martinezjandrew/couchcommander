# Infrared sender

Firmware for the XIAO Smart IR Mate, which does what a remote control does: it sends
infrared to the HDMI switch, and later the projector. It runs
[ESPHome](https://esphome.io), so there is no code here, only a description.

1. Copy `secrets-example.yaml` to `secrets.yaml` and fill in your Wi-Fi and new
   passwords. That file never goes on GitHub.
2. Plug the XIAO in by USB and run `esphome run hdmi-switch.yaml`.
3. Open http://hdmi-switch.local (user: admin) and try a button.
4. Tell the hub about it, as in `apps/hub/config-example.json`.

Every button in the file shows up on the phone by itself. Infrared needs a clear line
of sight, and works one way: nothing confirms that the switch heard it.

The codes for the switch were published for its model but haven't been tried on ours.
