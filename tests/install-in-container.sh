#!/usr/bin/env bash
# Pasang Kataperla ke disk loop sungguhan (container archlinux --privileged -v /dev:/dev).
# Pakai: install-in-container.sh REPO_DIR DISK_IMG
set -euo pipefail
cd "$(dirname "$0")/.."
REPO="$(realpath "$1")"; IMG="$(realpath -m "$2")"
pacman -Syu --noconfirm --needed arch-install-scripts gptfdisk dosfstools btrfs-progs parted psmisc >/dev/null
grep -q '^\[multilib\]' /etc/pacman.conf || printf '\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n' >> /etc/pacman.conf
conf=$(mktemp); cp /etc/pacman.conf "$conf"
printf '\n[kataperla]\nSigLevel = Optional TrustAll\nServer = file://%s\n' "$REPO" >> "$conf"
truncate -s 30G "$IMG"
LOOP=$(losetup -fP --show "$IMG")
trap 'umount -R /mnt 2>/dev/null || true; losetup -d "$LOOP" 2>/dev/null || true' EXIT
mkdir -p /mnt
KP_UNATTENDED=1 KP_DISK="$LOOP" KP_USER=uji KP_PASSWORD=uji-kataperla KP_HOSTNAME=kataperla \
KP_PACMAN_CONF="$conf" KP_REMOVABLE=1 KP_EXTRA_CMDLINE="console=ttyS0,115200" \
  bash iso/airootfs/usr/local/bin/kataperla-install
echo "Instal ke $LOOP selesai."
