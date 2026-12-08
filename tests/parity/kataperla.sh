#!/usr/bin/env bash
# kataperla — pintu perintah Kataperla OS.
# Practice makes pearls.
set -uo pipefail

KP_VERSION="@VERSION@"
ETC=/etc/kataperla
STATE=/var/lib/kataperla

if [ -t 1 ]; then B=$'\e[1m'; D=$'\e[2m'; R=$'\e[0m'; OK=$'\e[38;2;143;166;126m'; BAD=$'\e[38;2;201;107;96m'; WARN=$'\e[38;2;181;139;100m'
else B=; D=; R=; OK=; BAD=; WARN=; fi

say()  { printf '%s\n' "$*"; }
head1(){ printf '\n%s== %s ==%s\n' "$B" "$*" "$R"; }
ok()   { printf '  %s✓%s %s\n' "$OK" "$R" "$*"; }
warn() { printf '  %s!%s %s\n' "$WARN" "$R" "$*"; WARNS=$((WARNS+1)); }
bad()  { printf '  %s✗%s %s\n' "$BAD" "$R" "$*"; FAILS=$((FAILS+1)); }
die()  { printf '%skataperla:%s %s\n' "$BAD" "$R" "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
need_root() { [ "$(id -u)" = 0 ] || exec sudo -- "$0" "$@"; }
WARNS=0; FAILS=0

usage() {
cat <<EOF
${B}Kataperla OS${R} ${D}$KP_VERSION — Practice makes pearls.${R}

  kataperla info                 ringkasan mesin
  kataperla doctor [--ci]        cek kesehatan sistem
  kataperla update               snapshot, lalu perbarui semua (pacman + flatpak)
  kataperla snapshot [catatan]   buat snapshot btrfs sekarang
  kataperla rollback             daftar snapshot + cara kembali
  kataperla rollback restore N   kembalikan berkas sistem ke snapshot N
  kataperla tune                 status profil hardware
  kataperla tune standar|senyap|tempa
  kataperla theme night|day      tema Onyx Night / Bone Day
  kataperla version
EOF
}

# ---------------------------------------------------------------- info
cmd_info() {
  local PRETTY_NAME; PRETTY_NAME=$(. /etc/os-release 2>/dev/null; echo "${PRETTY_NAME:-}")
  local cpu gpu mem
  cpu=$(awk -F': ' '/model name/{print $2; exit}' /proc/cpuinfo 2>/dev/null)
  gpu=$( (lspci 2>/dev/null || true) | awk -F': ' '/VGA|3D/{print $2}' | paste -sd ';' -)
  mem=$(awk '/MemTotal/{printf "%.1f GiB", $2/1048576}' /proc/meminfo)
  say "${B}${PRETTY_NAME:-Kataperla OS}${R}  ${D}kataperla $KP_VERSION${R}"
  say "  Kernel   $(uname -r)"
  say "  CPU      ${cpu:-?}"
  say "  GPU      ${gpu:-?}"
  say "  RAM      $mem"
  say "  Profil   $(tune_current)"
  say "  Root     $(findmnt -no SOURCE,FSTYPE / 2>/dev/null)"
}

# ---------------------------------------------------------------- doctor
cmd_doctor() {
  local ci=0; [ "${1:-}" = "--ci" ] && ci=1
  head1 "Sistem"
  ok "kernel $(uname -r)"
  if [ -d /sys/firmware/efi ]; then ok "boot UEFI"; else warn "boot BIOS lama (bukan UEFI)"; fi
  local fstype; fstype=$(findmnt -no FSTYPE / 2>/dev/null)
  if [ "$fstype" = btrfs ]; then ok "root btrfs"; else warn "root $fstype (snapshot butuh btrfs)"; fi
  if have systemctl && [ -d /run/systemd/system ]; then
    local failed; failed=$(systemctl --failed --no-legend --plain 2>/dev/null | awk '{print $1}' | paste -sd ' ' -)
    if [ -z "$failed" ]; then ok "tidak ada layanan systemd yang gagal"; else bad "layanan gagal: $failed"; fi
  else
    warn "systemd tidak berjalan (container/chroot?)"
  fi
  local use; use=$(df -P / | awk 'NR==2{gsub("%","",$5); print $5}')
  if [ "${use:-0}" -lt 85 ]; then ok "disk / terpakai ${use}%"; else bad "disk / hampir penuh (${use}%)"; fi

  head1 "Paket"
  if [ -e /var/lib/pacman/db.lck ]; then bad "pacman terkunci (/var/lib/pacman/db.lck)"; else ok "pacman tidak terkunci"; fi
  if grep -q '^\[kataperla\]' /etc/pacman.conf 2>/dev/null; then ok "repo [kataperla] aktif"; else warn "repo [kataperla] belum ada di /etc/pacman.conf"; fi
  local pacnew; pacnew=$(find /etc -name '*.pacnew' 2>/dev/null | wc -l)
  if [ "$pacnew" = 0 ]; then ok "tidak ada .pacnew"; else warn "$pacnew berkas .pacnew perlu digabung (pacdiff)"; fi
  if [ $ci = 0 ] && have checkupdates; then
    local n; n=$(checkupdates 2>/dev/null | wc -l)
    if [ "$n" = 0 ]; then ok "sistem mutakhir"; else warn "$n pembaruan tersedia (kataperla update)"; fi
  fi

  head1 "Snapshot"
  if have snapper; then
    if snapper list-configs 2>/dev/null | grep -q '^root'; then
      local last; last=$(snapper -c root list --columns date 2>/dev/null | tail -1 | sed 's/^[[:space:]]*//')
      ok "snapper root aktif (terakhir: ${last:-belum ada})"
    else warn "snapper terpasang tapi konfigurasi root belum dibuat"; fi
  else warn "snapper tidak terpasang"; fi

  head1 "Hardware"
  if grep -q 'AuthenticAMD' /proc/cpuinfo 2>/dev/null; then
    local drv; drv=$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_driver 2>/dev/null)
    if [[ "$drv" == amd-pstate* ]]; then ok "driver CPU $drv"; else warn "driver CPU ${drv:-?} (harapan: amd-pstate-epp)"; fi
    if [ -d /sys/kernel/ryzen_smu_drv ]; then ok "ryzen_smu dimuat (tuning CPU dari OS bisa)"; else warn "ryzen_smu belum dimuat (CO/PBO hanya lewat BIOS)"; fi
  fi
  if have nvidia-smi; then
    if nvidia-smi -L >/dev/null 2>&1; then ok "GPU NVIDIA: $(nvidia-smi --query-gpu=name,driver_version --format=csv,noheader | head -1)"
    else bad "nvidia-smi ada tapi driver tidak merespons"; fi
  fi
  if have sensors; then
    local t; t=$(sensors 2>/dev/null | awk '/^Tctl:/{gsub(/[+°C]/,"",$2); print int($2); exit}')
    if [ -n "$t" ]; then
      if [ "$t" -lt 85 ]; then ok "suhu CPU ${t}°C"; else bad "suhu CPU ${t}°C (tinggi)"; fi
    else warn "sensor Tctl tidak terbaca"; fi
  else warn "lm_sensors tidak terpasang"; fi
  ok "profil tuning: $(tune_current)"

  printf '\n'
  if [ $FAILS -gt 0 ]; then say "${BAD}${FAILS} masalah${R}, ${WARNS} peringatan."; return 1; fi
  say "${OK}Sehat.${R} ${WARNS} peringatan."
}

# ---------------------------------------------------------------- update / snapshot / rollback
cmd_snapshot() {
  need_root snapshot "$@"
  have snapper || die "snapper tidak terpasang"
  local n; n=$(snapper -c root create --cleanup-algorithm number --print-number --description "${*:-manual}") || die "gagal membuat snapshot"
  say "Snapshot #$n dibuat."
}

cmd_update() {
  need_root update "$@"
  if have snapper && snapper list-configs 2>/dev/null | grep -q '^root'; then
    local n; n=$(snapper -c root create --cleanup-algorithm number --print-number --description "sebelum kataperla update")
    say "Snapshot #$n dibuat sebelum update (snap-pac juga membuat pre/post)."
  else
    warn "snapper belum aktif: update tanpa snapshot"
  fi
  pacman -Syu || die "pacman gagal; kembali dengan: kataperla rollback"
  if have flatpak; then flatpak update -y --noninteractive || warn "flatpak update gagal"; fi
  local pacnew; pacnew=$(find /etc -name '*.pacnew' 2>/dev/null)
  [ -n "$pacnew" ] && { say "Berkas .pacnew perlu digabung:"; say "$pacnew"; }
  say "Selesai. Jalankan 'kataperla doctor' untuk cek."
}

cmd_rollback() {
  have snapper || die "snapper tidak terpasang"
  if [ "${1:-}" = restore ]; then
    local n="${2:-}"; [[ "$n" =~ ^[0-9]+$ ]] || die "pakai: kataperla rollback restore N"
    need_root rollback restore "$n"
    say "Berkas sistem akan dikembalikan ke keadaan snapshot #$n (folder /home tidak disentuh)."
    read -r -p "Ketik YA untuk lanjut: " a; [ "$a" = YA ] || die "dibatalkan"
    snapper -c root create --print-number --description "sebelum restore ke #$n" >/dev/null
    snapper -c root undochange "$n"..0 && say "Selesai. Reboot disarankan."
    return
  fi
  snapper -c root list
  cat <<EOF

Cara kembali:
  1) Sistem tidak bisa boot: di menu GRUB pilih "Arch Linux snapshots", boot snapshot yang sehat,
     lalu jalankan: kataperla rollback restore <nomor>
  2) Sistem masih jalan: kataperla rollback restore <nomor>
EOF
}

# ---------------------------------------------------------------- tune
tune_current() { cat "$STATE/tune-profile" 2>/dev/null || echo standar; }

tune_apply() {
  local p="$1" f="$ETC/tune.d/$1.conf"
  [ -f "$f" ] || die "profil tidak dikenal: $p (pilihan: $(ls "$ETC/tune.d" 2>/dev/null | sed 's/\.conf$//' | paste -sd ' ' -))"
  # Nilai default; profil mengisi yang perlu. Kosong = tidak disentuh.
  local PPD="" EPP="" PPT="" TDC="" EDC="" TCTL="" CO_CORES="" CO_ALL="" GPU_POWER_W=""
  local ZENSMU_ENABLE=0
  # shellcheck disable=SC1090,SC1091
  [ -f "$ETC/tune.conf" ] && . "$ETC/tune.conf"
  # shellcheck disable=SC1090
  . "$f"
  say "${B}Profil $p${R}"

  local ppd_done=0
  if [ -n "$PPD" ] && have powerprofilesctl; then
    for _ in 1 2 3 4 5 6 7 8 9 10; do
      if powerprofilesctl set "$PPD" 2>/dev/null; then ok "power-profiles: $PPD"; ppd_done=1; break; fi
      sleep 1
    done
  fi
  if [ $ppd_done = 0 ] && [ -n "$EPP" ] && ls /sys/devices/system/cpu/cpu*/cpufreq/energy_performance_preference >/dev/null 2>&1; then
    for e in /sys/devices/system/cpu/cpu*/cpufreq/energy_performance_preference; do echo "$EPP" > "$e" 2>/dev/null; done
    ok "EPP CPU: $EPP"
  fi

  if [ "$ZENSMU_ENABLE" = 1 ] && have zensmu && [ -d /sys/kernel/ryzen_smu_drv ]; then
    local args=()
    [ -n "$PPT" ]  && args+=(--ppt "${PPT}W")
    [ -n "$TDC" ]  && args+=(--tdc "${TDC}A")
    [ -n "$EDC" ]  && args+=(--edc "${EDC}A")
    [ -n "$TCTL" ] && args+=(--tctl "${TCTL}C")
    if [ ${#args[@]} -gt 0 ]; then zensmu pbo set "${args[@]}" && ok "PBO: ${args[*]}" || warn "zensmu pbo gagal"; fi
    if [ -n "$CO_CORES" ]; then zensmu co set --core "$CO_CORES" && ok "Curve Optimizer per core: $CO_CORES" || warn "zensmu co gagal"
    elif [ -n "$CO_ALL" ]; then zensmu co set --all "$CO_ALL" && ok "Curve Optimizer semua core: $CO_ALL" || warn "zensmu co gagal"; fi
  elif [ -n "$PPT$CO_CORES$CO_ALL" ]; then
    say "  ${D}PBO/CO dilewati: aktifkan ZENSMU_ENABLE=1 di $ETC/tune.conf setelah zensmu + ryzen_smu terpasang.${R}"
  fi

  if [ -n "$GPU_POWER_W" ] && have nvidia-smi && nvidia-smi -L >/dev/null 2>&1; then
    nvidia-smi -pl "$GPU_POWER_W" >/dev/null && ok "batas daya GPU: ${GPU_POWER_W} W" || warn "nvidia-smi -pl gagal"
  fi
}

cmd_tune() {
  case "${1:-status}" in
    status|"") say "Profil aktif: ${B}$(tune_current)${R}"; say "Pilihan: $(ls "$ETC/tune.d" 2>/dev/null | sed 's/\.conf$//' | paste -sd ' ' -)";;
    apply) need_root tune apply; tune_apply "$(tune_current)";;
    *) need_root tune "$1"; tune_apply "$1"; mkdir -p "$STATE"; echo "$1" > "$STATE/tune-profile"; say "Disimpan; diterapkan ulang tiap boot.";;
  esac
}

# ---------------------------------------------------------------- theme
cmd_theme() {
  local mode="${1:-night}" scheme wp
  [ -n "${WAYLAND_DISPLAY:-}${DISPLAY:-}" ] || die "jalankan dari sesi Plasma"
  case "$mode" in
    night) scheme=KataperlaOnyxNight; wp=Kataperla-Onyx-Night;;
    day)   scheme=KataperlaBoneDay;   wp=Kataperla-Bone-Day;;
    *) die "pilihan: night | day";;
  esac
  plasma-apply-lookandfeel -a org.kataperla.desktop >/dev/null 2>&1 || true
  plasma-apply-colorscheme "$scheme"
  plasma-apply-wallpaperimage "/usr/share/wallpapers/$wp/contents/images/3840x2160.svg"
  mkdir -p ~/.local/share/konsole
  sed "s/^ColorScheme=.*/ColorScheme=$scheme/" /usr/share/konsole/Kataperla.profile > ~/.local/share/konsole/Kataperla.profile
  kwriteconfig6 --file konsolerc --group "Desktop Entry" --key DefaultProfile Kataperla.profile
  say "Tema $scheme diterapkan."
}

case "${1:-}" in
  ""|-h|--help|help) usage;;
  info) shift; cmd_info "$@";;
  doctor) shift; cmd_doctor "$@";;
  update) shift; cmd_update "$@";;
  snapshot) shift; cmd_snapshot "$@";;
  rollback) shift; cmd_rollback "$@";;
  tune) shift; cmd_tune "$@";;
  theme) shift; cmd_theme "$@";;
  version|-V|--version) say "kataperla $KP_VERSION";;
  *) usage; exit 2;;
esac
