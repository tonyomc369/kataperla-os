//! kataperla — pintu perintah Kataperla OS. Practice makes pearls.
//!
//! Port Rust dari skrip bash v0.1 (`tests/parity/kataperla.sh`, disimpan sebagai acuan).
//! Perilaku lama dijaga oleh uji paritas `tests/parity.sh`; perintah baru (`ai`, gerbang
//! `update`) diuji dengan kasus spesifikasi di `tests/spec/`.

mod conf;
mod sys;
mod ui;

use std::collections::HashMap;
use std::io::BufRead;
use std::path::Path;

use sys::{have, out, out_ok, read, succeeds, trim_nl};
use ui::Ui;

const VERSION: &str = match option_env!("KATAPERLA_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};
const ETC: &str = "/etc/kataperla";
const STATE: &str = "/var/lib/kataperla";
const STATUS_URL: &str =
    "https://github.com/tonyomc369/kataperla-os/releases/download/repo/status.json";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut ui = Ui::new();
    let rest = a.get(1..).unwrap_or(&[]);
    let code = match a.first().copied() {
        None | Some("-h" | "--help" | "help") => {
            usage(&ui);
            0
        }
        Some("info") => cmd_info(&ui),
        Some("doctor") => cmd_doctor(&mut ui, rest),
        Some("update") => cmd_update(&mut ui, rest),
        Some("snapshot") => cmd_snapshot(&ui, rest),
        Some("rollback") => cmd_rollback(&ui, rest),
        Some("tune") => cmd_tune(&mut ui, rest),
        Some("ai") => cmd_ai(&mut ui, rest),
        Some("theme") => cmd_theme(&ui, rest),
        Some("version" | "-V" | "--version") => {
            ui.say(&format!("kataperla {VERSION}"));
            0
        }
        Some(_) => {
            usage(&ui);
            2
        }
    };
    std::process::exit(code);
}

fn usage(ui: &Ui) {
    let (b, d, r) = (ui.b, ui.d, ui.r);
    ui.say(&format!(
        "{b}Kataperla OS{r} {d}{VERSION} — Practice makes pearls.{r}

  kataperla info                 ringkasan mesin
  kataperla doctor [--ci]        cek kesehatan sistem
  kataperla update [--paksa]     snapshot, lalu perbarui semua (hanya bila Arch terbaru lulus uji)
  kataperla snapshot [catatan]   buat snapshot btrfs sekarang
  kataperla rollback             daftar snapshot + cara kembali
  kataperla rollback restore N   kembalikan berkas sistem ke snapshot N
  kataperla tune                 status profil hardware
  kataperla tune standar|senyap|tempa
  kataperla ai                   mesin AI lokal + alamat API untuk Hermes
  kataperla ai use ollama|strata|basalt
  kataperla theme night|day      tema Onyx Night / Bone Day
  kataperla version"
    ));
}

// ------------------------------------------------------------------ info

fn first_field_after(text: &str, needle: &str) -> Option<String> {
    text.lines()
        .find(|l| l.contains(needle))
        .map(|l| l.split(": ").nth(1).unwrap_or("").to_string())
}

fn os_pretty_name() -> String {
    read("/etc/os-release")
        .and_then(|t| {
            let mut m = HashMap::new();
            conf::parse_into(&t, &mut m);
            m.remove("PRETTY_NAME")
        })
        .unwrap_or_default()
}

fn kernel() -> String {
    out("uname", &["-r"], false).unwrap_or_default()
}

fn mem_gib(meminfo: &str) -> String {
    meminfo
        .lines()
        .find(|l| l.contains("MemTotal"))
        .and_then(|l| l.split_whitespace().nth(1))
        .map(|kb| format!("{:.1} GiB", kb.parse::<f64>().unwrap_or(0.0) / 1_048_576.0))
        .unwrap_or_default()
}

fn gpus(lspci: &str) -> String {
    lspci
        .lines()
        .filter(|l| l.contains("VGA") || l.contains("3D"))
        .map(|l| l.split(": ").nth(1).unwrap_or(""))
        .collect::<Vec<_>>()
        .join(";")
}

fn cmd_info(ui: &Ui) -> i32 {
    let (b, d, r) = (ui.b, ui.d, ui.r);
    let pretty = os_pretty_name();
    let cpu = read("/proc/cpuinfo")
        .and_then(|t| first_field_after(&t, "model name"))
        .unwrap_or_default();
    let gpu = gpus(&out("lspci", &[], true).unwrap_or_default());
    let mem = read("/proc/meminfo")
        .map(|t| mem_gib(&t))
        .unwrap_or_default();
    let name = if pretty.is_empty() {
        "Kataperla OS"
    } else {
        &pretty
    };
    ui.say(&format!("{b}{name}{r}  {d}kataperla {VERSION}{r}"));
    ui.say(&format!("  Kernel   {}", kernel()));
    ui.say(&format!("  CPU      {}", or_q(&cpu)));
    ui.say(&format!("  GPU      {}", or_q(&gpu)));
    ui.say(&format!("  RAM      {mem}"));
    ui.say(&format!("  Profil   {}", tune_current()));
    let root = out("findmnt", &["-no", "SOURCE,FSTYPE", "/"], true).unwrap_or_default();
    ui.say(&format!("  Root     {root}"));
    0
}

fn or_q(s: &str) -> &str {
    if s.is_empty() {
        "?"
    } else {
        s
    }
}

// ------------------------------------------------------------------ doctor

/// Suhu dari baris `Tctl:  +45.5°C` seperti `awk '{gsub(/[+°C]/,"",$2); print int($2)}'`.
fn tctl(sensors: &str) -> Option<i64> {
    let line = sensors.lines().find(|l| l.starts_with("Tctl:"))?;
    let tok: String = line
        .split_whitespace()
        .nth(1)
        .unwrap_or("")
        .chars()
        .filter(|c| !matches!(c, '+' | '°' | 'C'))
        .collect();
    let num: String = tok
        .chars()
        .enumerate()
        .take_while(|(i, c)| c.is_ascii_digit() || *c == '.' || (*i == 0 && *c == '-'))
        .map(|(_, c)| c)
        .collect();
    Some(num.parse::<f64>().map(|f| f.trunc() as i64).unwrap_or(0))
}

fn disk_use_pct(df: &str) -> Option<i64> {
    df.lines()
        .nth(1)?
        .split_whitespace()
        .nth(4)?
        .trim_end_matches('%')
        .parse()
        .ok()
}

fn cmd_doctor(ui: &mut Ui, args: &[&str]) -> i32 {
    let ci = args.first() == Some(&"--ci");
    ui.head1("Sistem");
    ui.ok(&format!("kernel {}", kernel()));
    if Path::new("/sys/firmware/efi").is_dir() {
        ui.ok("boot UEFI");
    } else {
        ui.warn("boot BIOS lama (bukan UEFI)");
    }
    let fstype = out("findmnt", &["-no", "FSTYPE", "/"], true).unwrap_or_default();
    if fstype == "btrfs" {
        ui.ok("root btrfs");
    } else {
        ui.warn(&format!("root {fstype} (snapshot butuh btrfs)"));
    }
    if have("systemctl") && Path::new("/run/systemd/system").is_dir() {
        let failed = out("systemctl", &["--failed", "--no-legend", "--plain"], true)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_whitespace().next())
            .collect::<Vec<_>>()
            .join(" ");
        if failed.is_empty() {
            ui.ok("tidak ada layanan systemd yang gagal");
        } else {
            ui.bad(&format!("layanan gagal: {failed}"));
        }
    } else {
        ui.warn("systemd tidak berjalan (container/chroot?)");
    }
    let used = out("df", &["-P", "/"], false)
        .and_then(|t| disk_use_pct(&t))
        .unwrap_or(0);
    if used < 85 {
        ui.ok(&format!("disk / terpakai {used}%"));
    } else {
        ui.bad(&format!("disk / hampir penuh ({used}%)"));
    }

    ui.head1("Paket");
    if Path::new("/var/lib/pacman/db.lck").exists() {
        ui.bad("pacman terkunci (/var/lib/pacman/db.lck)");
    } else {
        ui.ok("pacman tidak terkunci");
    }
    let pacman_conf = read("/etc/pacman.conf").unwrap_or_default();
    if pacman_conf.lines().any(|l| l.starts_with("[kataperla]")) {
        ui.ok("repo [kataperla] aktif");
    } else {
        ui.warn("repo [kataperla] belum ada di /etc/pacman.conf");
    }
    let mut pacnew = Vec::new();
    sys::find_suffix(Path::new("/etc"), ".pacnew", &mut pacnew);
    if pacnew.is_empty() {
        ui.ok("tidak ada .pacnew");
    } else {
        ui.warn(&format!(
            "{} berkas .pacnew perlu digabung (pacdiff)",
            pacnew.len()
        ));
    }
    if !ci && have("checkupdates") {
        let n = out("checkupdates", &[], true)
            .map(|t| t.lines().count())
            .unwrap_or(0);
        if n == 0 {
            ui.ok("sistem mutakhir");
        } else {
            ui.warn(&format!("{n} pembaruan tersedia (kataperla update)"));
        }
    }

    ui.head1("Snapshot");
    if have("snapper") {
        if snapper_root() {
            let last = out(
                "snapper",
                &["-c", "root", "list", "--columns", "date"],
                true,
            )
            .unwrap_or_default()
            .lines()
            .last()
            .unwrap_or("")
            .trim_start()
            .to_string();
            ui.ok(&format!(
                "snapper root aktif (terakhir: {})",
                if last.is_empty() { "belum ada" } else { &last }
            ));
        } else {
            ui.warn("snapper terpasang tapi konfigurasi root belum dibuat");
        }
    } else {
        ui.warn("snapper tidak terpasang");
    }

    ui.head1("Hardware");
    if read("/proc/cpuinfo").is_some_and(|t| t.contains("AuthenticAMD")) {
        let drv = read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver")
            .map(|s| trim_nl(&s).to_string())
            .unwrap_or_default();
        if drv.starts_with("amd-pstate") {
            ui.ok(&format!("driver CPU {drv}"));
        } else {
            ui.warn(&format!(
                "driver CPU {} (harapan: amd-pstate-epp)",
                or_q(&drv)
            ));
        }
        if Path::new("/sys/kernel/ryzen_smu_drv").is_dir() {
            ui.ok("ryzen_smu dimuat (tuning CPU dari OS bisa)");
        } else {
            ui.warn("ryzen_smu belum dimuat (CO/PBO hanya lewat BIOS)");
        }
    }
    if have("nvidia-smi") {
        if succeeds("nvidia-smi", &["-L"]) {
            let g = out(
                "nvidia-smi",
                &["--query-gpu=name,driver_version", "--format=csv,noheader"],
                false,
            )
            .unwrap_or_default();
            ui.ok(&format!("GPU NVIDIA: {}", g.lines().next().unwrap_or("")));
        } else {
            ui.bad("nvidia-smi ada tapi driver tidak merespons");
        }
    }
    if have("sensors") {
        match out("sensors", &[], true).and_then(|t| tctl(&t)) {
            Some(t) if t < 85 => ui.ok(&format!("suhu CPU {t}°C")),
            Some(t) => ui.bad(&format!("suhu CPU {t}°C (tinggi)")),
            None => ui.warn("sensor Tctl tidak terbaca"),
        }
    } else {
        ui.warn("lm_sensors tidak terpasang");
    }
    ui.ok(&format!("profil tuning: {}", tune_current()));

    ui.say("");
    if ui.fails > 0 {
        ui.say(&format!(
            "{}{} masalah{}, {} peringatan.",
            ui.bad_c, ui.fails, ui.r, ui.warns
        ));
        return 1;
    }
    ui.say(&format!(
        "{}Sehat.{} {} peringatan.",
        ui.ok_c, ui.r, ui.warns
    ));
    0
}

fn snapper_root() -> bool {
    out("snapper", &["list-configs"], true)
        .is_some_and(|t| t.lines().any(|l| l.starts_with("root")))
}

// ------------------------------------------------------------------ update / snapshot / rollback

fn cmd_snapshot(ui: &Ui, args: &[&str]) -> i32 {
    let mut re = vec!["snapshot"];
    re.extend_from_slice(args);
    sys::need_root(&re);
    if !have("snapper") {
        ui.die("snapper tidak terpasang");
    }
    let desc = if args.is_empty() {
        "manual".to_string()
    } else {
        args.join(" ")
    };
    match out_ok(
        "snapper",
        &[
            "-c",
            "root",
            "create",
            "--cleanup-algorithm",
            "number",
            "--print-number",
            "--description",
            &desc,
        ],
    ) {
        Some(n) => ui.say(&format!("Snapshot #{n} dibuat.")),
        None => ui.die("gagal membuat snapshot"),
    }
    0
}

/// Gerbang "update teruji": baca status uji CI Kataperla terhadap Arch terbaru.
fn update_gate(ui: &mut Ui) {
    let mut c = HashMap::new();
    if let Some(t) = read(format!("{ETC}/update.conf")) {
        conf::parse_into(&t, &mut c);
    }
    if c.get("SALURAN").map(String::as_str) == Some("langsung") {
        ui.warn("saluran update: langsung (tanpa gerbang uji)");
        return;
    }
    let url = std::env::var("KP_STATUS_URL")
        .ok()
        .or_else(|| c.get("STATUS_URL").cloned())
        .unwrap_or_else(|| STATUS_URL.to_string());
    match out_ok("curl", &["-fsSL", "--max-time", "15", &url]) {
        Some(j) => {
            let tested = conf::json_field(&j, "tested").unwrap_or_else(|| "?".into());
            if conf::json_field(&j, "ok").as_deref() == Some("true") {
                ui.ok(&format!(
                    "Arch terbaru lulus uji instal + boot Kataperla ({tested})"
                ));
            } else {
                let last = conf::json_field(&j, "last_ok").unwrap_or_else(|| "?".into());
                ui.die(&format!(
                    "update ditahan: uji otomatis terhadap Arch terbaru GAGAL ({tested}; terakhir lulus {last}). \
Tunggu perbaikan, atau paksa: kataperla update --paksa"
                ));
            }
        }
        None => ui.warn("status uji tidak terbaca (offline?); lanjut tanpa gerbang"),
    }
}

fn cmd_update(ui: &mut Ui, args: &[&str]) -> i32 {
    let mut re = vec!["update"];
    re.extend_from_slice(args);
    sys::need_root(&re);
    if !args.contains(&"--paksa") {
        update_gate(ui);
    } else {
        ui.warn("--paksa: gerbang uji dilewati");
    }
    let dry = std::env::var("KP_UPDATE_DRY").as_deref() == Ok("1");
    if have("snapper") && snapper_root() {
        let n = out_ok(
            "snapper",
            &[
                "-c",
                "root",
                "create",
                "--cleanup-algorithm",
                "number",
                "--print-number",
                "--description",
                "sebelum kataperla update",
            ],
        )
        .unwrap_or_default();
        ui.say(&format!(
            "Snapshot #{n} dibuat sebelum update (snap-pac juga membuat pre/post)."
        ));
    } else {
        ui.warn("snapper belum aktif: update tanpa snapshot");
    }
    if dry {
        ui.say("(uji) pacman -Syu");
    } else if sys::run("pacman", &["-Syu"]) != 0 {
        ui.die("pacman gagal; kembali dengan: kataperla rollback");
    }
    if have("flatpak") && !dry && sys::run("flatpak", &["update", "-y", "--noninteractive"]) != 0 {
        ui.warn("flatpak update gagal");
    }
    let mut pacnew = Vec::new();
    sys::find_suffix(Path::new("/etc"), ".pacnew", &mut pacnew);
    if !pacnew.is_empty() {
        ui.say("Berkas .pacnew perlu digabung:");
        for p in &pacnew {
            ui.say(&p.to_string_lossy());
        }
    }
    ui.say("Selesai. Jalankan 'kataperla doctor' untuk cek.");
    0
}

fn cmd_rollback(ui: &Ui, args: &[&str]) -> i32 {
    if !have("snapper") {
        ui.die("snapper tidak terpasang");
    }
    if args.first() == Some(&"restore") {
        let n = args.get(1).copied().unwrap_or("");
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) {
            ui.die("pakai: kataperla rollback restore N");
        }
        sys::need_root(&["rollback", "restore", n]);
        ui.say(&format!(
            "Berkas sistem akan dikembalikan ke keadaan snapshot #{n} (folder /home tidak disentuh)."
        ));
        eprint!("Ketik YA untuk lanjut: ");
        let mut a = String::new();
        let _ = std::io::stdin().lock().read_line(&mut a);
        if trim_nl(&a) != "YA" {
            ui.die("dibatalkan");
        }
        let _ = out(
            "snapper",
            &[
                "-c",
                "root",
                "create",
                "--print-number",
                "--description",
                &format!("sebelum restore ke #{n}"),
            ],
            false,
        );
        let code = sys::run("snapper", &["-c", "root", "undochange", &format!("{n}..0")]);
        if code == 0 {
            ui.say("Selesai. Reboot disarankan.");
        }
        return code;
    }
    sys::run("snapper", &["-c", "root", "list"]);
    ui.say(
        "
Cara kembali:
  1) Sistem tidak bisa boot: di menu GRUB pilih \"Arch Linux snapshots\", boot snapshot yang sehat,
     lalu jalankan: kataperla rollback restore <nomor>
  2) Sistem masih jalan: kataperla rollback restore <nomor>",
    );
    0
}

// ------------------------------------------------------------------ tune

fn tune_current() -> String {
    read(format!("{STATE}/tune-profile"))
        .map(|s| trim_nl(&s).to_string())
        .unwrap_or_else(|| "standar".into())
}

fn tune_choices() -> String {
    sys::conf_names(Path::new(&format!("{ETC}/tune.d"))).join(" ")
}

fn tune_apply(ui: &mut Ui, p: &str) {
    let f = format!("{ETC}/tune.d/{p}.conf");
    let Some(profile) = read(&f) else {
        ui.die(&format!(
            "profil tidak dikenal: {p} (pilihan: {})",
            tune_choices()
        ));
    };
    let mut c: HashMap<String, String> = HashMap::new();
    if let Some(t) = read(format!("{ETC}/tune.conf")) {
        conf::parse_into(&t, &mut c);
    }
    conf::parse_into(&profile, &mut c);
    let g = |k: &str| c.get(k).cloned().unwrap_or_default();
    let (ppd, epp) = (g("PPD"), g("EPP"));
    ui.say(&format!("{}Profil {p}{}", ui.b, ui.r));

    let mut ppd_done = false;
    if !ppd.is_empty() && have("powerprofilesctl") {
        for _ in 0..10 {
            if succeeds("powerprofilesctl", &["set", &ppd]) {
                ui.ok(&format!("power-profiles: {ppd}"));
                ppd_done = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
    if !ppd_done && !epp.is_empty() {
        let epp_files: Vec<_> = std::fs::read_dir("/sys/devices/system/cpu")
            .map(|rd| {
                let mut v: Vec<_> = rd
                    .flatten()
                    .map(|e| e.path().join("cpufreq/energy_performance_preference"))
                    .filter(|p| p.exists())
                    .collect();
                v.sort();
                v
            })
            .unwrap_or_default();
        if !epp_files.is_empty() {
            for e in &epp_files {
                let _ = std::fs::write(e, format!("{epp}\n"));
            }
            ui.ok(&format!("EPP CPU: {epp}"));
        }
    }

    let (ppt, tdc, edc, tctl) = (g("PPT"), g("TDC"), g("EDC"), g("TCTL"));
    let (co_cores, co_all) = (g("CO_CORES"), g("CO_ALL"));
    if g("ZENSMU_ENABLE") == "1"
        && have("zensmu")
        && Path::new("/sys/kernel/ryzen_smu_drv").is_dir()
    {
        let mut a: Vec<String> = Vec::new();
        for (flag, v, unit) in [
            ("--ppt", &ppt, "W"),
            ("--tdc", &tdc, "A"),
            ("--edc", &edc, "A"),
            ("--tctl", &tctl, "C"),
        ] {
            if !v.is_empty() {
                a.push(flag.into());
                a.push(format!("{v}{unit}"));
            }
        }
        if !a.is_empty() {
            let mut full = vec!["pbo", "set"];
            full.extend(a.iter().map(String::as_str));
            if sys::run("zensmu", &full) == 0 {
                ui.ok(&format!("PBO: {}", a.join(" ")));
            } else {
                ui.warn("zensmu pbo gagal");
            }
        }
        if !co_cores.is_empty() {
            if sys::run("zensmu", &["co", "set", "--core", &co_cores]) == 0 {
                ui.ok(&format!("Curve Optimizer per core: {co_cores}"));
            } else {
                ui.warn("zensmu co gagal");
            }
        } else if !co_all.is_empty() {
            if sys::run("zensmu", &["co", "set", "--all", &co_all]) == 0 {
                ui.ok(&format!("Curve Optimizer semua core: {co_all}"));
            } else {
                ui.warn("zensmu co gagal");
            }
        }
    } else if !(ppt.is_empty() && co_cores.is_empty() && co_all.is_empty()) {
        ui.say(&format!(
            "  {}PBO/CO dilewati: aktifkan ZENSMU_ENABLE=1 di {ETC}/tune.conf setelah zensmu + ryzen_smu terpasang.{}",
            ui.d, ui.r
        ));
    }

    let gpu_w = g("GPU_POWER_W");
    if !gpu_w.is_empty() && have("nvidia-smi") && succeeds("nvidia-smi", &["-L"]) {
        if succeeds("nvidia-smi", &["-pl", &gpu_w]) {
            ui.ok(&format!("batas daya GPU: {gpu_w} W"));
        } else {
            ui.warn("nvidia-smi -pl gagal");
        }
    }
}

fn cmd_tune(ui: &mut Ui, args: &[&str]) -> i32 {
    match args.first().copied().unwrap_or("") {
        "status" | "" => {
            ui.say(&format!("Profil aktif: {}{}{}", ui.b, tune_current(), ui.r));
            ui.say(&format!("Pilihan: {}", tune_choices()));
        }
        "apply" => {
            sys::need_root(&["tune", "apply"]);
            tune_apply(ui, &tune_current());
        }
        p => {
            sys::need_root(&["tune", p]);
            tune_apply(ui, p);
            let _ = std::fs::create_dir_all(STATE);
            if let Err(e) = std::fs::write(format!("{STATE}/tune-profile"), format!("{p}\n")) {
                ui.die(&format!("gagal menyimpan profil: {e}"));
            }
            ui.say("Disimpan; diterapkan ulang tiap boot.");
        }
    }
    0
}

// ------------------------------------------------------------------ ai

struct Engine {
    name: &'static str,
    unit: &'static str,
    port: u16,
    role: &'static str,
}

const ENGINES: [Engine; 3] = [
    Engine {
        name: "ollama",
        unit: "ollama.service",
        port: 11434,
        role: "model kecil, embedding, cadangan",
    },
    Engine {
        name: "strata",
        unit: "strata.service",
        port: 8080,
        role: "model MoE besar (expert di RAM)",
    },
    Engine {
        name: "basalt",
        unit: "basalt.service",
        port: 8081,
        role: "tercepat di RTX 50 (Blackwell)",
    },
];

fn unit_installed(unit: &str) -> bool {
    let root = std::env::var("KP_ROOT").unwrap_or_default();
    ["/usr/lib/systemd/system", "/etc/systemd/system"]
        .iter()
        .any(|d| Path::new(&format!("{root}{d}/{unit}")).exists())
}

fn ai_current() -> String {
    read(format!("{STATE}/ai-engine"))
        .map(|s| trim_nl(&s).to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "ollama".into())
}

fn engine_url(e: &Engine) -> String {
    format!("http://127.0.0.1:{}/v1", e.port)
}

fn cmd_ai(ui: &mut Ui, args: &[&str]) -> i32 {
    let names = ENGINES.iter().map(|e| e.name).collect::<Vec<_>>().join(" ");
    match args.first().copied().unwrap_or("status") {
        "status" => {
            let cur = ai_current();
            let e = ENGINES
                .iter()
                .find(|e| e.name == cur)
                .unwrap_or(&ENGINES[0]);
            ui.say(&format!("Mesin AI aktif: {}{}{}", ui.b, e.name, ui.r));
            ui.say(&format!("API untuk Hermes: {}", engine_url(e)));
            ui.say(&format!(
                "Embedding (RAG/memori): Ollama {} (bge-m3)",
                engine_url(&ENGINES[0])
            ));
            ui.say("");
            for e in &ENGINES {
                let st = if unit_installed(e.unit) {
                    "terpasang"
                } else {
                    "belum"
                };
                ui.say(&format!("  {:<8} {:<10} {}", e.name, st, e.role));
            }
            0
        }
        "use" => {
            let want = args.get(1).copied().unwrap_or("");
            let Some(e) = ENGINES.iter().find(|e| e.name == want) else {
                ui.die(&format!("mesin tidak dikenal: {want} (pilihan: {names})"));
            };
            if !unit_installed(e.unit) {
                ui.die(&format!(
                    "{want} belum terpasang (paketnya menyusul di Kataperla v0.4)"
                ));
            }
            sys::need_root(&["ai", "use", want]);
            let systemd = Path::new("/run/systemd/system").is_dir();
            if systemd {
                // Satu mesin besar saja: VRAM 16 GB tidak cukup untuk Strata + Basalt sekaligus.
                for o in ENGINES.iter().skip(1) {
                    if o.name != want && unit_installed(o.unit) {
                        let _ = succeeds("systemctl", &["stop", o.unit]);
                    }
                }
                if sys::run("systemctl", &["enable", "--now", e.unit]) != 0 {
                    ui.die(&format!("gagal menyalakan {}", e.unit));
                }
            } else {
                ui.warn("systemd tidak berjalan: layanan tidak dinyalakan");
            }
            let _ = std::fs::create_dir_all(STATE);
            if std::fs::write(format!("{STATE}/ai-engine"), format!("{want}\n")).is_err()
                || std::fs::write(format!("{STATE}/ai-url"), format!("{}\n", engine_url(e)))
                    .is_err()
            {
                ui.die("gagal menyimpan pilihan mesin AI");
            }
            ui.say(&format!("Mesin AI aktif: {want} — API {}", engine_url(e)));
            0
        }
        other => ui.die(&format!(
            "pakai: kataperla ai [status] | ai use <{names}> ({other}?)"
        )),
    }
}

// ------------------------------------------------------------------ theme

fn cmd_theme(ui: &Ui, args: &[&str]) -> i32 {
    let mode = args.first().copied().unwrap_or("night");
    let shown = std::env::var("WAYLAND_DISPLAY").unwrap_or_default()
        + &std::env::var("DISPLAY").unwrap_or_default();
    if shown.is_empty() {
        ui.die("jalankan dari sesi Plasma");
    }
    let (scheme, wp) = match mode {
        "night" => ("KataperlaOnyxNight", "Kataperla-Onyx-Night"),
        "day" => ("KataperlaBoneDay", "Kataperla-Bone-Day"),
        _ => ui.die("pilihan: night | day"),
    };
    let _ = succeeds("plasma-apply-lookandfeel", &["-a", "org.kataperla.desktop"]);
    sys::run("plasma-apply-colorscheme", &[scheme]);
    sys::run(
        "plasma-apply-wallpaperimage",
        &[&format!(
            "/usr/share/wallpapers/{wp}/contents/images/3840x2160.svg"
        )],
    );
    let home = std::env::var("HOME").unwrap_or_default();
    let dir = format!("{home}/.local/share/konsole");
    let _ = std::fs::create_dir_all(&dir);
    match read("/usr/share/konsole/Kataperla.profile") {
        Some(t) => {
            let body: String = t
                .lines()
                .map(|l| {
                    if l.starts_with("ColorScheme=") {
                        format!("ColorScheme={scheme}\n")
                    } else {
                        format!("{l}\n")
                    }
                })
                .collect();
            let _ = std::fs::write(format!("{dir}/Kataperla.profile"), body);
        }
        None => eprintln!(
            "kataperla: /usr/share/konsole/Kataperla.profile tidak ada (paket kataperla-theme?)"
        ),
    }
    sys::run(
        "kwriteconfig6",
        &[
            "--file",
            "konsolerc",
            "--group",
            "Desktop Entry",
            "--key",
            "DefaultProfile",
            "Kataperla.profile",
        ],
    );
    ui.say(&format!("Tema {scheme} diterapkan."));
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tctl_like_awk() {
        assert_eq!(
            tctl("k10temp-pci-00c3\nTctl:         +45.9°C  \n"),
            Some(45)
        );
        assert_eq!(tctl("Tctl: +85.0°C"), Some(85));
        assert_eq!(tctl("Tccd1: +40.0°C"), None);
        assert_eq!(tctl("Tctl: N/A"), Some(0));
    }

    #[test]
    fn df_percent() {
        let df =
            "Filesystem 1024-blocks Used Available Capacity Mounted on\noverlay 100 42 58 42% /\n";
        assert_eq!(disk_use_pct(df), Some(42));
        assert_eq!(disk_use_pct("kosong"), None);
    }

    #[test]
    fn meminfo_gib() {
        assert_eq!(mem_gib("MemTotal:       32768000 kB\n"), "31.2 GiB");
        assert_eq!(mem_gib(""), "");
    }

    #[test]
    fn gpu_lines_like_awk() {
        let l = "00:02.0 VGA compatible controller: Intel Iris Xe\n01:00.0 3D controller: NVIDIA RTX\n00:1f.3 Audio device: X\n";
        assert_eq!(gpus(l), "Intel Iris Xe;NVIDIA RTX");
        assert_eq!(gpus(""), "");
    }

    #[test]
    fn cpu_first_model_name() {
        let c = "processor\t: 0\nmodel name\t: AMD Ryzen 7 9700X\nmodel name\t: kedua\n";
        assert_eq!(
            first_field_after(c, "model name").as_deref(),
            Some("AMD Ryzen 7 9700X")
        );
    }

    #[test]
    fn engines_have_unique_ports() {
        let mut p: Vec<_> = ENGINES.iter().map(|e| e.port).collect();
        p.sort_unstable();
        p.dedup();
        assert_eq!(p.len(), ENGINES.len());
    }
}
