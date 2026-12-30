# Installs the mini PC. Starts by itself when you boot from the USB stick.
clear
echo "Couch Commander installer"
echo
[ -d /sys/firmware/efi ] || {
  echo "This computer started in the old BIOS mode. Switch it to UEFI and try again."
  exit 1
}

# The drive we started from must not be on the list
STICK=$(lsblk -lnso NAME,TYPE "$(findmnt -no SOURCE /iso)" | awk '$2 != "part" { print $1; exit }')
mapfile -t DISKS < <(lsblk -dno NAME,TYPE | awk -v stick="$STICK" '$2 == "disk" && $1 != stick && $1 !~ /^(zram|loop|fd)/ { print $1 }')
[ ${#DISKS[@]} -gt 0 ] || { echo "No drive found to install on."; exit 1; }

echo "Drives in this computer:"
for i in "${!DISKS[@]}"; do
  echo "  $((i + 1)). $(lsblk -dno SIZE,MODEL "/dev/${DISKS[$i]}")"
  lsblk -no FSTYPE,LABEL "/dev/${DISKS[$i]}" | awk 'NF { print "       has: " $0 }'
done
echo
read -r -p "Number of the drive to install on: " PICK
if ! [[ "$PICK" =~ ^[1-9][0-9]?$ ]] || [ "$PICK" -gt ${#DISKS[@]} ]; then
  echo "Not a drive. Nothing was changed. Try again with: sudo couch-install"
  exit 1
fi
DISK=/dev/${DISKS[$((PICK - 1))]}

echo
echo "This ERASES EVERYTHING on $(lsblk -dno SIZE,MODEL "$DISK")"
read -r -p "Type ERASE to go ahead: " SURE
[ "$SURE" = ERASE ] || { echo "Nothing was changed. Try again with: sudo couch-install"; exit 1; }

echo
echo "Choose a password for $ACCOUNT. You need it for SSH and sudo."
while true; do
  read -r -s -p "Password: " PASSWORD; echo
  read -r -s -p "Again: " AGAIN; echo
  [ -n "$PASSWORD" ] && [ "$PASSWORD" = "$AGAIN" ] && break
  echo "Those don't match, or were empty."
done

echo
echo "Setting up the drive"
umount -R /mnt 2>/dev/null || true
wipefs -aq "$DISK"
sgdisk --zap-all "$DISK" >/dev/null
sgdisk -n 1:0:+1G -t 1:ef00 -n 2:0:0 -t 2:8300 "$DISK" >/dev/null
partprobe "$DISK"
udevadm settle
case "$DISK" in *[0-9]) P=p ;; *) P= ;; esac
mkfs.vfat -F 32 -n BOOT "$DISK${P}1" >/dev/null
mkfs.ext4 -qF -L nixos "$DISK${P}2"
mount "$DISK${P}2" /mnt
mkdir /mnt/boot
mount -o umask=0077 "$DISK${P}1" /mnt/boot

echo "Installing. This takes about 10 minutes."
nixos-install --root /mnt --system "$SYSTEM" --no-root-passwd --no-channel-copy
echo "$ACCOUNT:$PASSWORD" | nixos-enter --root /mnt -- "$SYSTEM/sw/bin/chpasswd"

umount -R /mnt
echo
read -r -p "Done. Take the USB stick out, then press Enter to restart. "
reboot
