# Setup guide

Do one stage at a time and stop if something fails. Indented lines are typed on
the mini PC, over SSH unless it says otherwise.

The mini PC runs Couch OS, which is NixOS set up as a media hub. The whole system
is described in `os/`, so the way to
change something is: edit the file, commit and push. The mini PC picks it up that
night, or right away with `sudo couch-update`.

## 1. Make the USB stick
On the laptop, with Docker Desktop running:

1. Look through `os/settings.nix`: your user name, time zone and so on.
2. Double-click `make-usb.bat` in `os/`. The first time can take an hour or so.
3. Write `couch-os.iso` to a USB stick of 16 GB or more with
   balenaEtcher. This erases the stick.

## 2. Try the system without the mini PC
Double-click `test.bat` in `os/`. It runs the same system in a virtual machine and gives
you two addresses: one for the TV's screen, in your browser, and one for your phone.
To look inside: `ssh -p 2222 andrew@localhost`, with the password `test`.

It is slow, forgets everything when you close it, and can't show how video, sound
or GeForce NOW will do.

To practice installing too, use the USB image in VirtualBox: a new machine of type
"Other Linux (64-bit)" with couch-os.iso as its disc, 4 GB of memory, a
40 GB disk, **Enable EFI** on, and its network set to "Bridged Adapter".

## 3. Test the real mini PC before erasing it
Start the mini PC from a USB stick with **Ubuntu Desktop** and choose Try Ubuntu.
This is only a test and changes nothing on the drive. Use the TV and Ethernet.

1. Play something on Netflix and YouTube in Firefox. Check picture and sound.
2. Try GeForce NOW:

       sudo apt install -y flatpak
       flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
       flatpak remote-add --user --if-not-exists GeForceNOW https://international.download.nvidia.com/GFNLinux/flatpak/geforcenow.flatpakrepo
       flatpak install --user -y GeForceNOW com.nvidia.geforcenow
       flatpak override --user --env=RADV_EXPERIMENTAL=video_decode com.nvidia.geforcenow
       flatpak run com.nvidia.geforcenow

3. Play for 10 minutes on a free account. Only pay for 4K if that is smooth.

## 4. Install
1. Connect Ethernet and a keyboard. Turn off Secure Boot in the BIOS.
2. Start from the Couch Commander stick. The installer opens by itself.
3. Pick the drive, type ERASE, choose a password. **This erases Windows and
   everything else on that drive.**
4. Take the stick out when it says so. The TV shows a QR code: scan it, then type
   the 4 digits from the TV.
5. Sign in to each service once, using Keyboard and Mouse on the phone.

GeForce NOW installs itself in the background. Give it 10 minutes.

Then check it all from the laptop, in PowerShell:

    ssh andrew@mini-pc.local
    couch-check

## 5. SSH without a password
In PowerShell on the laptop:

    ssh-keygen -t ed25519
    type $env:USERPROFILE\.ssh\id_ed25519.pub

Put that line in `sshKeys` in `os/settings.nix`, commit, push, then on the mini
PC run `sudo couch-update` and restart. From then on SSH only accepts that key. It
is a public key, so it may be on GitHub. Never forward port 22 on your router.

## 6. Claude on the mini PC
Already installed. Needs a paid Claude plan.

    gh auth login
    gh repo clone martinezjandrew/couchcommander ~/couchcommander
    tmux new -A -s claude
    claude mcp add --scope user --transport http couch http://localhost:8090/mcp
    cd ~/couchcommander && claude --remote-control "Mini PC"

The `mcp add` line, once, lets it use the TV: open apps, press buttons, and see the screen.

To sign in, press c to copy the link, open it on the laptop and paste the code
back if it asks. Leave tmux with Ctrl+B, then D. Keep the sudo password, and use
/permissions to deny reading esphome/secrets.yaml and ~/.config/couchcommander.

## 7. The XIAO and the switch
Test the switch by hand first. Plug the XIAO into the mini PC by USB:

    cd ~/couchcommander/esphome
    cp secrets-example.yaml secrets.yaml && chmod 600 secrets.yaml
    nano secrets.yaml
    esphome run hdmi-switch.yaml

Open http://hdmi-switch.local (user: admin), point the XIAO at the switch and tap
Input 2. Then tell Couch Commander about it:

    install -Dm600 /etc/couchcommander/config-example.json ~/.config/couchcommander/config.json
    nano ~/.config/couchcommander/config.json

Put in the web_password from secrets.yaml and name your inputs. Its buttons show
up on the phone within 10 minutes, or right away after:
systemctl --user restart couch-hub

## 8. Jellyfin and Pi-hole
Both are switches in `os/settings.nix`. Set one to true, commit, push,
`sudo couch-update`, restart.

**Jellyfin:** open http://mini-pc.local:8096. Movies go in /srv/media.

**Pi-hole:** open http://mini-pc.local:8081/admin. Reserve a fixed address for the
mini PC in your router. Set the DNS on your phone only to that address and use it
for a few days. Then set it as the DNS server in the router. If the internet stops
working, set the router back to automatic. Never forward port 53.

## Day to day
- **Change the apps:** on the phone, scroll the row of apps to the end and tap Edit.
  They are kept on the mini PC, in ~/.config/couchcommander/apps.json, and updates
  leave them alone.
- **Updates:** every night at 5:00, by themselves: whatever is new on `main`, plus
  NixOS fixes. With a build server (`pipeline/`), only versions that built well. It only restarts when there was something new, and skips the night
  if something is playing. To do it now: `sudo couch-update`.
- **After an update** it checks itself, and goes back to the last good version if
  something is broken.
- **Going back yourself:** `sudo couch-rollback`. If it doesn't start at all, pick
  an older version from the startup menu with a keyboard.
- **Something wrong?** `couch-check`, then
  `journalctl --user -u couch-hub -u couch-remote -u couch-browser -n 50`
- **Forget all paired phones:** rm ~/.local/share/couchcommander/phones.json

Going back changes the system, not your files or sign-ins. It is not a backup.

The phone's connection is not encrypted beyond your Wi-Fi's own password, so use
it at home only. For passwords you'd rather not send that way, use a keyboard.
