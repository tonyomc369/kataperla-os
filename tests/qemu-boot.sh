#!/usr/bin/env bash
# Boot disk/ISO di QEMU (UEFI, KVM bila ada) dan tunggu teks penanda di konsol serial.
# Pakai: qemu-boot.sh disk|iso FILE "TEKS PENANDA" [batas detik]
set -euo pipefail
kind="$1"; file="$2"; want="$3"; limit="${4:-600}"
code=/usr/share/OVMF/OVMF_CODE_4M.fd; vars_src=/usr/share/OVMF/OVMF_VARS_4M.fd
vars=$(mktemp); cp "$vars_src" "$vars"
accel=(-accel tcg); [ -w /dev/kvm ] && accel=(-enable-kvm -cpu host)
media=(-drive "file=$file,format=raw,if=virtio")
[ "$kind" = iso ] && media=(-cdrom "$file" -boot d)
log=$(mktemp)
timeout "$limit" qemu-system-x86_64 "${accel[@]}" -m 4096 -smp 4 -machine q35 \
  -drive if=pflash,format=raw,readonly=on,file="$code" -drive if=pflash,format=raw,file="$vars" \
  "${media[@]}" -nic user,model=virtio-net-pci -display none -serial file:"$log" -no-reboot &
pid=$!
for _ in $(seq "$limit"); do
  if grep -qa "$want" "$log"; then echo "LULUS: '$want' terlihat"; kill "$pid" 2>/dev/null || true; tail -n 40 "$log"; exit 0; fi
  kill -0 "$pid" 2>/dev/null || break
  sleep 1
done
echo "GAGAL: '$want' tidak muncul dalam $limit detik"; tail -n 200 "$log"; kill "$pid" 2>/dev/null || true; exit 1
