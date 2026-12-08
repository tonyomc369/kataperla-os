# Peta jalan Kataperla OS

Target: lebih baik daripada distro Arch turunan populer **untuk mesin dan cara kerja kita**,
dengan tetap Arch murni (tanpa repo pihak ketiga yang tidak kita bangun sendiri).

## Fase 1 — fondasi (v0.1)
- [x] Repo pacman `[kataperla]` dibangun CI, diterbitkan di GitHub Releases
- [x] Meta-paket desktop, hardware, AI; CLI `kataperla`; tema palet hidup
- [x] Pemasang `kataperla-install`: btrfs + snapper + grub-btrfs, NVIDIA, zram, ID/EN/JP
- [x] CI: instal sungguhan ke disk virtual + boot QEMU; ISO + boot QEMU

## Fase 2 — keunggulan hardware
- [ ] `linux-kataperla`: kernel dikompilasi `-march=znver5`, scheduler sched_ext/BORE, HZ 1000, NTSYNC
- [ ] Paket `zensmu` + `ryzen_smu-dkms` di repo sendiri → `kataperla tune` menulis PBO/Curve Optimizer dari OS
- [ ] `coolercontrol` + profil kipas per mode; Lian Li (SL-INF, LCD) di host, tanpa container
- [ ] Profil LACT per mode (GPU undervolt/power limit)
- [ ] `kataperla bench`: uji stabil terpandu (linux-corecycler, y-cruncher, stress-ng) + simpan hasil per core

## Fase 3 — keunggulan sistem
- [ ] Repo ditandatangani GPG (SigLevel Required)
- [ ] Bangun ulang paket panas dengan `-march=znver5 -O3` (mesa, ffmpeg, llama.cpp, python, zstd)
- [ ] Limine + boot snapshot terenkripsi (LUKS) sebagai opsi pemasang
- [ ] Paket AI lokal: Strata / Basalt (RTX 50, Blackwell) / Linger
- [ ] DaVinci Resolve Studio terpasang dari pemasang resmi Blackmagic + plugin AAC
- [ ] Pemasang grafis (Calamares atau TUI) + uji multi-skenario di CI
