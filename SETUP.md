# Setup guide

Do one stage at a time and stop if something fails. Indented lines go in the
Terminal app.

## 1. Try Ubuntu, then install it
1. On any computer, download Ubuntu 24.04 LTS Desktop from ubuntu.com and write
   it to an 8 GB or larger USB stick with balenaEtcher. This erases the stick.
2. Boot the mini PC from the stick and choose **Try Ubuntu**.
3. Check Wi-Fi, picture, sound and your streaming sites. GeForce NOW is stage 2b.
4. Happy with it? Install it. **This erases Windows and everything on the PC.**
5. Settings > Power: turn off automatic suspend.

## 1b. SSH, so you can do the rest from the laptop
On the mini PC. This also names it mini-pc:

    sudo apt update && sudo apt install -y openssh-server
    sudo hostnamectl set-hostname mini-pc
    sudo reboot

In PowerShell on the laptop. Replace NAME with your Ubuntu username. If
mini-pc.local is not found, use the mini PC's IP address instead:

    ssh-keygen -t ed25519
    type $env:USERPROFILE\.ssh\id_ed25519.pub | ssh NAME@mini-pc.local "mkdir -p ~/.ssh && chmod 700 ~/.ssh && tr -d '\r' >> ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys"
    ssh NAME@mini-pc.local

If ssh-keygen says a key already exists, answer n and carry on. Once the last
line logs you in **without asking for your Ubuntu password**, turn password
logins off, on the mini PC:

    echo 'PasswordAuthentication no' | sudo tee /etc/ssh/sshd_config.d/10-keys-only.conf
    sudo systemctl restart ssh

Never forward port 22 on your router.

## 2. Basics
Get this folder onto the mini PC. The GitHub repo is private, so sign in first:

    sudo apt install -y gh
    gh auth login
    gh repo clone martinezjandrew/couchcommander ~/couchcommander

Or copy it from PowerShell on the laptop:

    scp -r $env:USERPROFILE\Documents\couchcommander NAME@mini-pc.local:~/

Then over SSH:

    sudo apt update && sudo apt full-upgrade -y
    sudo apt install -y git curl docker.io docker-compose-v2
    cd ~/couchcommander
    cp settings-example.txt .env
    cp esphome/secrets-example.yaml esphome/secrets.yaml
    chmod 600 .env esphome/secrets.yaml

Edit .env and esphome/secrets.yaml and change every password.

The .gitignore file keeps those two files and data/ out of Git. Check it before
you ever commit from this PC:

    git status --ignored

.env and esphome/secrets.yaml must be listed under "Ignored files".

## 2a. Claude on the mini PC
Needs a paid Claude plan. Over SSH:

    sudo apt install -y tmux
    curl -fsSL https://claude.ai/install.sh | bash

Log out and back in, then start it inside tmux so it keeps running after you
disconnect:

    tmux new -A -s claude
    cd ~/couchcommander
    claude --remote-control "Mini PC"

To log in, press c to copy the link, open it on the laptop and paste the code
back if it asks. After that the session also shows up in the Claude app on your
phone. Leave tmux with Ctrl+B, then D. Return with: tmux new -A -s claude

Keep it asking before it runs commands, and read anything that starts with sudo.
Use /permissions to deny reading .env, esphome/secrets.yaml and data/.
After a restart, run the three commands again.

## 2b. GeForce NOW, with the video override
Do this right after the basics. Log in with the normal **Ubuntu** session, not
"Ubuntu on Xorg". This chip's video decoding is off by default in the AMD
driver, so the override line turns it on for GeForce NOW.

    sudo apt install -y flatpak vulkan-tools
    flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
    flatpak remote-add --user --if-not-exists GeForceNOW https://international.download.nvidia.com/GFNLinux/flatpak/geforcenow.flatpakrepo
    flatpak install --user GeForceNOW com.nvidia.geforcenow
    flatpak override --user --env=RADV_EXPERIMENTAL=video_decode com.nvidia.geforcenow

- [ ] Check the driver. This should list h264 and h265:

      RADV_PERFTEST=video_decode vulkaninfo | grep video_decode

- [ ] Restart, start the app (flatpak run com.nvidia.geforcenow) and play a game
      on a free account.
- [ ] Only if that is smooth: pay for one month and try 4K at 60 fps on Ethernet.

To undo the override:

    flatpak override --user --unset-env=RADV_EXPERIMENTAL com.nvidia.geforcenow

## 3. The XIAO and the switch
Test the switch by hand first. Then plug the XIAO into the mini PC by USB:

    ls /dev/ttyACM*
    cd ~/couchcommander/esphome
    sudo docker run --rm -it -v "$PWD":/config --device /dev/ttyACM0 ghcr.io/esphome/esphome run hdmi-switch.yaml --device /dev/ttyACM0

If the first command shows another name, use that instead of ttyACM0. The first
build is slow. Then open http://hdmi-switch.local (user: admin), point the XIAO
at the switch and tap Input 2.

## 4. Couch Commander, the TV home screen and phone remote
Add Firefox ESR from Mozilla. It is the version that allows our own add-on,
which makes websites work with the d-pad:

    sudo install -d -m 0755 /etc/apt/keyrings
    wget -q https://packages.mozilla.org/apt/repo-signing-key.gpg -O- | sudo tee /etc/apt/keyrings/packages.mozilla.org.asc > /dev/null
    echo "deb [signed-by=/etc/apt/keyrings/packages.mozilla.org.asc] https://packages.mozilla.org/apt mozilla main" | sudo tee /etc/apt/sources.list.d/mozilla.list > /dev/null
    sudo apt update && sudo apt install -y firefox-esr

Then Couch Commander itself. The build pipeline (see pipeline/README.md) shows its
own address on its page. Use that here:

    curl -fsSL https://YOUR-BUILDS-ADDRESS/install | sh
    nano ~/.config/couchcommander/config.json

No pipeline? Build it on the mini PC instead of the first line:

    sudo apt install -y rustup && rustup default stable
    cd ~/couchcommander && sudo sh install.sh

In that file, put in the web_password you chose for the XIAO and name your
inputs. No XIAO yet? Replace the contents with {} for now. Any other buttons you
add to the XIAO's firmware show up on the phone within 10 minutes, or right away
after: systemctl --user restart couch-hub

In Settings > System > Users, turn on automatic login. Restart. The TV shows a
QR code: scan it, then type the 4 digits the TV shows. Sign in to each service
once, using the Keyboard and Mouse buttons on the phone.

- **Change the apps:** edit ~/.config/couchcommander/apps.json, then press Home on
  the phone.
- **Get the newest build:** couch-update, then restart. To go back to build 12:
  couch-update 12
- **Something wrong?** systemctl --user status couch-hub couch-remote, and
  journalctl --user -u couch-hub -u couch-remote -n 50
- **Forget all paired phones:** rm ~/.local/share/couchcommander/phones.json
- The browser settings also apply to Ubuntu's own Firefox: it opens the hub as
  its home page. To undo that: sudo rm /etc/firefox/policies/policies.json

The phone's connection is not encrypted beyond your Wi-Fi's own password, so use
it at home only. For passwords you'd rather not send that way, use a keyboard.

## 5. Pi-hole
1. Reserve a fixed address for the mini PC in your router. Put it in .env.
2. Start it:

       cd ~/couchcommander && sudo docker compose --profile pihole up -d

3. Open http://YOUR-ADDRESS:8080/admin.
4. Set the DNS on your phone only to that address. Use it for a few days.
5. Then set it as the DNS server in your router.

**If the internet stops working:** set the router's DNS back to automatic.
Never forward port 53 on your router.

## 6. Home Assistant, when you want it

    cd ~/couchcommander && sudo docker compose --profile homeassistant up -d

Open http://YOUR-ADDRESS:8123. It should find the XIAO by itself.
