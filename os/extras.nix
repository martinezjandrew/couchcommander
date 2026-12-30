# Switched on in settings.nix
{
  config,
  lib,
  settings,
  ...
}:
lib.mkMerge [
  (lib.mkIf settings.jellyfin {
    services.jellyfin = {
      enable = true;
      openFirewall = true;
    };
    # May use the graphics chip to convert video
    users.users.${config.services.jellyfin.user}.extraGroups = [
      "render"
      "video"
    ];
    # Put movies in /srv/media, or mount a USB drive there
    systemd.tmpfiles.rules = [ "d /srv/media 0775 ${settings.user} users -" ];
  })

  (lib.mkIf settings.pihole {
    services.pihole-ftl = {
      enable = true;
      openFirewallDNS = true;
      openFirewallWebserver = true;
      settings = {
        dns.upstreams = [
          "1.1.1.1"
          "9.9.9.9"
        ];
        dns.listeningMode = "LOCAL"; # Answers the home network, nobody else
        webserver.api.cli_pw = true;
      };
      lists = [
        {
          url = "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts";
          type = "block";
          enabled = true;
          description = "Ads and malware";
        }
      ];
    };
    services.pihole-web = {
      enable = true;
      ports = [ 8081 ];
    };
  })
]
