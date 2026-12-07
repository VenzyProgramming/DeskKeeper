//! Von Hand geschriebene Teile der Szenen: Pinsel, Bilder, Formen.

use super::*;

/// Ein Angriff: Einschläge, Ende, Zeichnung.
pub trait Attack {
    fn blasts(&self) -> Vec<(P, f64)>;
    fn last_impact(&self) -> f64;
    fn end(&self) -> f64;
    /// Sonst kein Feuer, keine Asche.
    fn explodes(&self) -> bool;
    /// Bis wohin ein Einschlag Symbole in Brand setzt; unendlich: Druckwelle.
    fn reach(&self) -> f64 {
        f64::INFINITY
    }
    /// Größe je Einschlag.
    fn blast_sizes(&self) -> Option<Vec<f64>> {
        None
    }
    /// Eigene Bewegung eines Symbols vor dem Verschwinden.
    fn move_(&self, _start: P, _t: f64) -> Option<P> {
        None
    }
    /// Die Bühne zeichnet alle Symbole selbst, die echten warten außerhalb.
    fn draws_moved_icons(&self) -> bool {
        false
    }
    fn draw(&self, dc: &Dc, t: f64);
    /// Über den gezeichneten Symbolen.
    fn draw_above(&self, _dc: &Dc, _t: f64) {}
    /// Stauchung und Deckkraft eines bewegten Symbols.
    fn look(&self, _start: P, _t: f64) -> (f64, f64) {
        (1.0, 1.0)
    }
    /// Das Symbol liegt über dem Angreifer.
    fn above(&self, _start: P, _t: f64) -> bool {
        false
    }
}
/// Wer die Symbole zurückbringt.
pub trait Helper {
    fn end(&self) -> f64;
    fn carried(&self) -> i32;
    /// Ob er sich um das Symbol kümmert und wo es gerade ist.
    fn icon_at(&self, id: &str, t: f64) -> (bool, Option<P>);
    fn draw(&self, dc: &Dc, t: f64);
}

type Stops<'a> = &'a [(&'a str, f64)];
fn stops(s: Stops) -> Vec<(Color, f64)> {
    s.iter().map(|(c, at)| (Color::hex(c), *at)).collect()
}
fn clear(c: Color) -> Color {
    Color { a: 0, ..c }
}

impl Fly {
    pub fn g(svg: &str) -> Geometry {
        Geometry::parse(svg)
    }
    pub fn both(half: &str) -> Geometry {
        Geometry::both(half)
    }
    pub fn b(hex: &str) -> Brush {
        Brush::hex(hex)
    }
    pub fn p(hex: &str, w: f64) -> Pen {
        Pen::new(&Brush::hex(hex), w, true, true)
    }
    /// Lage, Blickrichtung und Größe eines Flugzeugs.
    pub fn frame(at: P, heading: f64, u: f64) -> Mat {
        let (s, c) = heading.sin_cos();
        Mat::new(c * u, s * u, -s * u, c * u, at.x, at.y)
    }
}

pub static PLANES_FELON_SKIN: LazyLock<Geometry> = LazyLock::new(|| Geometry::joined(&[&PLANES_FELON_BODY, &PLANES_FELON_WING, &PLANES_FELON_TAIL]));
static CAMO: LazyLock<Image> = LazyLock::new(|| Image::png(include_bytes!("../../assets/s70-tarnung.png")));
impl Planes {
    /// Beide Außenflügel bei dieser Pfeilung.
    pub fn tu22_outer(sweep: f64) -> Geometry {
        let k = (m::clamp(sweep, 20.0, 65.0).round_ties_even() - 20.0) / 45.0;
        let g = Geometry::open_new();
        for side in [1.0, -1.0] {
            for (n, (a, b)) in PLANES_TU22_WING20.iter().zip(PLANES_TU22_WING65.iter()).enumerate() {
                let q = Planes::tu22_blend(*a, *b, k, side);
                if n == 0 { g.begin_figure(q, true, true) } else { g.line_to(q, true, true) }
            }
        }
        g
    }
    /// Rund schattierter Körper von oben.
    pub fn round(edge: &str, light: &str, mid: &str, r: f64) -> Brush {
        Brush::linear_fixed(m::p(0.0, -r), m::p(0.0, r), stops(&[(edge, 0.0), (light, 0.3), (mid, 0.62), (edge, 1.0)]))
    }
    pub fn solid(g: &Geometry) -> Geometry {
        g.united()
    }
    pub fn dome(dark: &str, light: &str) -> Brush {
        Brush::radial_at(m::p(0.62, 0.3), m::p(0.55, 0.42), 0.6, 0.6, stops(&[(light, 0.0), (dark, 1.0)]))
    }
    pub fn hunter_camo() -> Option<Image> {
        Some(CAMO.clone())
    }
}

static EXPLOSION: LazyLock<Vec<Image>> = LazyLock::new(|| {
    macro_rules! all { ($($n:literal)*) => { vec![$(&include_bytes!(concat!("../../assets/explosion-", $n, ".png"))[..]),*] } }
    let l = all!("00" "01" "02" "03" "04" "05" "06" "07" "08" "09" "10" "11" "12" "13" "14" "15" "16" "17" "18" "19" "20" "21" "22" "23" "24" "25" "26" "27");
    l.into_iter().map(Image::png).collect()
});
impl Art {
    pub fn s(hex: &str) -> Brush {
        Brush::hex(hex)
    }
    pub fn p(hex: &str, w: f64) -> Pen {
        Fly::p(hex, w)
    }
    pub fn g(path: &str) -> Geometry {
        Geometry::parse(path)
    }
    pub fn gi(path: &str) -> Geometry {
        Geometry::parse(path)
    }
    pub fn v(s: Stops) -> Brush {
        Brush::linear(m::p(0.0, 0.0), m::p(0.0, 1.0), stops(s))
    }
    pub fn h(s: Stops) -> Brush {
        Brush::linear(m::p(0.0, 0.0), m::p(1.0, 0.0), stops(s))
    }
    pub fn r(s: Stops) -> Brush {
        Brush::radial_at(m::p(0.35, 0.3), m::p(0.42, 0.38), 0.62, 0.62, stops(s))
    }
    pub fn glow(center: &str) -> Brush {
        let c = Color::hex(center);
        Brush::radial(vec![(c, 0.0), (clear(c), 1.0)])
    }
    pub fn glow2(center: &str, middle: &str) -> Brush {
        let c = Color::hex(middle);
        Brush::radial(vec![(Color::hex(center), 0.0), (c, 0.5), (clear(c), 1.0)])
    }
    /// Schwarz-gelbe Warnstreifen.
    pub fn stripes() -> Brush {
        let (y, k) = (Color::hex("#F2C21B"), Color::hex("#141414"));
        Brush::stripes(m::p(0.0, 0.0), m::p(1.1, 1.1), vec![(k, 0.0), (k, 0.49), (y, 0.51), (y, 1.0)])
    }
    pub fn explosion() -> Vec<Image> {
        EXPLOSION.clone()
    }
    /// Schriftzug, mittig.
    pub fn label_at(dc: &Dc, text: &str, size: f64, ink: &Brush, center: P) {
        let t = Text::line(text, size, &["ariblk.ttf", "segoeuib.ttf", "arialbd.ttf"]);
        dc.draw_text(&t, ink, center - m::v(t.width, t.height) / 2.0);
    }
}
