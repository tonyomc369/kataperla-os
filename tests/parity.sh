#!/usr/bin/env bash
# Uji paritas: CLI Rust (/usr/bin/kataperla) harus berperilaku SAMA dengan skrip bash v0.1
# (tests/parity/kataperla.sh) untuk setiap kasus di tests/parity/cases.txt:
# stdout, stderr, kode keluar, dan berkas status. Metode rust-anything: rekam yang asli, bandingkan port.
# Kasus yang sengaja berubah dicatat di tests/parity/known-diffs.txt (dengan alasan) dan diuji oleh tests/spec.sh.
# Dijalankan sebagai root di container Arch setelah paket kataperla-cli dipasang.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
NEW=/usr/bin/kataperla
[ -x "$NEW" ] || { echo "kataperla belum terpasang"; exit 1; }
ver=$("$NEW" version | awk '{print $2}')
odir=$(mktemp -d); ndir=$(mktemp -d)
sed "s/@VERSION@/$ver/" tests/parity/kataperla.sh > "$odir/kataperla"; chmod +x "$odir/kataperla"
ln -s "$NEW" "$ndir/kataperla"
STATE=/var/lib/kataperla

known() { grep -qxF -- "$1" <(grep -v '^#' tests/parity/known-diffs.txt | cut -f1); }

run_case() { # run_case <bindir> <baris kasus> <prefix keluaran>
  local bin=$1 line=$2 o=$3 mode=plain cmd=$2
  rm -f "$STATE/tune-profile" "$STATE/ai-engine" "$STATE/ai-url"
  if [[ "$line" == pty:* ]]; then mode=pty; cmd=${line#pty:}; fi
  if [ $mode = pty ]; then
    env -u DISPLAY -u WAYLAND_DISPLAY PATH="$bin:$PATH" script -qec "$cmd" /dev/null </dev/null >"$o.out" 2>"$o.err"
  else
    env -u DISPLAY -u WAYLAND_DISPLAY PATH="$bin:$PATH" bash -c "$cmd" </dev/null >"$o.out" 2>"$o.err"
  fi
  echo $? > "$o.code"
  cat "$STATE/tune-profile" 2>/dev/null > "$o.state" || true
}

pass=0; fail=0; skip=0; work=$(mktemp -d)
while IFS= read -r line; do
  [[ -z "$line" || "$line" == \#* ]] && continue
  if known "$line"; then echo "skip (beda disengaja) - $line"; skip=$((skip+1)); continue; fi
  run_case "$odir" "$line" "$work/o"
  run_case "$ndir" "$line" "$work/n"
  same=1
  for k in out err code state; do
    if ! cmp -s "$work/o.$k" "$work/n.$k"; then
      same=0; echo "GAGAL [$k] - $line"; diff -u "$work/o.$k" "$work/n.$k" | head -20 | sed 's/\x1b/<ESC>/g'
    fi
  done
  if [ $same = 1 ]; then echo "ok   - $line"; pass=$((pass+1)); else fail=$((fail+1)); fi
done < tests/parity/cases.txt
echo "Paritas: $pass sama, $fail beda, $skip beda disengaja."
[ $fail = 0 ]
