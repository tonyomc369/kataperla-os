#!/usr/bin/env bash
# Pastikan setiap dependensi meta-paket ada di repo resmi Arch (core/extra/multilib).
set -euo pipefail
cd "$(dirname "$0")/.."
grep -q '^\[multilib\]' /etc/pacman.conf || printf '\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n' >> /etc/pacman.conf
pacman -Sy --noconfirm >/dev/null
missing=()
for pb in packages/*/PKGBUILD; do
  # shellcheck disable=SC1090
  deps=$(bash -c "source '$pb' >/dev/null 2>&1; printf '%s\n' \"\${depends[@]}\" \"\${makedepends[@]}\"")
  for d in $deps; do
    d=${d%%[<>=]*}
    [[ "$d" == kataperla-* ]] && continue
    pacman -Sddp --print-format '%n' "$d" >/dev/null 2>&1 || missing+=("$(basename "$(dirname "$pb")"):$d")
  done
done
if ((${#missing[@]})); then printf 'TIDAK ADA DI REPO RESMI:\n  %s\n' "${missing[@]}"; exit 1; fi
echo "Semua dependensi tersedia di repo resmi."
