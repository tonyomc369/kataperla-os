#!/usr/bin/env bash
# Uji perilaku kataperla setelah paket terpasang (dalam container archlinux).
set -euo pipefail
kataperla version | grep -q '^kataperla [0-9]'
kataperla help | grep -q 'kataperla doctor'
kataperla tune | grep -q 'Profil aktif: .*standar'
kataperla tune | grep -q 'senyap'
kataperla doctor --ci || true          # container: boleh ada peringatan
kataperla info | grep -q 'Kernel'
test -f /usr/lib/systemd/system/kataperla-tune.service
test -f /usr/share/color-schemes/KataperlaOnyxNight.colors
test -f /usr/share/wallpapers/Kataperla-Onyx-Night/contents/images/3840x2160.png
test -f /usr/share/kataperla/palette.json
kataperla tune senyap >/dev/null 2>&1 || true
grep -qx senyap /var/lib/kataperla/tune-profile
echo "Uji CLI lulus."
