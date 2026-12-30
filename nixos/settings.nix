# The things you're most likely to change. Afterwards: commit, push, and run
# couch-update on the mini PC.
{
  user = "andrew";
  hostName = "mini-pc";
  timeZone = "America/Chicago";

  # Public SSH keys that may log in, such as "ssh-ed25519 AAAA... laptop".
  # Once there is one here, SSH stops accepting passwords.
  sshKeys = [ ];

  # Size of text on websites. 2.0 suits a 4K picture seen from the couch.
  textSize = 1.0;

  # Movies and shows of your own, at http://mini-pc.local:8096
  jellyfin = false;

  # Ad blocking for the whole house, at http://mini-pc.local:8081/admin
  pihole = false;
}
