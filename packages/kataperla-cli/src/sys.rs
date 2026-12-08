//! Akses sistem: menjalankan program, membaca berkas, PATH, hak root.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Seperti `command -v`: true bila program ada di PATH dan dapat dieksekusi.
pub fn have(prog: &str) -> bool {
    which(prog).is_some()
}

pub fn which(prog: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(prog))
        .find(|p| is_executable(p))
}

#[cfg(unix)]
fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    p.metadata()
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(p: &Path) -> bool {
    p.is_file()
}

/// Seperti `$(prog args)`: stdout dengan baris baru di akhir dibuang.
/// `quiet` = stderr dibuang (`2>/dev/null`); selain itu diteruskan ke terminal.
/// `None` bila program tidak bisa dijalankan.
pub fn out(prog: &str, args: &[&str], quiet: bool) -> Option<String> {
    let o = Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stderr(if quiet {
            Stdio::null()
        } else {
            Stdio::inherit()
        })
        .output()
        .ok()?;
    Some(trim_nl(&String::from_utf8_lossy(&o.stdout)).to_string())
}

/// Seperti `out`, tetapi `None` juga bila program keluar dengan status gagal.
pub fn out_ok(prog: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    o.status
        .success()
        .then(|| trim_nl(&String::from_utf8_lossy(&o.stdout)).to_string())
}

/// Status keluar program (stdout/stderr dibuang). Gagal dijalankan = false.
pub fn succeeds(prog: &str, args: &[&str]) -> bool {
    Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Jalankan program dengan stdin/stdout/stderr terminal; kembalikan kode keluar (127 bila tidak ada).
pub fn run(prog: &str, args: &[&str]) -> i32 {
    match Command::new(prog).args(args).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(_) => 127,
    }
}

pub fn trim_nl(s: &str) -> &str {
    s.trim_end_matches('\n')
}

pub fn read(p: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(p).ok()
}

/// UID efektif dari /proc/self/status (setara `id -u`).
pub fn euid() -> Option<u32> {
    let s = read("/proc/self/status")?;
    let line = s.lines().find(|l| l.starts_with("Uid:"))?;
    line.split_whitespace().nth(2)?.parse().ok()
}

/// Jalankan ulang perintah ini lewat sudo bila belum root (setara `exec sudo -- "$0" args`).
pub fn need_root(args: &[&str]) {
    if euid() == Some(0) {
        return;
    }
    let exe = std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "kataperla".into());
    let mut cmd = Command::new("sudo");
    cmd.arg("--").arg(&exe).args(args);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let e = cmd.exec();
        eprintln!("kataperla: sudo gagal: {e}");
        std::process::exit(1);
    }
    #[cfg(not(unix))]
    {
        std::process::exit(cmd.status().ok().and_then(|s| s.code()).unwrap_or(1));
    }
}

/// Hitung berkas yang namanya berakhiran `suffix` di bawah `dir` (setara `find dir -name '*suffix'`).
/// Symlink tidak diikuti; folder yang tidak bisa dibaca dilewati.
pub fn find_suffix(dir: &Path, suffix: &str, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        if e.file_name().to_string_lossy().ends_with(suffix) {
            out.push(p.clone());
        }
        if let Ok(m) = std::fs::symlink_metadata(&p) {
            if m.is_dir() {
                find_suffix(&p, suffix, out);
            }
        }
    }
}

/// Nama profil di folder (berkas `*.conf`, diurutkan, tanpa akhiran) — setara `ls | sed 's/\.conf$//'`.
pub fn conf_names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| !n.starts_with('.'))
                .map(|n| n.strip_suffix(".conf").map(str::to_string).unwrap_or(n))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}
