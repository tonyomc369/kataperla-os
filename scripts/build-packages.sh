#!/usr/bin/env bash
# Bangun semua paket di packages/ menjadi repo pacman [kataperla] di OUT (default out/repo).
# Dijalankan di container archlinux sebagai root.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="$(realpath -m "${1:-out/repo}")"
pacman -Syu --noconfirm --needed base-devel python librsvg rust >/dev/null
id builder >/dev/null 2>&1 || useradd -m builder
mkdir -p "$OUT"
work=$(mktemp -d); cp -a packages/. "$work/"; chown -R builder "$work" "$OUT"
for d in "$work"/*/; do
  name=$(basename "$d")
  echo "==> makepkg $name"
  (cd "$d" && sudo -u builder PKGDEST="$OUT" makepkg -f -d --noconfirm --cleanbuild)
done
rm -f "$OUT"/kataperla.db* "$OUT"/kataperla.files*
repo-add -q "$OUT/kataperla.db.tar.gz" "$OUT"/*.pkg.tar.zst
# GitHub Releases tidak menyimpan symlink: ganti dengan salinan.
for l in kataperla.db kataperla.files; do rm -f "$OUT/$l"; cp "$OUT/$l.tar.gz" "$OUT/$l"; done
ls -la "$OUT"
