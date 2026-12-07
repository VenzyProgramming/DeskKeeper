//! Sprache: Deutsch, Englisch oder Russisch, nach Einstellung oder Windows.

use crate::texts::TEXTS;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime, TzSpecificLocalTimeToSystemTime};

static LANG: AtomicUsize = AtomicUsize::new(1);
/// 0 Deutsch, 1 Englisch, 2 Russisch.
pub fn lang() -> usize {
    LANG.load(Relaxed)
}
pub fn choose(setting: &str) {
    let n = match setting {
        "de" => 0,
        "en" => 1,
        "ru" => 2,
        _ => match unsafe { GetUserDefaultUILanguage() } & 0x3FF {
            0x07 => 0,
            0x19 => 2,
            _ => 1,
        },
    };
    LANG.store(n, Relaxed);
    deskkeeper_scenes::LANGUAGE.store(n, Relaxed);
}

pub fn t(key: &str) -> &'static str {
    TEXTS.binary_search_by(|e| e.0.cmp(key)).map_or("?", |i| TEXTS[i].1[lang()])
}
/// Text mit einer Lücke `{0}`.
pub fn fill(key: &str, what: impl std::fmt::Display) -> String {
    t(key).replace("{0}", &what.to_string())
}

/// Anzahl mit Wort; Russisch hat drei Formen.
pub fn count(n: usize, what: &str) -> String {
    let forms: [&str; 7] = match what {
        "icons" => ["Symbol", "Symbole", "icon", "icons", "значок", "значка", "значков"],
        _ => ["Bildschirm", "Bildschirme", "display", "displays", "экран", "экрана", "экранов"],
    };
    let one = (n != 1) as usize;
    let word = match lang() {
        0 => forms[one],
        1 => forms[2 + one],
        _ => match (n % 100, n % 10) {
            (11..=14, _) => forms[6],
            (_, 1) => forms[4],
            (_, 2..=4) => forms[5],
            _ => forms[6],
        },
    };
    format!("{n} {word}")
}

// ------------------------------------------------------------------ Zeit

/// Sekunden von 1601 bis 1970.
const EPOCH: f64 = 11_644_473_600.0;
pub fn now() -> f64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0.0, |d| d.as_secs_f64())
}
fn local(unix: f64) -> SYSTEMTIME {
    let n = ((unix + EPOCH) * 1e7) as u64;
    let f = FILETIME { dwLowDateTime: n as u32, dwHighDateTime: (n >> 32) as u32 };
    let (mut utc, mut here) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        let _ = FileTimeToSystemTime(&f, &mut utc);
        let _ = SystemTimeToTzSpecificLocalTime(None, &utc, &mut here);
    }
    here
}
pub fn date(unix: f64) -> String {
    let s = local(unix);
    if lang() == 1 {
        let (h, half) = ((s.wHour + 11) % 12 + 1, if s.wHour < 12 { "AM" } else { "PM" });
        format!("{:02}/{:02}/{} {h}:{:02} {half}", s.wMonth, s.wDay, s.wYear, s.wMinute)
    } else {
        format!("{:02}.{:02}.{} {:02}:{:02}", s.wDay, s.wMonth, s.wYear, s.wHour, s.wMinute)
    }
}
pub fn ago(unix: f64) -> String {
    match now() - unix {
        g if g < 60.0 => t("justNow").into(),
        g if g < 3600.0 => fill("minAgo", (g / 60.0) as u32),
        g if g < 86400.0 => fill("hAgo", (g / 3600.0) as u32),
        _ => date(unix),
    }
}
/// Ortszeit als JJJJMMTT-hhmmss.
pub fn stamp(unix: f64) -> String {
    let s = local(unix);
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", s.wYear, s.wMonth, s.wDay, s.wHour, s.wMinute, s.wSecond)
}
pub fn of_stamp(text: &str) -> f64 {
    let n = |a: usize, b: usize| text.get(a..b).and_then(|t| t.parse().ok()).unwrap_or(0u16);
    let here = SYSTEMTIME { wYear: n(0, 4), wMonth: n(4, 6), wDay: n(6, 8), wHour: n(9, 11), wMinute: n(11, 13), wSecond: n(13, 15), ..Default::default() };
    let (mut utc, mut f) = (SYSTEMTIME::default(), FILETIME::default());
    unsafe {
        if TzSpecificLocalTimeToSystemTime(None, &here, &mut utc).is_err() || SystemTimeToFileTime(&utc, &mut f).is_err() {
            return 0.0;
        }
    }
    ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e7 - EPOCH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texte_sortiert() {
        assert!(TEXTS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(TEXTS.iter().all(|e| e.1.iter().all(|s| !s.is_empty())));
        for id in crate::stage::WEAPONS {
            assert_ne!(t(&format!("w.{id}")), "?", "{id}");
        }
        for id in crate::stage::HELPERS {
            assert_ne!(t(&format!("h.{id}")), "?", "{id}");
        }
    }

    /// Jeder Text, den das Programm nachschlägt, ist da.
    #[test]
    fn kein_text_fehlt() {
        let all = [include_str!("ui.rs"), include_str!("stage.rs"), include_str!("sort.rs"), include_str!("tray.rs"), include_str!("screens.rs"), include_str!("shell.rs"), include_str!("store.rs"), include_str!("main.rs"), include_str!("loc.rs")];
        for text in all {
            for head in ["t(\"", "fill(\""] {
                for part in text.split(head).skip(1) {
                    let key = part.split('"').next().unwrap();
                    if key.starts_with(|c: char| c.is_ascii_lowercase()) && !key.contains(['{', ' ', '\\', '-']) {
                        assert_ne!(t(key), "?", "{key}");
                    }
                }
            }
        }
    }

    #[test]
    fn zeit_hin_und_zurueck() {
        for unix in [1_763_000_000.0, 1_796_000_000.0] {
            assert_eq!(of_stamp(&stamp(unix)), unix);
        }
    }
}
