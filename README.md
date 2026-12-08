# Kataperla OS

**Practice makes pearls.**

Distro berbasis **Arch Linux murni** untuk workstation kreatif + AI lokal + gaming,
dirancang untuk Ryzen 9000 (Zen 5) dan GPU NVIDIA RTX 50.

| | |
|---|---|
| Basis | Arch Linux (core/extra/multilib) + repo sendiri `[kataperla]` |
| Desktop | KDE Plasma (Wayland), tema palet hidup 18 warna: Onyx Night / Bone Day |
| Disk | btrfs: `@ @home @snapshots @var_log @var_cache_pacman`, zstd |
| Pemulihan | snapper + snap-pac (snapshot tiap update) + grub-btrfs (boot ke snapshot) |
| Hardware | amd-pstate-epp, NVIDIA open, LACT, OpenRGB, lm_sensors, `kataperla tune` |
| Bahasa | Indonesia / English / 日本語 (fcitx5-mozc) |

## Pasang
1. Unduh ISO dari rilis [`iso-latest`](../../releases/tag/iso-latest), tulis ke USB (`dd`, Ventoy, atau Rufus mode DD).
2. Boot USB (UEFI), sambungkan internet (`iwctl` untuk Wi-Fi), lalu jalankan:
   ```
   kataperla-install
   ```
3. Reboot, masuk, lalu `kataperla doctor`.

Sudah punya Arch? Tambahkan repo lalu pasang meta-paket:
```
[kataperla]
SigLevel = Optional TrustAll
Server = https://github.com/tonyomc369/kataperla-os/releases/download/repo
```
```
sudo pacman -Syu kataperla-desktop kataperla-hardware
```

## Perintah `kataperla`
```
kataperla info | doctor | update | snapshot | rollback [restore N]
kataperla tune [standar|senyap|tempa]      # profil daya CPU/GPU, PBO/CO via zensmu (opsional)
kataperla theme [night|day]
```

## Paket
| Paket | Isi |
|---|---|
| `kataperla-cli` | perintah `kataperla`, profil tuning, layanan `kataperla-tune` |
| `kataperla-theme` | skema warna Plasma & Konsole, wallpaper, look-and-feel, logo |
| `kataperla-desktop` | Plasma + aplikasi inti + audio + jaringan + input Jepang + snapshot |
| `kataperla-hardware` | microcode AMD, NVIDIA open, LACT, OpenRGB, sensor, stress-ng |
| `kataperla-ai` | Ollama (CUDA), Python, uv |

## Jaminan mutu (CI)
Setiap perubahan: shellcheck + uji tema → semua dependensi dicek ada di repo resmi Arch →
paket dibangun → **pemasang asli dijalankan ke disk virtual** → **sistem hasil instal di-boot di QEMU sampai layar login** →
ISO dibangun dan **di-boot di QEMU** → baru diterbitkan.

Peta jalan: [docs/PETA-JALAN.md](docs/PETA-JALAN.md).
