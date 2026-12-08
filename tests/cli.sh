#!/usr/bin/env bash
# Uji perilaku kataperla setelah paket terpasang (dalam container archlinux).
set -euo pipefail
fail=0
expect() { # expect "deskripsi" "teks" "keluaran"
  if grep -qF -- "$2" <<<"$3"; then echo "ok  - $1"; else echo "GAGAL - $1: '$2' tidak ada"; echo "$3"; fail=1; fi
}
out=$(kataperla version);        expect "version"        "kataperla 0." "$out"
out=$(kataperla help);           expect "help"           "kataperla doctor" "$out"
out=$(kataperla tune);           expect "tune default"   "standar" "$out"
expect "tune pilihan" "senyap" "$out"
out=$(kataperla info);           expect "info"           "Kernel" "$out"
out=$(kataperla doctor --ci 2>&1 || true); expect "doctor jalan" "== Hardware ==" "$out"
kataperla tune senyap >/dev/null 2>&1 || true
expect "tune disimpan" "senyap" "$(cat /var/lib/kataperla/tune-profile)"
for f in /usr/lib/systemd/system/kataperla-tune.service \
         /usr/share/color-schemes/KataperlaOnyxNight.colors \
         /usr/share/color-schemes/KataperlaBoneDay.colors \
         /usr/share/wallpapers/Kataperla-Onyx-Night/contents/images/3840x2160.png \
         /usr/share/kataperla/palette.json /usr/share/kataperla/logo.svg \
         /etc/kataperla/tune.d/tempa.conf; do
  if [ -f "$f" ]; then echo "ok  - ada $f"; else echo "GAGAL - hilang $f"; fail=1; fi
done
[ "$fail" = 0 ] && echo "Uji CLI lulus." || exit 1
