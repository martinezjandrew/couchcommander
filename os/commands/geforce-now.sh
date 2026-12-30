# Installs GeForce NOW from NVIDIA, or updates it
flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --if-not-exists GeForceNOW https://international.download.nvidia.com/GFNLinux/flatpak/geforcenow.flatpakrepo
flatpak install --noninteractive --or-update GeForceNOW com.nvidia.geforcenow
# This chip's video decoding is off by default in the AMD driver
flatpak override --env=RADV_EXPERIMENTAL=video_decode com.nvidia.geforcenow
flatpak update --noninteractive
