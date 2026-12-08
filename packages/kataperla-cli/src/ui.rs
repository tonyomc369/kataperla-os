//! Keluaran terminal: warna palet hanya bila stdout terminal, penghitung peringatan/masalah.

use std::io::{IsTerminal, Write};

pub struct Ui {
    pub b: &'static str,
    pub d: &'static str,
    pub r: &'static str,
    pub ok_c: &'static str,
    pub bad_c: &'static str,
    pub warn_c: &'static str,
    pub warns: u32,
    pub fails: u32,
}

impl Ui {
    pub fn new() -> Self {
        if std::io::stdout().is_terminal() {
            Ui {
                b: "\x1b[1m",
                d: "\x1b[2m",
                r: "\x1b[0m",
                ok_c: "\x1b[38;2;143;166;126m",
                bad_c: "\x1b[38;2;201;107;96m",
                warn_c: "\x1b[38;2;181;139;100m",
                warns: 0,
                fails: 0,
            }
        } else {
            Ui {
                b: "",
                d: "",
                r: "",
                ok_c: "",
                bad_c: "",
                warn_c: "",
                warns: 0,
                fails: 0,
            }
        }
    }

    pub fn say(&self, s: &str) {
        let mut o = std::io::stdout().lock();
        let _ = writeln!(o, "{s}");
        let _ = o.flush();
    }

    pub fn head1(&self, s: &str) {
        self.say(&format!("\n{}== {s} =={}", self.b, self.r));
    }

    pub fn ok(&self, s: &str) {
        self.say(&format!("  {}✓{} {s}", self.ok_c, self.r));
    }

    pub fn warn(&mut self, s: &str) {
        self.say(&format!("  {}!{} {s}", self.warn_c, self.r));
        self.warns += 1;
    }

    pub fn bad(&mut self, s: &str) {
        self.say(&format!("  {}✗{} {s}", self.bad_c, self.r));
        self.fails += 1;
    }

    /// Pesan galat ke stderr lalu keluar dengan kode 1.
    pub fn die(&self, s: &str) -> ! {
        let _ = std::io::stdout().flush();
        eprintln!("{}kataperla:{} {s}", self.bad_c, self.r);
        std::process::exit(1)
    }
}
