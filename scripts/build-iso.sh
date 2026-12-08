#!/usr/bin/env bash
# Bangun live ISO Kataperla di atas profil releng archiso.
# Pakai: build-iso.sh REPO_DIR OUT_DIR   (container archlinux --privileged)
set -euo pipefail
cd "$(dirname "$0")/.."
REPO="$(realpath "${1:?repo dir}")"; OUT="$(realpath -m "${2:-out/iso}")"
pacman -Syu --noconfirm --needed archiso grub >/dev/null
W=$(mktemp -d); P="$W/profile"
cp -a /usr/share/archiso/configs/releng "$P"

# Nama & label
sed -i -e 's/^iso_name=.*/iso_name="kataperla"/' \
       -e 's/^iso_label=.*/iso_label="KATAPERLA_$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m)"/' \
       -e 's/^iso_publisher=.*/iso_publisher="Kataperla <https:\/\/github.com\/tonyomc369\/kataperla-os>"/' \
       -e 's/^iso_application=.*/iso_application="Kataperla OS Live\/Installer"/' "$P/profiledef.sh"
grep -q 'kataperla-install' "$P/profiledef.sh" || sed -i 's|^file_permissions=(|file_permissions=(\n  ["/usr/local/bin/kataperla-install"]="0:0:755"\n  ["/usr/local/bin/kataperla-live-check"]="0:0:755"|' "$P/profiledef.sh"

# Paket tambahan + repo lokal saat build
grep -vE '^\s*(#|$)' iso/packages.extra >> "$P/packages.x86_64"
printf '\n[kataperla]\nSigLevel = Optional TrustAll\nServer = file://%s\n' "$REPO" >> "$P/pacman.conf"

# Berkas live + pacman.conf untuk pemasang
cp -a iso/airootfs/. "$P/airootfs/"
install -Dm644 iso/pacman.conf "$P/airootfs/usr/share/kataperla-iso/pacman.conf"
mkdir -p "$P/airootfs/etc/systemd/system/multi-user.target.wants"
ln -sf /etc/systemd/system/kataperla-live-check.service "$P/airootfs/etc/systemd/system/multi-user.target.wants/kataperla-live-check.service"

# Konsol serial di semua entri boot (uji otomatis; layar tetap konsol utama)
grep -rlE 'archisobasedir' "$P"/{efiboot,grub,syslinux} 2>/dev/null | while read -r f; do
  sed -i -E '/archisobasedir/ s/$/ console=ttyS0,115200 console=tty0/' "$f"
done

mkarchiso -v -w "$W/work" -o "$OUT" "$P"
ls -la "$OUT"
