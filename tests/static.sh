#!/usr/bin/env bash
# Tes statis Kataperla OS (CI dan mesin Linux mana pun).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
fail=0; err() { echo "GAGAL: $*"; fail=1; }
command -v shellcheck >/dev/null || { echo "butuh shellcheck"; exit 1; }
shellcheck -S warning tests/parity/kataperla.sh iso/airootfs/usr/local/bin/kataperla-install scripts/*.sh tests/*.sh \
  packages/kataperla-cli/kataperla.bash-completion packages/kataperla-rust/bashrc || err shellcheck
# Rust: format, clippy tanpa peringatan, uji unit, tanpa unsafe (gerbang gaya rust-anything)
if command -v cargo >/dev/null; then
  (cd packages/kataperla-cli/crate && cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked) || err "rust (fmt/clippy/test)"
  if grep -rn 'unsafe' packages/kataperla-cli/crate/src | grep -v 'forbid' ; then err "ada unsafe di CLI Rust"; fi
else err "butuh cargo"; fi
for f in packages/*/PKGBUILD; do bash -n "$f" || err "sintaks $f"; done
python3 packages/kataperla-theme/gen_theme.py --out "$(mktemp -d)" || err "tema/kontras"
python3 - <<'EOF' || err "palet bukan 18 warna"
import json; d=json.load(open("packages/kataperla-theme/palette.json")); n=sum(len(v) for v in d["palet"].values()); assert n==18, n
EOF
if grep -rIn 'OMC\b\|omc-' --exclude-dir=.git --exclude=static.sh . ; then err "sisa nama lama OMC"; fi
if grep -rInE '(api[_-]?key|token|password)\s*=\s*["'"'"']?[A-Za-z0-9]{12,}' --exclude-dir=.git . ; then err "kemungkinan rahasia"; fi
[ "$fail" = 0 ] && echo "Tes statis lulus." || exit 1
