# The mini PC's system in a virtual machine, to try it without the mini PC.
# test-os.bat starts it. Same system, minus what makes no sense in here.
{
  lib,
  pkgs,
  modulesPath,
  couch,
  settings,
  ...
}:
{
  imports = [ "${modulesPath}/virtualisation/qemu-vm.nix" ];

  virtualisation = {
    memorySize = 4096;
    cores = 4;
    diskSize = 16 * 1024;
    forwardPorts = [
      {
        from = "host";
        host.port = 8800;
        guest.port = 8800;
      }
      {
        from = "host";
        host.port = 2222;
        guest.port = 22;
      }
    ];
    # The TV's picture. nixos/test-os.sh shows it in a browser.
    qemu.options = [
      "-vnc 127.0.0.1:0"
      "-serial stdio"
    ];
  };

  # Everything that happens inside ends up in os-log.txt
  boot.kernelParams = [ "console=ttyS0" ];
  services.journald.settings.Journal = {
    ForwardToConsole = true;
    TTYPath = "/dev/ttyS0";
    MaxLevelConsole = "info";
  };

  users.users.${settings.user}.initialPassword = "test";

  # The TV would show the virtual machine's own address, which phones can't
  # reach. test-os.bat passes the laptop's.
  systemd.user.services.couch-remote.serviceConfig.ExecStart = lib.mkForce (
    pkgs.writeShellScript "couch-remote" ''
      export COUCH_URL=$(${lib.getExe pkgs.gnused} -n 's/.*couch\.url=\([^ ]*\).*/\1/p' /proc/cmdline)
      exec ${lib.getExe' couch "couch-remote"}
    ''
  );

  # Several GB that can't show any video in here, and updates for a system that
  # is thrown away
  systemd.services.geforce-now.enable = lib.mkForce false;
  systemd.timers.geforce-now.enable = lib.mkForce false;
  systemd.timers.couch-update.enable = lib.mkForce false;
}
