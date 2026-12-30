# Couch OS: NixOS set up as a media hub. This file is the computer itself: disk,
# startup, network, sign-in.
{
  lib,
  pkgs,
  settings,
  ...
}:
{
  system.stateVersion = "26.11"; # Leave this, also after upgrades
  system.nixos.distroName = "Couch OS"; # Shown in the startup menu
  nixpkgs.hostPlatform = "x86_64-linux";

  # The USB stick makes these two partitions
  fileSystems."/" = {
    device = "/dev/disk/by-label/nixos";
    fsType = "ext4";
    options = [ "noatime" ];
  };
  fileSystems."/boot" = {
    device = "/dev/disk/by-label/BOOT";
    fsType = "vfat";
    options = [ "umask=0077" ];
  };
  zramSwap.enable = true;

  # Real hardware first, then virtual machines for practice runs
  boot.initrd.availableKernelModules = [
    "nvme"
    "ahci"
    "sd_mod"
    "xhci_pci"
    "usb_storage"
    "usbhid"
    "virtio_pci"
    "virtio_blk"
    "virtio_scsi"
    "hv_storvsc"
    "hv_vmbus"
  ];
  hardware.enableRedistributableFirmware = true;
  hardware.cpu.amd.updateMicrocode = true;
  hardware.graphics.enable = true;

  boot.loader = {
    timeout = 3;
    efi.canTouchEfiVariables = true;
    systemd-boot = {
      enable = true;
      editor = false;
      # Every update stays in the startup menu for a while
      configurationLimit = 10;
      # A version that can't even start three times is skipped
      bootCounting.enable = true;
    };
  };
  boot.kernelParams = [ "panic=20" ]; # Restart after a crash instead of hanging

  networking = {
    hostName = settings.hostName;
    networkmanager.enable = true;
  };
  time.timeZone = settings.timeZone;
  i18n.defaultLocale = "en_US.UTF-8";

  # Makes mini-pc.local and hdmi-switch.local work
  services.avahi = {
    enable = true;
    nssmdns4 = true;
    openFirewall = true;
    settings.publish = {
      disable-publishing = false;
      publish-addresses = true;
    };
  };

  # The USB stick asks for this account's password
  users.users.${settings.user} = {
    isNormalUser = true;
    extraGroups = [
      "wheel"
      "networkmanager"
      "video"
      "audio"
      "uinput"
      "dialout" # the XIAO over USB
    ];
    openssh.authorizedKeys.keys = settings.sshKeys;
  };
  services.openssh = {
    enable = true;
    settings = {
      PermitRootLogin = "no";
      PasswordAuthentication = settings.sshKeys == [ ];
      KbdInteractiveAuthentication = false;
    };
  };

  nixpkgs.config.allowUnfreePredicate =
    package:
    builtins.elem (lib.getName package) [
      "claude-code"
      # Keep this list short: it is everything here that isn't open source
    ];
  environment.systemPackages = with pkgs; [
    claude-code
    curl
    esphome
    gh
    git
    htop
    tmux
  ];
  programs.nano.enable = true;

  nix.settings = {
    experimental-features = [
      "nix-command"
      "flakes"
    ];
    auto-optimise-store = true;
  };
  nix.gc = {
    automatic = true;
    dates = "monthly";
    options = "--delete-older-than 60d";
  };
}
