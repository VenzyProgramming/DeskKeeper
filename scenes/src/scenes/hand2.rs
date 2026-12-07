//! Von Hand geschriebene Teile: Wege der Helfer, Farben der Wolke, Symbole der Bühne.

use super::*;

/// Ein Symbol des Schreibtischs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IconInfo {
    pub id: String,
    pub name: String,
    pub center: P,
}

impl PathHelper {
    /// Ein Wegstück des Symbols.
    pub fn leg(&mut self, id: &str, home: P, from: f64, to: f64, at: Way) {
        self.trips.entry(id.to_string()).or_insert_with(|| (Vec::new(), home)).0.push((from, to, at));
    }
    /// Das letzte Wegstück endet hier.
    pub fn close(&mut self, id: &str, to: f64) {
        if let Some(l) = self.trips.get_mut(id).and_then(|t| t.0.last_mut()) {
            l.1 = to;
        }
    }
}

fn byte(v: f64) -> i32 {
    v as i32 & 255
}
fn with(a: i32, c: Color) -> Color {
    Color { a: a as u8, ..c }
}
impl NukeCloud {
    /// Farbe eines glühenden Körpers (Näherung nach Tanner Helland).
    pub fn blackbody(kelvin: f64) -> Color {
        let t = kelvin / 100.0;
        let r = if t <= 66.0 { 255.0 } else { 329.7 * (t - 60.0).powf(-0.1332) };
        let g = if t <= 66.0 { 99.47 * t.ln() - 161.12 } else { 288.12 * (t - 60.0).powf(-0.0755) };
        let b = if t >= 66.0 {
            255.0
        } else if t <= 19.0 {
            0.0
        } else {
            138.52 * (t - 10.0).ln() - 305.04
        };
        let c = |x: f64| x.clamp(0.0, 255.0) as i32;
        Color::rgb(c(r), c(g), c(b))
    }
    pub fn palette(hot: bool) -> Vec<Brush> {
        (0..24)
            .map(|i| {
                let k = i as f64 / 23.0;
                let (core, rim) = if hot {
                    let c = Self::blackbody(1100.0 + 7900.0 * k);
                    (c, Color::argb(0, byte(c.r as f64 * 0.5), byte(c.g as f64 * 0.35), byte(c.b as f64 * 0.3)))
                } else {
                    let v = byte(48.0 + 110.0 * k);
                    let f = v as f64;
                    (Color::rgb(v, byte(f * 0.93), byte(f * 0.86)), Color::argb(0, byte(f * 0.6), byte(f * 0.55), byte(f * 0.5)))
                };
                Brush::radial_at(
                    m::p(0.38, 0.32),
                    m::p(0.45, 0.42),
                    0.6,
                    0.6,
                    vec![(core, 0.0), (with(150, core), 0.4), (with(60, core), 0.72), (rim, 1.0)],
                )
            })
            .collect()
    }
    pub fn dust_palette() -> Vec<Brush> {
        (0..6)
            .map(|i| {
                let v = 110 + i * 10;
                let c = Color::rgb(v, byte(v as f64 * 0.86), byte(v as f64 * 0.7));
                Brush::radial(vec![(with(170, c), 0.0), (with(0, c), 1.0)])
            })
            .collect()
    }
    pub fn band(edge: Color, inner: Color, start: f64) -> Brush {
        Brush::radial(vec![(with(0, inner), start), (inner, (start + 1.0) / 2.0), (edge, 0.97), (with(0, edge), 1.0)])
    }
}

static LABEL_SHADE: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#C0000000"));
static LABEL_INK: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#FFFFFF"));
impl Scene {
    pub fn stable_hash(text: &str) -> i32 {
        text.encode_utf16().fold(17i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32))
    }
    pub fn solid(c: &str) -> Brush {
        Brush::hex(c)
    }
    pub fn glow(c: &str) -> Brush {
        Art::glow(c)
    }
    pub fn band() -> Brush {
        let c = |a, r, g, b| Color::argb(a, r, g, b);
        Brush::radial(vec![
            (c(0, 255, 240, 220), 0.78),
            (c(70, 210, 190, 170), 0.9),
            (c(150, 255, 246, 232), 0.965),
            (c(0, 255, 246, 232), 1.0),
        ])
    }
    pub fn dust() -> Brush {
        let c = |a| Color::argb(a, 150, 130, 110);
        Brush::radial(vec![(c(0), 0.6), (c(120), 0.9), (c(0), 1.0)])
    }
    /// Beschriftung wie auf dem Schreibtisch: weiß mit Schatten, höchstens zwei Zeilen.
    fn label(&self, icon: &IconInfo, s: f64) -> Text {
        thread_local!(static KNOWN: std::cell::RefCell<HashMap<(String, i64), Text>> = Default::default());
        KNOWN.with(|k| {
            k.borrow_mut()
                .entry((icon.name.clone(), (s * 16.0) as i64))
                .or_insert_with(|| Text::wrap(&icon.name, (s * 0.25).max(9.0), (s * 1.6).max(self.icon_size * 1.5), 2, &["segoeui.ttf"]))
                .clone()
        })
    }
    /// Symbole unterwegs zeichnet die Bühne; das echte wartet außerhalb des Bildschirms.
    pub fn draw_carried(&self, dc: &Dc, t: f64, above: bool) {
        const SETTLE: f64 = 0.8;
        if self.images.is_empty() {
            return;
        }
        let s = if self.carried_size > 0.0 { self.carried_size } else { self.icon_size };
        for icon in &self.icons {
            let Some(c) = self.icon_at(&icon.id, t) else { continue };
            let Some(image) = self.images.get(&icon.id) else { continue };
            let draw =
                !self.resting(&icon.id, c) || self.drawn_only(&icon.id, t) || self.icon_at(&icon.id, t - SETTLE).is_some_and(|b| !self.resting(&icon.id, b) || self.drawn_only(&icon.id, t - SETTLE));
            if !draw {
                continue;
            }
            let start = self.start[icon.id.as_str()];
            let mine = self.bomber.as_ref().filter(|_| !self.robot.as_ref().is_some_and(|r| r.icon_at(&icon.id, t).0));
            if mine.is_some_and(|b| b.above(start, t)) != above {
                continue;
            }
            let (sy, alpha) = mine.map_or((1.0, 1.0), |b| b.look(start, t));
            if alpha <= 0.01 || sy <= 0.01 {
                continue;
            }
            if alpha < 0.99 {
                dc.push_opacity(alpha);
            }
            // platt gedrückt: breiter, nach unten gestaucht
            let sx = 1.0 + (1.0 - sy) * 0.5;
            dc.draw_image(image, m::r(c.x - s * sx / 2.0, c.y + s / 2.0 - s * sy, s * sx, s * sy));
            if sy > 0.6 {
                let l = self.label(icon, s);
                let at = m::p(c.x - l.width / 2.0, c.y + s / 2.0 + s * 0.06);
                dc.draw_text(&l, &LABEL_SHADE, at + m::v(1.0, 1.0));
                dc.draw_text(&l, &LABEL_INK, at);
            }
            if alpha < 0.99 {
                dc.pop();
            }
        }
    }
}
