# Home theater and server

Status: planned, nothing is installed yet (29 December 2026).

## Hardware
| Item | Details | State |
|---|---|---|
| Mini PC | Beelink SER3, Ryzen 3 3200U (2 cores), 16 GB RAM, 500 GB SSD | Bought |
| HDMI switch | ROOFULL HDSW0032M1, 5 inputs, 4K60, optical out. No remote or power adapter | Bought on eBay |
| Switch power | 5 V DC, 1 A or more, barrel plug, size unknown | Needed |
| IR sender | Seeed XIAO Smart IR Mate (ESP32-C3), IR out GPIO3, IR in GPIO4 | Ordered |
| Projector | Vankyo with Roku, exact model unknown. UHD upgrade later | Owned |
| Streaming box | onn 4K, spare | Owned |
| UHD Blu-ray player | Standalone player | Later |

## Planned inputs
1 = mini PC, 2 = UHD player, 3 to 5 = free

## Signal path
Sources -> switch -> HDMI -> projector. Switch optical out -> speakers.
Set the switch's audio mode to 5.1CH for optical, or 2CH if there is no sound.

## IR codes (NEC, address 0x01), published for HDSW0032M1, not yet tested here
| Button | Code | Button | Code |
|---|---|---|---|
| 1 | 0x1B | Auto | 0x0E |
| 2 | 0x1E | ARC | 0x0F |
| 3 | 0x0D | Power on | 0x5C |
| 4 | 0x12 | Power off | 0x1F |
| 5 | 0x10 | Up / Down | 0x0C / 0x05 |

ESPHome wants each byte with its inverse in front, so 0x1B is written 0xE41B.
IR is one-way: the page shows the last input sent, not the real one.
Without a remote: hold Switch on the panel for 3 s to toggle auto-switching
(1 flash = on, 3 flashes = off).

## Projector IR codes (Optoma PK31, from its manual, not yet tested)
| Button | Code | Button | Code |
|---|---|---|---|
| Power | 32 CD 02 FD | Volume up | 32 CD 8C 73 |
| Source | 32 CD C3 3C | Volume down | 32 CD 8F 70 |
| Home | 32 CD A0 5F | Mute | 32 CD 52 AD |

Off takes two presses of Power within 15 seconds.

## Decisions
- Couch OS is our name for NixOS 26.11 as described in os/. Chosen over Ubuntu and Arch because every
  update can be undone, and the whole system is in this repo. GeForce NOW is only
  supported by NVIDIA on Ubuntu and SteamOS, but runs as a Flatpak elsewhere.
- The screen is Sway without a desktop: one page for the browser, one for apps.
- Firefox ESR, because it accepts our own add-on. Chrome is faster on heavy web
  apps, but the add-on would need porting. Compare both on the real chip.
- Couch Commander is ours: two Rust servers, hub/ for the TV and remote/ for the
  phone, plus the hub/tv-keys add-on for Firefox ESR. It replaced Glide on 2026-12-29.
  Tested in Docker against a stand-in streaming site and a simulated XIAO, not
  yet on real hardware, Wayland, or Netflix, Disney+ and the rest.
- Decided: all streaming runs on the mini PC, no streaming stick. The cost is
  picture quality on Linux: Netflix goes up to 1080p, Disney+ has been measured at
  480p and Prime Video is SD only. No service streams 4K to desktop Linux. Check how both look on the projector before changing anything.
- Later: the audio receiver, model unknown. The onn remote was programmed to work
  it, so it takes infrared, and the XIAO can learn its codes from the onn remote.
  The phone's volume buttons should then go to the receiver, not the mini PC.
- TV skins (apps/hub/tv-keys/skins.js) still have to be checked on each real service,
  signed in. Tested so far only on stand-in pages.
- Idea: open Disney+ and Prime on the onn box, switching inputs, for a better
  picture. It can be controlled over the network.
- Jellyfin and Pi-hole are NixOS services, off until switched on in settings.nix.
  Home Assistant can join them later.
- GeForce NOW: 4K at 60 fps is likely but untested on this chip (Vega 3). The
  AMD driver keeps its Vulkan video decoding off by default, so the setup
  turns it on for GeForce NOW. Test on a free account before paying for 4K.
- No service is exposed to the internet.

## Addresses
| Service | Address |
|---|---|
| Switch page | http://hdmi-switch.local |
| Couch Commander remote | http://MINI-PC-IP:8800 |
| Couch Commander hub | http://localhost:8090, on the mini PC only |
| Pi-hole | http://mini-pc.local:8081/admin |
| Jellyfin | http://mini-pc.local:8096 |
