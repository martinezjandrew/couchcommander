# Keeping it up to date, and going back when an update is bad.
#
# NixOS keeps every version of the system next to the others, so "going back"
# means starting the previous one. Your files and logins are not part of it.
{
  lib,
  pkgs,
  settings,
  ...
}:
let
  script =
    name: runtimeInputs:
    pkgs.writeShellApplication {
      inherit name runtimeInputs;
      text = builtins.readFile ./commands/${name}.sh;
    };
  couch-check = script "couch-check" [
    pkgs.curl
    pkgs.libva-utils
    pkgs.procps
    pkgs.systemd
  ];
  couch-update = pkgs.writeShellApplication {
    name = "couch-update";
    runtimeInputs = [
      pkgs.curl
      pkgs.git
      pkgs.gnugrep
      pkgs.nix
      pkgs.systemd
    ];
    text = ''
      BUILDS=${lib.escapeShellArg settings.builds}
    ''
    + builtins.readFile ./commands/couch-update.sh;
  };
  couch-rollback = script "couch-rollback" [
    pkgs.nix
    pkgs.nixos-rebuild
  ];
  couch-health = script "couch-health" [
    couch-check
    pkgs.nix
    pkgs.systemd
  ];
in
{
  environment.systemPackages = [
    couch-check
    couch-update
    couch-rollback
  ];

  # Checks every start. A new version that fails goes back to the last good one.
  systemd.services.couch-health = {
    description = "Check that Couch Commander works";
    wantedBy = [ "multi-user.target" ];
    after = [ "greetd.service" ];
    restartIfChanged = false;
    serviceConfig = {
      Type = "exec";
      ExecStart = lib.getExe couch-health;
      StateDirectory = "couch";
    };
  };

  systemd.services.couch-update = {
    description = "Nightly update";
    wants = [ "network-online.target" ];
    after = [ "network-online.target" ];
    startAt = "05:00";
    restartIfChanged = false;
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${lib.getExe couch-update} --restart";
      StateDirectory = "couch";
    };
  };
}
