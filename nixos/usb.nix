# The USB stick that installs Couch OS
{
  lib,
  pkgs,
  modulesPath,
  settings,
  miniPc,
  ...
}:
let
  system = miniPc.config.system.build.toplevel;
  couch-install = pkgs.writeShellApplication {
    name = "couch-install";
    runtimeInputs = with pkgs; [
      dosfstools
      e2fsprogs
      gptfdisk
      nixos-install-tools
      parted
      util-linux
    ];
    text = ''
      SYSTEM=${system}
      ACCOUNT=${settings.user}
    ''
    + builtins.readFile ./commands/couch-install.sh;
  };
in
{
  imports = [ "${modulesPath}/installer/cd-dvd/installation-cd-minimal.nix" ];

  nixpkgs.hostPlatform = "x86_64-linux";
  system.nixos.distroName = "Couch OS installer";
  isoImage.storeContents = [ system ];
  isoImage.squashfsCompression = "zstd -Xcompression-level 6";
  image.baseName = lib.mkForce "couchcommander-usb";
  # The stick carries what it needs, so it doesn't have to hold back on this
  boot.supportedFilesystems.zfs = lib.mkForce false;

  environment.systemPackages = [ couch-install ];
  # Starts by itself on the screen, not on other consoles
  programs.bash.loginShellInit = ''
    if [ "$(tty)" = /dev/tty1 ]; then sudo couch-install; fi
  '';
}
