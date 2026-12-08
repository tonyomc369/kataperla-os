//! Pembaca berkas konfigurasi gaya shell (`KUNCI=nilai`, komentar `#`, kutip tunggal/ganda).
//! Hanya penugasan sederhana; baris lain diabaikan (berkas ini tidak pernah dieksekusi).

use std::collections::HashMap;

pub fn parse_into(text: &str, map: &mut HashMap<String, String>) {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        if k.is_empty() || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        map.insert(k.to_string(), unquote(v.trim()));
    }
}

fn unquote(v: &str) -> String {
    for q in ['"', '\''] {
        if let Some(inner) = v.strip_prefix(q).and_then(|s| s.strip_suffix(q)) {
            return inner.to_string();
        }
    }
    // Tanpa kutip: komentar di akhir baris (` # ...`) dibuang seperti shell.
    match v.find(" #") {
        Some(i) => v[..i].trim_end().to_string(),
        None => v.to_string(),
    }
}

/// Ambil nilai string sederhana dari JSON datar: `"kunci": "nilai"` atau `"kunci": true`.
pub fn json_field(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = json.find(&pat)? + pat.len();
    let rest = json[i..].trim_start().strip_prefix(':')?.trim_start();
    if let Some(s) = rest.strip_prefix('"') {
        return s.find('"').map(|j| s[..j].to_string());
    }
    let end = rest
        .find(|c: char| c == ',' || c == '}' || c.is_whitespace())
        .unwrap_or(rest.len());
    Some(rest[..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_profile() {
        let mut m = HashMap::new();
        parse_into(
            "# komentar\nPPD=balanced\nCO_CORES=\"0=-15,1=-15\"\nCO_ALL=\"\"\nX='a b'\nbukan baris\nT=85 # suhu\n",
            &mut m,
        );
        assert_eq!(m["PPD"], "balanced");
        assert_eq!(m["CO_CORES"], "0=-15,1=-15");
        assert_eq!(m["CO_ALL"], "");
        assert_eq!(m["X"], "a b");
        assert_eq!(m["T"], "85");
        assert!(!m.contains_key("bukan baris"));
    }

    #[test]
    fn later_file_overrides() {
        let mut m = HashMap::new();
        parse_into("ZENSMU_ENABLE=0\n", &mut m);
        parse_into("ZENSMU_ENABLE=1\n", &mut m);
        assert_eq!(m["ZENSMU_ENABLE"], "1");
    }

    #[test]
    fn json_fields() {
        let j = r#"{ "ok": false, "tested": "2026-12-08", "last_ok": "2026-12-07" }"#;
        assert_eq!(json_field(j, "ok").as_deref(), Some("false"));
        assert_eq!(json_field(j, "tested").as_deref(), Some("2026-12-08"));
        assert_eq!(json_field(j, "last_ok").as_deref(), Some("2026-12-07"));
        assert_eq!(json_field(j, "tidak"), None);
        assert_eq!(json_field(r#"{"ok":true}"#, "ok").as_deref(), Some("true"));
    }
}
