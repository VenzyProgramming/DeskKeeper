//! Vorführung mit erfundenen Geräten und Symbolen (DESKKEEPER_DEMO=1 oder --pictures). Vom echten Desktop erscheint nichts.

use crate::geo::{p, r};
use crate::loc;
use crate::look::{glass, hex, symbol};
use crate::screens::{Kind, Screen};
use crate::store::{self, Snap};
use crate::ui::{Data, Flags, Item};
use eframe::egui::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(false);
pub fn turn_on() {
    ON.store(true, Relaxed);
}
pub fn on() -> bool {
    ON.load(Relaxed) || std::env::var("DESKKEEPER_DEMO").is_ok_and(|v| v == "1")
}
/// Sprache der Vorführung aus DESKKEEPER_LANG.
pub fn language() -> Option<String> {
    on().then(|| std::env::var("DESKKEEPER_LANG").unwrap_or_else(|_| "en".into()))
}

const ICONS: [(&str, char, u32); 18] = [
    ("Projects", '\u{E8B7}', 0xE8A33D),
    ("Documents", '\u{E8A5}', 0x3B82F6),
    ("Pictures", '\u{EB9F}', 0x22A06B),
    ("Music", '\u{E8D6}', 0xE5487D),
    ("Videos", '\u{E714}', 0xE5534B),
    ("Games", '\u{E7FC}', 0x8B5CF6),
    ("Downloads", '\u{E896}', 0x14B8A6),
    ("Notes", '\u{E70B}', 0xEAB308),
    ("Browser", '\u{E774}', 0x2563EB),
    ("Mail", '\u{E715}', 0x0EA5E9),
    ("Code", '\u{E943}', 0x6366F1),
    ("Calculator", '\u{E8EF}', 0x64748B),
    ("Photos", '\u{E722}', 0xF97316),
    ("Chat", '\u{E8BD}', 0x10B981),
    ("Terminal", '\u{E756}', 0x334155),
    ("Recycle Bin", '\u{E74D}', 0x94A3B8),
    ("Design", '\u{E790}', 0xDB2777),
    ("Backup", '\u{E8F7}', 0x0891B2),
];

/// Zeichnet ein erfundenes Symbol; falsch: kein solches.
pub fn icon(p: &Painter, b: Rect, id: &str) -> bool {
    let Some(i) = id.strip_prefix("demo:").and_then(|n| n.parse::<usize>().ok()) else { return false };
    let (_, glyph, color) = ICONS[i % ICONS.len()];
    let round = b.width() * 0.22;
    p.rect_filled(b, round, hex(color));
    p.rect_filled(b.with_max_y(b.center().y), Rounding { nw: round, ne: round, sw: 0.0, se: 0.0 }, glass(Color32::WHITE, 0x24));
    p.text(b.center(), Align2::CENTER_CENTER, glyph, symbol(b.width() * 0.5), Color32::WHITE);
    true
}

fn screen(id: &str, at: [f64; 4], primary: bool, number: i64, kind: Kind, model: &str, diagonal: f64) -> Screen {
    Screen { id: id.into(), bounds: r(at[0], at[1], at[2], at[3]), primary, number, kind, model: model.into(), diagonal, dpi: 96, ..Default::default() }
}
fn items(spot: impl Fn(usize) -> (f64, f64)) -> Vec<Item> {
    let one = |i: usize| {
        let (x, y) = spot(i);
        Item { id: format!("demo:{i}"), name: ICONS[i].0.into(), at: p(x, y) }
    };
    (0..ICONS.len()).map(one).collect()
}

/// Breitbild mit einem Notebook darunter; dazu dasselbe Notebook allein.
pub fn data() -> Data {
    let screens = vec![screen("wide", [0.0, 0.0, 3440.0, 1440.0], true, 1, Kind::Monitor, "UltraWide 34", 34.0), screen("laptop", [760.0, 1440.0, 1920.0, 1200.0], false, 2, Kind::Laptop, "", 14.0)];
    let key = "0,0,3440,1440,1,96;760,1440,1920,1200,0,96".to_string();
    let now = loc::now();
    let snap = |minutes: f64, auto| Snap { file: format!("demo-{minutes}").into(), stamp: loc::stamp(now - minutes * 60.0), count: ICONS.len(), auto };
    Data {
        picked: key.clone(),
        screens,
        items: items(|i| match i {
            0..=9 => (70.0 + (i / 5) as f64 * 118.0, 80.0 + (i % 5) as f64 * 132.0),
            10..=13 => (3370.0 - ((i - 10) / 2) as f64 * 118.0, 80.0 + ((i - 10) % 2) as f64 * 132.0),
            _ => (830.0 + (i - 14) as f64 * 118.0, 1520.0),
        }),
        px: 68.0,
        known: vec![(key.clone(), ICONS.len(), now - 20.0), ("0,0,1920,1200,1,96".into(), ICONS.len(), now - 3.0 * 3600.0)],
        snaps: vec![snap(12.0, false), snap(95.0, true), snap(26.0 * 60.0, false)],
        icons: ICONS.len(),
        saved: true,
        flags: Flags { shown: true, grid: true, arrange: false, size: 48 },
        autostart: true,
        options: store::Options::default(),
        key,
    }
}
/// Viele verschiedene Geräte.
pub fn many() -> (Vec<Screen>, Vec<Item>) {
    let all = vec![
        screen("wide", [0.0, 0.0, 3440.0, 1440.0], true, 1, Kind::Monitor, "UltraWide 34", 34.0),
        screen("left", [-2560.0, 0.0, 2560.0, 1440.0], false, 2, Kind::Monitor, "QHD 27", 27.0),
        screen("laptop", [760.0, 1440.0, 1920.0, 1200.0], false, 3, Kind::Laptop, "", 14.0),
        screen("tablet", [3440.0, 130.0, 1640.0, 1180.0], false, 4, Kind::Tablet, "", 11.0),
    ];
    let spots = items(|i| match i {
        0..=7 => (90.0 + (i / 4) as f64 * 150.0, 90.0 + (i % 4) as f64 * 160.0),
        8..=11 => (-2470.0 + ((i - 8) / 2) as f64 * 150.0, 90.0 + ((i - 8) % 2) as f64 * 160.0),
        12..=14 => (850.0 + (i - 12) as f64 * 150.0, 1540.0),
        _ => (3540.0 + (i - 15) as f64 * 150.0, 260.0),
    });
    (all, spots)
}
