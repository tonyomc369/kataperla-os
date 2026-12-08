# Peta jalan Kataperla OS

Target: lebih baik daripada distro Arch turunan populer **untuk mesin dan cara kerja kita**,
dengan tetap Arch murni (tanpa repo pihak ketiga yang tidak kita bangun sendiri).
Prinsip: **Rust dominan** — semua kode milik Kataperla ditulis dalam Rust; aplikasi pihak ketiga
memakai versi Rust bila sudah matang, versi resmi bila belum (OBS, KDE, LibreOffice tetap C/C++).

## Fase 1 — fondasi (v0.1, 8 Des 2026) ✅
- [x] Repo pacman `[kataperla]` dibangun CI, diterbitkan di GitHub Releases
- [x] Meta-paket desktop, hardware, AI; CLI `kataperla`; tema palet hidup
- [x] Pemasang `kataperla-install`: btrfs + snapper + grub-btrfs, NVIDIA, zram, ID/EN/JP
- [x] CI: instal sungguhan ke disk virtual + boot QEMU; ISO + boot QEMU

## Fase 1.5 — v0.2 (Des 2026)
- [x] CLI `kataperla` ditulis ulang dalam **Rust** (tanpa crate), dijaga uji paritas terhadap skrip bash v0.1
- [x] `kataperla ai [use ollama|strata|basalt]` — satu mesin besar aktif, alamat API tetap untuk Hermes
- [x] **Update teruji**: CI harian menguji Arch terbaru → `status.json`; `kataperla update` menahan update bila gagal
- [x] `kataperla-rust`: ripgrep, fd, bat, eza, zoxide, starship, fish, nushell, helix, zellij, alacritty, yazi,
      gitui, atuin, uutils-coreutils, sudo-rs, scx-scheds (sched_ext), rustup, ruff, typst
- [x] Kantor/kuliah (LibreOffice, cetak, pindai), konten (OBS, kamera virtual, GIMP, Krita),
      dev (podman, distrobox, docker, node, gh, tmux), jarak jauh (openssh, KRdp, LocalSend), firewalld
- [x] Opsional: `kataperla-game` (Steam/Proton), `kataperla-hyprland` (sesi gaya Omarchy)
- [ ] Hermes Agent native + sinkron Google Drive (rclone) — `kataperla hermes`, `kataperla drive`
- [ ] Menu agen gaya Omarchy + tema menyeluruh (SDDM, GRUB, Firefox, Kate)
- [ ] Pemasang ditulis ulang dalam Rust (`kataperla-install`), dijaga uji instal CI yang sama

## Fase 2 — keunggulan hardware (v0.3, 25 Jan 2027)
- [ ] `linux-kataperla`: kernel dikompilasi `-march=znver5`, scheduler sched_ext/BORE, HZ 1000, NTSYNC
- [ ] Paket `zensmu` + `ryzen_smu-dkms` di repo sendiri → `kataperla tune` menulis PBO/Curve Optimizer dari OS
- [ ] `coolercontrol` + profil kipas per mode; Lian Li (SL-INF, LCD) di host, tanpa container
- [ ] Paket `kataperla-lcd`: layar kipas **Lian Li SL-INF LCD FLEX** (basis [sgtaziz/lian-li-linux](https://github.com/sgtaziz/lian-li-linux), Rust, MIT; "SL Infinity Flex LCD" belum teruji upstream) + layar ganda **TRYX STAGE 360** (basis [DXVSI/Tryx-Linux-GUI](https://github.com/DXVSI/Tryx-Linux-GUI), GPL-3.0, `391a:1041` sebagian teruji). Tampilan: logo/palet Kataperla, suhu CPU/GPU, status agen. Fitur yang kurang: tangkap protokol USB di Windows (USBPcap + Wireshark, L-Connect 3 / KANALI) saat part datang (Des) → driver Rust → kirim balik ke upstream.
- [ ] Profil LACT per mode (GPU undervolt/power limit)
- [ ] `kataperla bench`: uji stabil terpandu (linux-corecycler, y-cruncher, stress-ng) + simpan hasil per core

## Fase 3 — keunggulan sistem
- [ ] Repo ditandatangani GPG (SigLevel Required)
- [ ] Bangun ulang paket panas dengan `-march=znver5 -O3` (mesa, ffmpeg, llama.cpp, python, zstd)
- [ ] Limine + boot snapshot terenkripsi (LUKS) sebagai opsi pemasang
- [ ] Paket AI lokal: Strata / Basalt (RTX 50, Blackwell) / Linger
- [ ] DaVinci Resolve Studio terpasang dari pemasang resmi Blackmagic + plugin AAC
- [ ] Pemasang grafis (Calamares atau TUI) + uji multi-skenario di CI
