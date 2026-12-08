#!/usr/bin/env bash
# Uji spesifikasi perintah baru CLI Rust (gaya `rust-anything new`): setiap folder tests/spec/<kasus>/
# berisi cmd, stdout, stderr, code. @VERSION@ di stdout diganti versi terpasang.
# Dijalankan sebagai root di container Arch setelah paket kataperla-cli dipasang.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
ver=$(kataperla version | awk '{print $2}')
# Hanya di CI (container sekali pakai): .pacnew sisa image akan ikut tercetak oleh `update`.
[ "${CI:-}" = true ] && { find /etc -name '*.pacnew' -delete 2>/dev/null || true; }
work=$(mktemp -d); pass=0; fail=0
for d in tests/spec/*/; do
  name=$(basename "$d"); [ "$name" = fixtures ] && continue
  rm -f /var/lib/kataperla/tune-profile /var/lib/kataperla/ai-engine /var/lib/kataperla/ai-url
  env -u DISPLAY -u WAYLAND_DISPLAY bash -c "$(cat "$d/cmd")" </dev/null >"$work/out" 2>"$work/err"
  echo $? > "$work/code"
  sed "s/@VERSION@/$ver/" "$d/stdout" > "$work/want.out"
  ok=1
  for k in out err code; do
    case $k in out) want="$work/want.out";; err) want="$d/stderr";; code) want="$d/code";; esac
    if ! cmp -s "$want" "$work/$k"; then ok=0; echo "GAGAL [$k] - $name"; diff -u "$want" "$work/$k" | head -20; fi
  done
  if [ $ok = 1 ]; then echo "ok   - $name"; pass=$((pass+1)); else fail=$((fail+1)); fi
done
echo "Spesifikasi: $pass lulus, $fail gagal."
[ $fail = 0 ]
