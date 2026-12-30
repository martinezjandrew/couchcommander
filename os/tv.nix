# What the TV shows: a bare screen with the browser on it, and the two servers.
#
# The screen has two pages. "tv" holds the browser. Anything else that opens,
# such as GeForce NOW, goes to "apps". The Home button goes back to "tv".
{
  config,
  lib,
  pkgs,
  couch,
  settings,
  build,
  ...
}:
let
  script =
    name: runtimeInputs:
    pkgs.writeShellApplication {
      inherit name runtimeInputs;
      text = builtins.readFile ./commands/${name}.sh;
    };
  browser = pkgs.firefox-esr;
  open-tv = script "open-tv" [
    pkgs.sway
    browser
  ];
  home-when-empty = script "home-when-empty" [
    pkgs.sway
    pkgs.jq
  ];
  tv-session = script "tv-session" [ config.programs.sway.package ];
  geforce-now = script "geforce-now" [ pkgs.flatpak ];

  tv-keys = pkgs.runCommand "tv-keys" { nativeBuildInputs = [ pkgs.zip pkgs.jq ]; } ''
    cp -r ${../apps/hub/tv-keys} files
    chmod -R +w files
    cd files
    rm -f README.md
    jq '.version = "1.${build}"' manifest.json > new.json
    mv new.json manifest.json
    mkdir $out
    zip -qr $out/tv-keys.xpi .
  '';

  logo = pkgs.runCommand "couch-logo.png" { nativeBuildInputs = [ pkgs.librsvg ]; } ''
    rsvg-convert --width 320 ${../apps/hub/web/logo.svg} --output $out
  '';
  # The logo in the middle of a black screen, while the computer starts
  splash = pkgs.runCommand "couch-splash" { } ''
    theme=$out/share/plymouth/themes/couch
    mkdir -p $theme
    cp ${logo} $theme/logo.png
    cat > $theme/couch.plymouth <<END
    [Plymouth Theme]
    Name=Couch OS
    ModuleName=script

    [script]
    ImageDir=$theme
    ScriptFile=$theme/couch.script
    END
    cat > $theme/couch.script <<END
    Window.SetBackgroundTopColor(0, 0, 0);
    Window.SetBackgroundBottomColor(0, 0, 0);
    image = Image("logo.png");
    logo = Sprite(image);
    logo.SetX(Window.GetX() + Window.GetWidth() / 2 - image.GetWidth() / 2);
    logo.SetY(Window.GetY() + Window.GetHeight() / 2 - image.GetHeight() / 2);
    END
  '';

  # Services that run while the screen is on
  onScreen = service: {
    wantedBy = [ "sway-session.target" ];
    partOf = [ "sway-session.target" ];
    # So the hub can start anything that is installed
    path = [
      "/run/wrappers"
      "/run/current-system/sw"
    ];
    unitConfig.StartLimitIntervalSec = 0;
    serviceConfig = {
      Restart = "always";
      RestartSec = 2;
    }
    // service.serviceConfig;
  }
  // removeAttrs service [ "serviceConfig" ];
in
{
  boot.plymouth = {
    enable = true;
    theme = "couch";
    themePackages = [ splash ];
  };
  boot.kernelParams = [ "quiet" ];

  programs.sway = {
    enable = true;
    extraPackages = [ ];
  };
  # Software drawing is only for practice in a virtual machine
  environment.sessionVariables.WLR_RENDERER_ALLOW_SOFTWARE = "1";
  environment.etc."sway/config".text = ''
    default_border none
    default_floating_border none
    output * bg ${logo} center #000000
    seat * hide_cursor 2000
    focus_follows_mouse no

    workspace tv
    for_window [app_id="^(?!firefox)"] move container to workspace apps, workspace apps
    for_window [class="^(?!firefox)"] move container to workspace apps, workspace apps

    # Buttons on the phone, and on a keyboard if you plug one in
    bindsym --locked XF86AudioRaiseVolume exec wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 5%+
    bindsym --locked XF86AudioLowerVolume exec wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-
    bindsym --locked XF86AudioMute exec wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle
    bindsym XF86AudioPlay exec playerctl play-pause
    bindsym Mod4+h exec open-tv --front
    bindsym Mod4+Return exec foot

    include /etc/sway/config.d/*
  '';

  # Straight to the TV, without signing in. If the screen ever quits for good,
  # there is a normal sign-in behind it.
  services.greetd = {
    enable = true;
    settings = {
      initial_session = {
        user = settings.user;
        command = lib.getExe tv-session;
      };
      default_session.command = "${lib.getExe pkgs.tuigreet} --greeting 'Couch OS' --cmd ${lib.getExe tv-session}";
    };
  };

  systemd.user.services = {
    couch-hub = onScreen {
      description = "Couch Commander hub";
      serviceConfig = {
        ExecStart = lib.getExe' couch "couch-hub";
        # Keeps games open when the hub restarts
        KillMode = "process";
      };
    };
    couch-remote = onScreen {
      description = "Couch Commander remote";
      serviceConfig.ExecStart = lib.getExe' couch "couch-remote";
    };
    couch-browser = onScreen {
      description = "The TV's browser";
      after = [ "couch-hub.service" ];
      preStart = "until ${lib.getExe pkgs.curl} -s -o /dev/null http://localhost:8090/; do sleep 0.5; done";
      serviceConfig.ExecStart = "${lib.getExe browser} --kiosk http://localhost:8090/";
    };
    home-when-empty = onScreen {
      description = "Back to the home screen when an app closes";
      serviceConfig.ExecStart = lib.getExe home-when-empty;
    };
  };
  networking.firewall.allowedTCPPorts = [ 8800 ]; # the remote
  hardware.uinput.enable = true; # how the remote presses keys

  programs.firefox = {
    enable = true;
    package = browser;
    policies = lib.recursiveUpdate (lib.importJSON ../apps/hub/policies.json).policies {
      ExtensionSettings."tv-keys@homelab".install_url = "file://${tv-keys}/tv-keys.xpi";
      Preferences."layout.css.devPixelsPerPx" = {
        Value = if settings.textSize == 1.0 then "-1.0" else toString settings.textSize;
        Status = "locked";
      };
    };
  };

  security.rtkit.enable = true;
  services.pipewire = {
    enable = true;
    alsa.enable = true;
    pulse.enable = true;
  };

  fonts.packages = [
    pkgs.noto-fonts
    pkgs.noto-fonts-cjk-sans
    pkgs.noto-fonts-color-emoji
  ];

  environment.systemPackages = [
    open-tv
    couch
    pkgs.foot
    pkgs.grim # lets Claude see the screen
    pkgs.playerctl
    pkgs.libva-utils
    pkgs.vulkan-tools
  ];
  environment.etc."couchcommander/config-example.json".source = ../apps/hub/config-example.json;

  # GeForce NOW comes from NVIDIA as a Flatpak, so it installs itself on the
  # first start with internet, and updates once a week
  services.flatpak.enable = true;
  xdg.portal = {
    enable = true;
    wlr.enable = true;
    extraPortals = [ pkgs.xdg-desktop-portal-gtk ];
  };
  systemd.services.geforce-now = {
    description = "Install or update GeForce NOW";
    wantedBy = [ "multi-user.target" ];
    wants = [ "network-online.target" ];
    after = [ "network-online.target" ];
    startAt = "Mon 04:00";
    unitConfig.StartLimitIntervalSec = 0;
    serviceConfig = {
      Type = "exec";
      ExecStart = lib.getExe geforce-now;
      Restart = "on-failure";
      RestartSec = "5min";
    };
  };
}
