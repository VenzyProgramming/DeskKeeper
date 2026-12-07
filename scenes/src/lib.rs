pub mod dc;
pub mod geo;
pub mod preview;
pub mod rt;
pub mod scenes;

/// Sprache der Ausrufe: 0 Deutsch, 1 Englisch, 2 Russisch.
pub static LANGUAGE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub(crate) fn word(key: &str) -> &'static str {
    let all = match key {
        "woof" => ["WUFF!", "WOOF!", "ГАВ!"],
        _ => ["HATSCHI!", "ACHOO!", "АПЧХИ!"],
    };
    all[LANGUAGE.load(std::sync::atomic::Ordering::Relaxed).min(2)]
}
