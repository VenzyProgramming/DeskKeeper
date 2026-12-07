//! Zeichenfläche: nimmt Formen auf und rechnet sie danach in Streifen auf mehreren Kernen aus.

use crate::geo::{P, R, V, p, r};
use rayon::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use tiny_skia as sk;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Color {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
impl Color {
    pub const WHITE: Color = Color::argb(255, 255, 255, 255);
    pub const fn argb(a: i32, r: i32, g: i32, b: i32) -> Self {
        Color { a: a as u8, r: r as u8, g: g as u8, b: b as u8 }
    }
    pub const fn rgb(r: i32, g: i32, b: i32) -> Self {
        Color::argb(255, r, g, b)
    }
    /// „#RRGGBB“ oder „#AARRGGBB“.
    pub fn hex(s: &str) -> Self {
        let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
        let a = if s.len() > 7 { n >> 24 } else { 255 };
        Color { a: a as u8, r: (n >> 16) as u8, g: (n >> 8) as u8, b: n as u8 }
    }
    fn sk(self) -> sk::Color {
        sk::Color::from_rgba8(self.r, self.g, self.b, self.a)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mat {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}
impl Default for Mat {
    fn default() -> Self {
        Mat::ONE
    }
}
impl Mat {
    pub const ONE: Mat = Mat { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };
    pub fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Self {
        Mat { a, b, c, d, e, f }
    }
    pub fn shift(x: f64, y: f64) -> Self {
        Mat::new(1.0, 0.0, 0.0, 1.0, x, y)
    }
    pub fn scale(x: f64, y: f64) -> Self {
        Mat::new(x, 0.0, 0.0, y, 0.0, 0.0)
    }
    pub fn scale_at(x: f64, y: f64, cx: f64, cy: f64) -> Self {
        Mat::new(x, 0.0, 0.0, y, cx - x * cx, cy - y * cy)
    }
    /// In Grad.
    pub fn turn(deg: f64) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        Mat::new(c, s, -s, c, 0.0, 0.0)
    }
    pub fn turn_at(deg: f64, x: f64, y: f64) -> Self {
        Mat::shift(-x, -y).then(Mat::turn(deg)).then(Mat::shift(x, y))
    }
    /// Erst dies, dann `o`.
    pub fn then(self, o: Mat) -> Mat {
        Mat {
            a: self.a * o.a + self.b * o.c,
            b: self.a * o.b + self.b * o.d,
            c: self.c * o.a + self.d * o.c,
            d: self.c * o.b + self.d * o.d,
            e: self.e * o.a + self.f * o.c + o.e,
            f: self.e * o.b + self.f * o.d + o.f,
        }
    }
    pub fn at(self, q: P) -> P {
        p(q.x * self.a + q.y * self.c + self.e, q.x * self.b + q.y * self.d + self.f)
    }
    fn inverse(self) -> Option<Mat> {
        let det = self.a * self.d - self.b * self.c;
        if det.abs() < 1e-12 {
            return None;
        }
        let (a, b, c, d) = (self.d / det, -self.b / det, -self.c / det, self.a / det);
        Some(Mat { a, b, c, d, e: -(self.e * a + self.f * c), f: -(self.e * b + self.f * d) })
    }
    fn sk(self) -> sk::Transform {
        sk::Transform::from_row(self.a as f32, self.b as f32, self.c as f32, self.d as f32, self.e as f32, self.f as f32)
    }
    /// Umriss eines Rechtecks nach der Abbildung.
    fn bounds(self, b: R) -> R {
        let q = [self.at(b.corner()), self.at(p(b.right(), b.y)), self.at(p(b.x, b.bottom())), self.at(p(b.right(), b.bottom()))];
        let lo = q.iter().fold(p(f64::MAX, f64::MAX), |m, c| p(m.x.min(c.x), m.y.min(c.y)));
        let hi = q.iter().fold(p(f64::MIN, f64::MIN), |m, c| p(m.x.max(c.x), m.y.max(c.y)));
        r(lo.x, lo.y, hi.x - lo.x, hi.y - lo.y)
    }
    fn size(self) -> f64 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }
}

// ------------------------------------------------------------ Pinsel

#[derive(Debug)]
enum Fill {
    Solid(Color),
    /// Anfang, Ende, Farben; in Anteilen der Form oder in ihren Einheiten.
    Linear(P, P, Vec<(Color, f64)>, bool),
    /// Streifen, die sich wiederholen.
    Stripes(P, P, Vec<(Color, f64)>),
    /// Lichtpunkt, Mitte, Halbmesser, Farben.
    Radial(P, P, f64, f64, Vec<(Color, f64)>),
}
#[derive(Debug)]
pub struct Paint {
    fill: Fill,
    ramp: OnceLock<Vec<[u8; 4]>>,
    sprite: OnceLock<Image>,
}
#[derive(Clone, Debug)]
pub struct Brush(Arc<Paint>);
impl Default for Brush {
    fn default() -> Self {
        Brush::solid(Color::default())
    }
}
fn premul(c: [f64; 4]) -> [u8; 4] {
    let a = c[3].clamp(0.0, 255.0);
    let q = |x: f64| (x.clamp(0.0, 255.0) * a / 255.0).round() as u8;
    [q(c[0]), q(c[1]), q(c[2]), a.round() as u8]
}
impl Brush {
    fn of(fill: Fill) -> Self {
        Brush(Arc::new(Paint { fill, ramp: OnceLock::new(), sprite: OnceLock::new() }))
    }
    pub fn solid(c: Color) -> Self {
        Brush::of(Fill::Solid(c))
    }
    pub fn hex(s: &str) -> Self {
        Brush::solid(Color::hex(s))
    }
    pub fn linear(a: P, b: P, stops: Vec<(Color, f64)>) -> Self {
        Brush::of(Fill::Linear(a, b, stops, false))
    }
    pub fn linear_fixed(a: P, b: P, stops: Vec<(Color, f64)>) -> Self {
        Brush::of(Fill::Linear(a, b, stops, true))
    }
    pub fn stripes(a: P, b: P, stops: Vec<(Color, f64)>) -> Self {
        Brush::of(Fill::Stripes(a, b, stops))
    }
    /// Von der Mitte zum Rand.
    pub fn radial(stops: Vec<(Color, f64)>) -> Self {
        Brush::of(Fill::Radial(p(0.5, 0.5), p(0.5, 0.5), 0.5, 0.5, stops))
    }
    pub fn radial_at(origin: P, center: P, rx: f64, ry: f64, stops: Vec<(Color, f64)>) -> Self {
        Brush::of(Fill::Radial(origin, center, rx, ry, stops))
    }
    pub fn color(&self) -> Color {
        match &self.0.fill {
            Fill::Solid(c) => *c,
            _ => Color::rgb(128, 128, 128),
        }
    }
    fn id(&self) -> usize {
        Arc::as_ptr(&self.0) as usize
    }
    /// Schlichter Verlauf von der Mitte zum Rand.
    fn plain(&self) -> bool {
        matches!(&self.0.fill, Fill::Radial(o, c, rx, ry, _) if *o == p(0.5, 0.5) && *c == *o && *rx == 0.5 && *ry == 0.5)
    }
    fn ramp(&self) -> &[[u8; 4]] {
        self.0.ramp.get_or_init(|| {
            let Fill::Radial(.., stops) = &self.0.fill else { return vec![[0; 4]; 257] };
            (0..257).map(|i| premul(mix(stops, i as f64 / 256.0))).collect()
        })
    }
    fn sprite(&self) -> &Image {
        self.0.sprite.get_or_init(|| {
            let dc = Dc::new();
            dc.draw_ellipse(Some(self), None, p(32.0, 32.0), 32.0, 32.0);
            dc.image(64, 64)
        })
    }
    fn shader(&self, box_: R) -> Option<sk::Shader<'static>> {
        let stops = |s: &[(Color, f64)]| -> Vec<sk::GradientStop> { s.iter().map(|(c, at)| sk::GradientStop::new(*at as f32, c.sk())).collect() };
        let unit = sk::Transform::from_row(box_.w.max(1e-6) as f32, 0.0, 0.0, box_.h.max(1e-6) as f32, box_.x as f32, box_.y as f32);
        let pt = |q: P| sk::Point::from_xy(q.x as f32, q.y as f32);
        match &self.0.fill {
            Fill::Solid(c) => Some(sk::Shader::SolidColor(c.sk())),
            Fill::Linear(a, b, s, fixed) => sk::LinearGradient::new(pt(*a), pt(*b), stops(s), sk::SpreadMode::Pad, if *fixed { sk::Transform::identity() } else { unit }),
            Fill::Stripes(a, b, s) => sk::LinearGradient::new(pt(*a), pt(*b), stops(s), sk::SpreadMode::Repeat, sk::Transform::identity()),
            Fill::Radial(o, c, rx, ry, s) => {
                let t = unit.pre_concat(sk::Transform::from_row(1.0, 0.0, 0.0, (*ry / *rx) as f32, 0.0, (c.y * (1.0 - ry / rx)) as f32));
                let o = p(o.x, c.y + (o.y - c.y) * rx / ry);
                sk::RadialGradient::new(pt(o), pt(*c), *rx as f32, stops(s), sk::SpreadMode::Pad, t)
            }
        }
    }
}
/// Farbe an einer Stelle des Verlaufs, noch ohne Deckkraft verrechnet.
fn mix(stops: &[(Color, f64)], t: f64) -> [f64; 4] {
    let c = |c: &Color| [c.r as f64, c.g as f64, c.b as f64, c.a as f64];
    let Some(first) = stops.first() else { return [0.0; 4] };
    if t <= first.1 {
        return c(&first.0);
    }
    for w in stops.windows(2) {
        if t <= w[1].1 {
            let k = (t - w[0].1) / (w[1].1 - w[0].1).max(1e-9);
            let (a, b) = (c(&w[0].0), c(&w[1].0));
            return std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k);
        }
    }
    c(&stops[stops.len() - 1].0)
}

#[derive(Clone, Debug, Default)]
pub struct Pen {
    pub brush: Brush,
    pub thickness: f64,
    round: bool,
    join: bool,
}
impl Pen {
    pub fn new(b: &Brush, w: f64, round: bool, join: bool) -> Self {
        Pen { brush: b.clone(), thickness: w, round, join }
    }
    pub fn brush(&self) -> Brush {
        self.brush.clone()
    }
    pub fn thickness(&self) -> f64 {
        self.thickness
    }
    fn stroke(&self) -> sk::Stroke {
        sk::Stroke {
            width: self.thickness as f32,
            miter_limit: 10.0,
            line_cap: if self.round { sk::LineCap::Round } else { sk::LineCap::Butt },
            line_join: if self.join { sk::LineJoin::Round } else { sk::LineJoin::Miter },
            dash: None,
        }
    }
}

// ------------------------------------------------------------ Formen

#[derive(Clone, Copy, Debug)]
enum Seg {
    Move(P),
    Line(P),
    Cubic(P, P, P),
    Close,
}
#[derive(Debug, Default)]
struct Shape {
    segs: Mutex<(Vec<Seg>, bool)>,
    /// Überlappungen füllen.
    nonzero: bool,
    /// Beide Hälften gelten als eine Fläche: keine Naht in der Mitte.
    united: bool,
    built: OnceLock<Option<Arc<sk::Path>>>,
}
#[derive(Clone, Debug, Default)]
pub struct Geometry(Arc<Shape>);
impl Geometry {
    fn of(segs: Vec<Seg>, nonzero: bool) -> Self {
        Geometry(Arc::new(Shape { segs: Mutex::new((segs, false)), nonzero, ..Default::default() }))
    }
    pub fn open_new() -> Self {
        Geometry::default()
    }
    /// Zum Zeichnen von Figuren öffnen.
    pub fn open(&self) -> Geometry {
        self.clone()
    }
    pub fn begin_figure(&self, at: P, _filled: bool, closed: bool) {
        let mut s = self.0.segs.lock().unwrap();
        if s.1 {
            s.0.push(Seg::Close);
        }
        s.0.push(Seg::Move(at));
        s.1 = closed;
    }
    pub fn line_to(&self, at: P, _stroked: bool, _smooth: bool) {
        self.0.segs.lock().unwrap().0.push(Seg::Line(at));
    }
    fn last(&self) -> P {
        match self.0.segs.lock().unwrap().0.last() {
            Some(Seg::Move(q) | Seg::Line(q) | Seg::Cubic(_, _, q)) => *q,
            _ => P::default(),
        }
    }
    pub fn bezier_to(&self, a: P, b: P, c: P, _stroked: bool, _smooth: bool) {
        self.0.segs.lock().unwrap().0.push(Seg::Cubic(a, b, c));
    }
    pub fn quadratic_bezier_to(&self, q: P, to: P, _stroked: bool, _smooth: bool) {
        let from = self.last();
        self.bezier_to(from + (q - from) * (2.0 / 3.0), to + (q - to) * (2.0 / 3.0), to, true, false);
    }
    pub fn arc_to(&self, to: P, size: V, turn: f64, large: bool, sweep: bool, _stroked: bool, _smooth: bool) {
        let from = self.last();
        let mut s = self.0.segs.lock().unwrap();
        arc(&mut s.0, from, to, size.x, size.y, turn, large, sweep);
    }
    pub fn rect(b: R) -> Self {
        Geometry::of(vec![Seg::Move(b.corner()), Seg::Line(p(b.right(), b.y)), Seg::Line(p(b.right(), b.bottom())), Seg::Line(p(b.x, b.bottom())), Seg::Close], true)
    }
    pub fn round_rect(b: R, rx: f64, ry: f64) -> Self {
        let (rx, ry) = (rx.min(b.w / 2.0), ry.min(b.h / 2.0));
        if rx <= 0.0 || ry <= 0.0 {
            return Geometry::rect(b);
        }
        let (kx, ky) = (rx * 0.447715, ry * 0.447715);
        let (x0, y0, x1, y1) = (b.x, b.y, b.right(), b.bottom());
        Geometry::of(
            vec![
                Seg::Move(p(x0 + rx, y0)),
                Seg::Line(p(x1 - rx, y0)),
                Seg::Cubic(p(x1 - kx, y0), p(x1, y0 + ky), p(x1, y0 + ry)),
                Seg::Line(p(x1, y1 - ry)),
                Seg::Cubic(p(x1, y1 - ky), p(x1 - kx, y1), p(x1 - rx, y1)),
                Seg::Line(p(x0 + rx, y1)),
                Seg::Cubic(p(x0 + kx, y1), p(x0, y1 - ky), p(x0, y1 - ry)),
                Seg::Line(p(x0, y0 + ry)),
                Seg::Cubic(p(x0, y0 + ky), p(x0 + kx, y0), p(x0 + rx, y0)),
                Seg::Close,
            ],
            true,
        )
    }
    pub fn ellipse(c: P, rx: f64, ry: f64) -> Self {
        Geometry::round_rect(r(c.x - rx, c.y - ry, rx * 2.0, ry * 2.0), rx, ry)
    }
    pub fn line(a: P, b: P) -> Self {
        Geometry::of(vec![Seg::Move(a), Seg::Line(b)], true)
    }
    /// Pfad in Kurzschrift (M, L, H, V, C, Q, A, Z; kleine Buchstaben: vom letzten Punkt aus).
    pub fn parse(text: &str) -> Self {
        let (segs, nonzero) = parse(text);
        Geometry::of(segs, nonzero)
    }
    /// Mit der an der Längsachse gespiegelten Hälfte.
    pub fn both(half: &str) -> Self {
        let (mut segs, _) = parse(half);
        let f = |q: P| p(q.x, -q.y);
        let other: Vec<Seg> = segs
            .iter()
            .map(|s| match *s {
                Seg::Move(a) => Seg::Move(f(a)),
                Seg::Line(a) => Seg::Line(f(a)),
                Seg::Cubic(a, b, c) => Seg::Cubic(f(a), f(b), f(c)),
                Seg::Close => Seg::Close,
            })
            .collect();
        segs.extend(other);
        Geometry::of(segs, true)
    }
    pub fn united(&self) -> Self {
        Geometry(Arc::new(Shape { segs: Mutex::new(self.0.segs.lock().unwrap().clone()), nonzero: true, united: true, ..Default::default() }))
    }
    /// Alles zusammen; Überlappungen bleiben gefüllt, wenn die Umrisse gleich herum laufen.
    pub fn joined(parts: &[&Geometry]) -> Self {
        let segs = parts.iter().flat_map(|g| g.0.segs.lock().unwrap().0.clone()).collect();
        Geometry::of(segs, true)
    }
    pub fn freeze(&self) {}
    fn path(&self) -> Option<Arc<sk::Path>> {
        self.0
            .built
            .get_or_init(|| {
                let s = self.0.segs.lock().unwrap();
                let mut b = sk::PathBuilder::new();
                for g in &s.0 {
                    match *g {
                        Seg::Move(a) => b.move_to(a.x as f32, a.y as f32),
                        Seg::Line(a) => b.line_to(a.x as f32, a.y as f32),
                        Seg::Cubic(a, c, d) => b.cubic_to(a.x as f32, a.y as f32, c.x as f32, c.y as f32, d.x as f32, d.y as f32),
                        Seg::Close => b.close(),
                    }
                }
                if s.1 {
                    b.close();
                }
                b.finish().map(Arc::new)
            })
            .clone()
    }
    fn rule(&self) -> sk::FillRule {
        if self.0.nonzero { sk::FillRule::Winding } else { sk::FillRule::EvenOdd }
    }
}

fn parse(text: &str) -> (Vec<Seg>, bool) {
    let b = text.as_bytes();
    let (mut i, mut segs, mut nonzero) = (0, Vec::new(), false);
    let (mut at, mut start, mut cmd) = (P::default(), P::default(), b'M');
    let skip = |i: &mut usize| {
        while *i < b.len() && (b[*i] == b' ' || b[*i] == b',' || b[*i] == b'\n' || b[*i] == b'\r' || b[*i] == b'\t') {
            *i += 1;
        }
    };
    let num = |i: &mut usize| -> Option<f64> {
        skip(i);
        let s = *i;
        if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') {
            *i += 1;
        }
        let mut dot = false;
        while *i < b.len() {
            match b[*i] {
                b'0'..=b'9' => *i += 1,
                b'.' if !dot => {
                    dot = true;
                    *i += 1;
                }
                b'e' | b'E' if *i > s && *i + 1 < b.len() && (b[*i + 1].is_ascii_digit() || b[*i + 1] == b'-') => *i += 2,
                _ => break,
            }
        }
        text[s..*i].parse().ok()
    };
    loop {
        skip(&mut i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
            if cmd == b'F' {
                nonzero = num(&mut i) == Some(1.0);
                continue;
            }
            if cmd == b'Z' || cmd == b'z' {
                segs.push(Seg::Close);
                at = start;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { at.v() } else { V::default() };
        let pt = |i: &mut usize| -> Option<P> { Some(p(num(i)?, num(i)?) + base) };
        let before = i;
        match cmd.to_ascii_uppercase() {
            b'M' => {
                let Some(q) = pt(&mut i) else { break };
                segs.push(Seg::Move(q));
                (at, start) = (q, q);
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                let Some(q) = pt(&mut i) else { break };
                segs.push(Seg::Line(q));
                at = q;
            }
            b'H' => {
                let Some(x) = num(&mut i) else { break };
                at = p(x + base.x, at.y);
                segs.push(Seg::Line(at));
            }
            b'V' => {
                let Some(y) = num(&mut i) else { break };
                at = p(at.x, y + base.y);
                segs.push(Seg::Line(at));
            }
            b'C' => {
                let (Some(a), Some(c), Some(d)) = (pt(&mut i), pt(&mut i), pt(&mut i)) else { break };
                segs.push(Seg::Cubic(a, c, d));
                at = d;
            }
            b'Q' => {
                let (Some(q), Some(d)) = (pt(&mut i), pt(&mut i)) else { break };
                segs.push(Seg::Cubic(at + (q - at) * (2.0 / 3.0), d + (q - d) * (2.0 / 3.0), d));
                at = d;
            }
            b'A' => {
                let (Some(rx), Some(ry), Some(t), Some(l), Some(s), Some(d)) = (num(&mut i), num(&mut i), num(&mut i), num(&mut i), num(&mut i), pt(&mut i)) else { break };
                arc(&mut segs, at, d, rx, ry, t, l != 0.0, s != 0.0);
                at = d;
            }
            _ => break,
        }
        if i == before {
            break;
        }
    }
    (segs, nonzero)
}
fn arc(segs: &mut Vec<Seg>, from: P, to: P, rx: f64, ry: f64, turn: f64, large: bool, sweep: bool) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx < 1e-9 || ry < 1e-9 || from == to {
        segs.push(Seg::Line(to));
        return;
    }
    let (s, c) = turn.to_radians().sin_cos();
    let d = (from - to) / 2.0;
    let q = p(c * d.x + s * d.y, -s * d.x + c * d.y);
    let l = q.x * q.x / (rx * rx) + q.y * q.y / (ry * ry);
    if l > 1.0 {
        rx *= l.sqrt();
        ry *= l.sqrt();
    }
    let n = rx * rx * ry * ry - rx * rx * q.y * q.y - ry * ry * q.x * q.x;
    let k = (n.max(0.0) / (rx * rx * q.y * q.y + ry * ry * q.x * q.x)).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let o = p(k * rx * q.y / ry, -k * ry * q.x / rx);
    let mid = from + (to - from) / 2.0;
    let center = p(c * o.x - s * o.y + mid.x, s * o.x + c * o.y + mid.y);
    let a0 = ((q.y - o.y) / ry).atan2((q.x - o.x) / rx);
    let mut sweep_by = ((-q.y - o.y) / ry).atan2((-q.x - o.x) / rx) - a0;
    if sweep && sweep_by < 0.0 {
        sweep_by += std::f64::consts::TAU;
    }
    if !sweep && sweep_by > 0.0 {
        sweep_by -= std::f64::consts::TAU;
    }
    let steps = (sweep_by.abs() / (std::f64::consts::FRAC_PI_2 * 0.999)).ceil().max(1.0) as usize;
    let step = sweep_by / steps as f64;
    let h = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |x: f64, y: f64| p(center.x + c * rx * x - s * ry * y, center.y + s * rx * x + c * ry * y);
    for i in 0..steps {
        let (a, b) = (a0 + step * i as f64, a0 + step * (i + 1) as f64);
        segs.push(Seg::Cubic(at(a.cos() - h * a.sin(), a.sin() + h * a.cos()), at(b.cos() + h * b.sin(), b.sin() - h * b.cos()), if i + 1 == steps { to } else { at(b.cos(), b.sin()) }));
    }
}

// ------------------------------------------------------------ Bilder

#[derive(Debug, Default)]
struct Pixels {
    w: i32,
    h: i32,
    /// Vorverrechnet: Rot, Grün, Blau, Deckkraft.
    data: Vec<u8>,
    nearest: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Image(Arc<Pixels>);
impl Image {
    pub fn premultiplied(w: i32, h: i32, data: Vec<u8>) -> Self {
        Image(Arc::new(Pixels { w, h, data, nearest: false }))
    }
    pub fn rgba(w: i32, h: i32, mut data: Vec<u8>) -> Self {
        for c in data.chunks_exact_mut(4) {
            let a = c[3] as u32;
            (0..3).for_each(|i| c[i] = ((c[i] as u32 * a + 127) / 255) as u8);
        }
        Image::premultiplied(w, h, data)
    }
    pub fn png(bytes: &[u8]) -> Self {
        let mut d = png::Decoder::new(bytes);
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
        let Ok(mut rd) = d.read_info() else { return Image::default() };
        let mut b = vec![0; rd.output_buffer_size()];
        let Ok(i) = rd.next_frame(&mut b) else { return Image::default() };
        let n = (i.width * i.height) as usize;
        let data = if i.color_type == png::ColorType::GrayscaleAlpha { (0..n).flat_map(|k| [b[k * 2], b[k * 2], b[k * 2], b[k * 2 + 1]]).collect() } else { b[..n * 4].to_vec() };
        Image::rgba(i.width as i32, i.height as i32, data)
    }
    pub fn size(&self) -> (i32, i32) {
        (self.0.w, self.0.h)
    }
    pub fn data(&self) -> &[u8] {
        &self.0.data
    }
    /// Ausschnitt mit harten Bildpunkten.
    pub fn pixels(&self, x: i32, y: i32, w: i32, h: i32) -> Image {
        let mut data = Vec::with_capacity((w * h * 4) as usize);
        for j in y..y + h {
            let s = ((j * self.0.w + x) * 4) as usize;
            data.extend_from_slice(&self.0.data[s..s + (w * 4) as usize]);
        }
        Image(Arc::new(Pixels { w, h, data, nearest: true }))
    }
    /// Verkleinert, jeder Punkt als Mittel seiner Fläche.
    pub fn shrunk(&self, w: i32, h: i32) -> Image {
        let s = &self.0;
        if w >= s.w && h >= s.h || w < 1 || h < 1 {
            return self.clone();
        }
        let mut data = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            let (y0, y1) = (y * s.h / h, ((y + 1) * s.h / h).max(y * s.h / h + 1));
            for x in 0..w {
                let (x0, x1) = (x * s.w / w, ((x + 1) * s.w / w).max(x * s.w / w + 1));
                let mut sum = [0u32; 4];
                for j in y0..y1 {
                    for i in x0..x1 {
                        let o = ((j * s.w + i) * 4) as usize;
                        (0..4).for_each(|k| sum[k] += s.data[o + k] as u32);
                    }
                }
                let n = ((y1 - y0) * (x1 - x0)) as u32;
                let o = ((y * w + x) * 4) as usize;
                (0..4).for_each(|k| data[o + k] = ((sum[k] + n / 2) / n) as u8);
            }
        }
        Image(Arc::new(Pixels { w, h, data, nearest: s.nearest }))
    }
}

// ------------------------------------------------------------ Schrift

/// Geschriebene Zeile als Form.
#[derive(Clone, Debug, Default)]
pub struct Text {
    pub shape: Geometry,
    pub width: f64,
    pub height: f64,
    pub ascent: f64,
}
static FONTS: LazyLock<Mutex<HashMap<String, Option<&'static [u8]>>>> = LazyLock::new(Default::default);
fn font(file: &str) -> Option<&'static [u8]> {
    *FONTS.lock().unwrap().entry(file.into()).or_insert_with(|| {
        let dir = std::env::var("WINDIR").unwrap_or("C:/Windows".into());
        std::fs::read(format!("{dir}/Fonts/{file}")).ok().map(|b| &*b.leak())
    })
}
struct Pencil<'a> {
    segs: &'a mut Vec<Seg>,
    at: P,
    k: f64,
    last: P,
}
impl Pencil<'_> {
    fn q(&self, x: f32, y: f32) -> P {
        p(self.at.x + x as f64 * self.k, self.at.y - y as f64 * self.k)
    }
}
impl ttf_parser::OutlineBuilder for Pencil<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.last = self.q(x, y);
        self.segs.push(Seg::Move(self.last));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.last = self.q(x, y);
        self.segs.push(Seg::Line(self.last));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (c, d, a) = (self.q(x1, y1), self.q(x, y), self.last);
        self.segs.push(Seg::Cubic(a + (c - a) * (2.0 / 3.0), d + (c - d) * (2.0 / 3.0), d));
        self.last = d;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let d = self.q(x, y);
        self.segs.push(Seg::Cubic(self.q(x1, y1), self.q(x2, y2), d));
        self.last = d;
    }
    fn close(&mut self) {
        self.segs.push(Seg::Close);
    }
}
impl Text {
    /// Eine Zeile; `files`: Schriften, die erste vorhandene gilt.
    pub fn line(text: &str, size: f64, files: &[&str]) -> Text {
        Text::lines(&[text.to_string()], size, files)
    }
    fn face(files: &[&str]) -> Option<ttf_parser::Face<'static>> {
        files.iter().find_map(|f| font(f)).and_then(|b| ttf_parser::Face::parse(b, 0).ok())
    }
    pub fn measure(text: &str, size: f64, files: &[&str]) -> f64 {
        let Some(f) = Text::face(files) else { return text.chars().count() as f64 * size * 0.55 };
        let k = size / f.units_per_em() as f64;
        text.chars().filter_map(|c| f.glyph_index(c)).filter_map(|g| f.glyph_hor_advance(g)).map(|a| a as f64 * k).sum()
    }
    /// Mehrere Zeilen, mittig untereinander.
    pub fn lines(lines: &[String], size: f64, files: &[&str]) -> Text {
        let Some(f) = Text::face(files) else { return Text::default() };
        let k = size / f.units_per_em() as f64;
        let (up, down) = (f.ascender() as f64 * k, -f.descender() as f64 * k);
        let widths: Vec<f64> = lines.iter().map(|l| Text::measure(l, size, files)).collect();
        let wide = widths.iter().copied().fold(0.0, f64::max);
        let mut segs = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            let mut x = (wide - widths[i]) / 2.0;
            for c in l.chars() {
                let Some(g) = f.glyph_index(c) else { continue };
                f.outline_glyph(g, &mut Pencil { segs: &mut segs, at: p(x, up + i as f64 * (up + down)), k, last: P::default() });
                x += f.glyph_hor_advance(g).unwrap_or(0) as f64 * k;
            }
        }
        Text { shape: Geometry::of(segs, true), width: wide, height: (up + down) * lines.len() as f64, ascent: up }
    }
    /// Auf höchstens `max` Zeilen dieser Breite umbrechen, die letzte endet mit Auslassung.
    pub fn wrap(text: &str, size: f64, width: f64, max: usize, files: &[&str]) -> Text {
        let m = |s: &str| Text::measure(s, size, files);
        let mut out: Vec<String> = Vec::new();
        let mut cur = String::new();
        for c in text.chars() {
            cur.push(c);
            if m(&cur) > width && cur.chars().count() > 1 {
                let cut = cur.rfind(' ').filter(|i| *i > 0).unwrap_or(cur.len() - c.len_utf8());
                let rest = cur[cut..].trim_start().to_string();
                cur.truncate(cut);
                out.push(std::mem::replace(&mut cur, rest));
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        if out.len() > max {
            let mut last = out[max - 1..].join(" ");
            while !last.is_empty() && m(&format!("{last}…")) > width {
                last.pop();
            }
            out.truncate(max - 1);
            out.push(format!("{last}…"));
        }
        Text::lines(&out, size, files)
    }
}

// ------------------------------------------------------------ Aufnehmen

#[derive(Debug)]
struct Clip {
    shape: Arc<sk::Path>,
    rule: sk::FillRule,
    mat: Mat,
    bounds: R,
    parent: Option<Arc<Clip>>,
}
#[derive(Clone, Debug)]
enum Kind {
    Fill(Arc<sk::Path>, sk::FillRule, Brush),
    Stroke(Arc<sk::Path>, Pen),
    /// Weicher Fleck: Mitte, Halbachsen.
    Blob(Brush, P, f64, f64),
    Image(Image, R),
}
#[derive(Clone, Debug)]
struct Op {
    kind: Kind,
    mat: Mat,
    alpha: f32,
    clip: Option<Arc<Clip>>,
    /// Betroffene Bildpunkte: x0, y0, x1, y1.
    area: [i32; 4],
}
enum Undo {
    Mat(Mat),
    Alpha(f64),
    Clip(Option<Arc<Clip>>),
}
#[derive(Default)]
struct State {
    ops: Vec<Op>,
    undo: Vec<Undo>,
    mat: Mat,
    alpha: f64,
    clip: Option<Arc<Clip>>,
}
pub struct Dc(RefCell<State>);
impl Default for Dc {
    fn default() -> Self {
        Dc::new()
    }
}
fn sk_bounds(q: sk::Rect) -> R {
    r(q.x() as f64, q.y() as f64, q.width() as f64, q.height() as f64)
}
impl Dc {
    pub fn new() -> Self {
        Dc(RefCell::new(State { alpha: 1.0, ..Default::default() }))
    }
    fn put(&self, kind: Kind, bounds: R, grow: f64) {
        let mut s = self.0.borrow_mut();
        if s.alpha <= 0.002 {
            return;
        }
        let mut b = s.mat.bounds(bounds).grow(grow * s.mat.size() + 1.5, grow * s.mat.size() + 1.5);
        if let Some(c) = &s.clip {
            let (x, y) = (b.x.max(c.bounds.x), b.y.max(c.bounds.y));
            b = r(x, y, b.right().min(c.bounds.right()) - x, b.bottom().min(c.bounds.bottom()) - y);
        }
        if !(b.w > 0.0 && b.h > 0.0) || !b.x.is_finite() || !b.y.is_finite() {
            return;
        }
        let i = |x: f64| x.clamp(-100000.0, 100000.0) as i32;
        let area = [i(b.x.floor()), i(b.y.floor()), i(b.right().ceil()), i(b.bottom().ceil())];
        let (mat, alpha, clip) = (s.mat, s.alpha as f32, s.clip.clone());
        s.ops.push(Op { kind, mat, alpha, clip, area });
    }
    pub fn push_transform(&self, m: Mat) {
        let mut s = self.0.borrow_mut();
        let old = s.mat;
        s.undo.push(Undo::Mat(old));
        s.mat = m.then(old);
    }
    pub fn push_opacity(&self, a: f64) {
        let mut s = self.0.borrow_mut();
        let old = s.alpha;
        s.undo.push(Undo::Alpha(old));
        s.alpha = old * a.clamp(0.0, 1.0);
    }
    pub fn push_clip(&self, g: &Geometry) {
        let mut s = self.0.borrow_mut();
        let old = s.clip.clone();
        s.undo.push(Undo::Clip(old.clone()));
        if let Some(path) = g.path() {
            let bounds = s.mat.bounds(sk_bounds(path.bounds()));
            s.clip = Some(Arc::new(Clip { shape: path, rule: g.rule(), mat: s.mat, bounds, parent: old }));
        }
    }
    pub fn pop(&self) {
        let mut s = self.0.borrow_mut();
        match s.undo.pop() {
            Some(Undo::Mat(m)) => s.mat = m,
            Some(Undo::Alpha(a)) => s.alpha = a,
            Some(Undo::Clip(c)) => s.clip = c,
            None => {}
        }
    }
    fn fill(&self, b: &Brush, g: &Geometry) {
        if matches!(b.0.fill, Fill::Solid(c) if c.a == 0) {
            return;
        }
        if let Some(path) = g.path() {
            let at = sk_bounds(path.bounds());
            self.put(Kind::Fill(path, g.rule(), b.clone()), at, 0.0);
        }
    }
    fn stroke(&self, pen: &Pen, g: &Geometry) {
        if pen.thickness <= 0.0 {
            return;
        }
        if let Some(path) = g.path() {
            let at = sk_bounds(path.bounds());
            self.put(Kind::Stroke(path, pen.clone()), at, pen.thickness * if pen.join { 0.75 } else { 2.5 });
        }
    }
    pub fn draw_geometry(&self, b: Option<&Brush>, pen: Option<&Pen>, g: &Geometry) {
        if let (true, Some(q)) = (g.0.united, pen) {
            self.stroke(q, g);
        }
        if let Some(b) = b {
            self.fill(b, g);
        }
        if let (false, Some(q)) = (g.0.united, pen) {
            self.stroke(q, g);
        }
    }
    pub fn draw_line(&self, pen: &Pen, a: P, b: P) {
        self.stroke(pen, &Geometry::line(a, b));
    }
    pub fn draw_rectangle(&self, b: Option<&Brush>, pen: Option<&Pen>, at: R) {
        self.draw_geometry(b, pen, &Geometry::rect(at));
    }
    pub fn draw_rounded_rectangle(&self, b: Option<&Brush>, pen: Option<&Pen>, at: R, rx: f64, ry: f64) {
        self.draw_geometry(b, pen, &Geometry::round_rect(at, rx, ry));
    }
    pub fn draw_ellipse(&self, b: Option<&Brush>, pen: Option<&Pen>, c: P, rx: f64, ry: f64) {
        let (rx, ry) = (rx.abs(), ry.abs());
        if rx < 1e-9 || ry < 1e-9 {
            return;
        }
        match b {
            Some(b) if b.plain() => {
                self.put(Kind::Blob(b.clone(), c, rx, ry), r(c.x - rx, c.y - ry, rx * 2.0, ry * 2.0), 0.0);
                if let Some(pen) = pen {
                    self.stroke(pen, &Geometry::ellipse(c, rx, ry));
                }
            }
            _ => self.draw_geometry(b, pen, &Geometry::ellipse(c, rx, ry)),
        }
    }
    pub fn draw_image(&self, i: &Image, at: R) {
        if i.0.w > 0 && i.0.h > 0 && at.w > 0.0 && at.h > 0.0 {
            self.put(Kind::Image(i.clone(), at), at, 0.0);
        }
    }
    pub fn draw_text(&self, t: &Text, b: &Brush, at: P) {
        self.push_transform(Mat::shift(at.x, at.y));
        self.fill(b, &t.shape);
        self.pop();
    }
    /// Weiche Ellipse mit Deckkraft.
    pub fn soft(&self, b: &Brush, c: P, rx: f64, ry: f64, opacity: f64) {
        if opacity <= 0.01 || rx < 0.5 || ry < 0.5 {
            return;
        }
        self.push_opacity(opacity.min(1.0));
        if b.plain() {
            self.draw_ellipse(Some(b), None, c, rx, ry);
        } else {
            self.draw_image(b.sprite(), r(c.x - rx, c.y - ry, rx * 2.0, ry * 2.0));
        }
        self.pop();
    }
    pub fn is_empty(&self) -> bool {
        self.0.borrow().ops.is_empty()
    }
    /// Umriss aller Zeichnungen.
    pub fn area(&self) -> Option<[i32; 4]> {
        self.0.borrow().ops.iter().map(|o| o.area).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
    }
    /// Rechnet das Rechteck (x0, y0, x1, y1) aus; `put` bekommt Zeile für Zeile: y, vorverrechnete Bildpunkte.
    pub fn render(&self, [x0, y0, x1, y1]: [i32; 4], put: impl Fn(i32, &[u8]) + Sync) {
        let (w, h) = (x1 - x0, y1 - y0);
        if w <= 0 || h <= 0 {
            return;
        }
        let s = self.0.borrow();
        let ops: Vec<&Op> = s.ops.iter().filter(|o| o.area[0] < x1 && o.area[2] > x0 && o.area[1] < y1 && o.area[3] > y0).collect();
        let step = (h / (rayon::current_num_threads() as i32 * 3)).clamp(16, 96);
        (0..(h + step - 1) / step).into_par_iter().for_each(|n| {
            let (a, b) = (y0 + n * step, (y0 + (n + 1) * step).min(y1));
            let Some(mut px) = sk::Pixmap::new(w as u32, (b - a) as u32) else { return };
            let mut masks: HashMap<usize, sk::Mask> = HashMap::new();
            ops.iter().filter(|o| o.area[1] < b && o.area[3] > a).for_each(|o| one(o, &mut px, x0, a, &mut masks));
            px.data().chunks_exact((w * 4) as usize).enumerate().for_each(|(i, row)| put(a + i as i32, row));
        });
    }
    /// Alles als Bild.
    pub fn image(&self, w: i32, h: i32) -> Image {
        let out: Vec<Mutex<Vec<u8>>> = (0..h).map(|_| Mutex::new(Vec::new())).collect();
        self.render([0, 0, w, h], |y, row| *out[y as usize].lock().unwrap() = row.to_vec());
        Image::premultiplied(w, h, out.into_iter().flat_map(|m| m.into_inner().unwrap()).collect())
    }
}

fn mask(c: &Arc<Clip>, w: u32, h: u32, shift: Mat, masks: &mut HashMap<usize, sk::Mask>) -> Option<sk::Mask> {
    let key = Arc::as_ptr(c) as usize;
    if let Some(m) = masks.get(&key) {
        return Some(m.clone());
    }
    let mut m = sk::Mask::new(w, h)?;
    m.fill_path(&c.shape, c.rule, true, c.mat.then(shift).sk());
    if let Some(up) = &c.parent {
        let o = mask(up, w, h, shift, masks)?;
        m.data_mut().iter_mut().zip(o.data()).for_each(|(a, b)| *a = (*a as u32 * *b as u32 / 255) as u8);
    }
    masks.insert(key, m.clone());
    Some(m)
}

fn one(o: &Op, px: &mut sk::Pixmap, x0: i32, y0: i32, masks: &mut HashMap<usize, sk::Mask>) {
    let shift = Mat::shift(-x0 as f64, -y0 as f64);
    let mat = o.mat.then(shift);
    let (w, h) = (px.width() as i32, px.height() as i32);
    let clip = match &o.clip {
        Some(c) => match mask(c, w as u32, h as u32, shift, masks) {
            Some(m) => Some(m),
            None => return,
        },
        None => None,
    };
    let area = [(o.area[0] - x0).max(0), (o.area[1] - y0).max(0), (o.area[2] - x0).min(w), (o.area[3] - y0).min(h)];
    let paint = |b: &Brush, at: R| -> Option<sk::Paint<'static>> {
        let mut shader = b.shader(at)?;
        if o.alpha < 0.999 {
            shader.apply_opacity(o.alpha);
        }
        Some(sk::Paint { shader, anti_alias: true, ..Default::default() })
    };
    match &o.kind {
        Kind::Fill(path, rule, b) => {
            if let Some(q) = paint(b, sk_bounds(path.bounds())) {
                px.fill_path(path, &q, *rule, mat.sk(), clip.as_ref());
            }
        }
        Kind::Stroke(path, pen) => {
            if let Some(q) = paint(&pen.brush, sk_bounds(path.bounds())) {
                px.stroke_path(path, &q, &pen.stroke(), mat.sk(), clip.as_ref());
            }
        }
        Kind::Blob(b, c, rx, ry) => {
            // Bildpunkt → Einheitskreis
            let Some(inv) = Mat::new(*rx, 0.0, 0.0, *ry, c.x, c.y).then(mat).inverse() else { return };
            let ramp = b.ramp();
            let k = (o.alpha * 256.0) as u32;
            let data = px.data_mut();
            for y in area[1]..area[3] {
                let q = inv.at(p(0.5, y as f64 + 0.5));
                // |q + x·d|² < 1
                let (dx, dy) = (inv.a, inv.b);
                let (aa, bb, cc) = (dx * dx + dy * dy, q.x * dx + q.y * dy, q.x * q.x + q.y * q.y - 1.0);
                let disc = bb * bb - aa * cc;
                if disc <= 0.0 {
                    continue;
                }
                let root = disc.sqrt();
                let from = (((-bb - root) / aa).ceil() as i32).max(area[0]);
                let to = (((-bb + root) / aa).floor() as i32 + 1).min(area[2]);
                if from >= to {
                    continue;
                }
                let (mut ux, mut uy) = ((q.x + dx * from as f64) as f32, (q.y + dy * from as f64) as f32);
                let (sx, sy) = (dx as f32, dy as f32);
                let s = ((y * w + from) * 4) as usize;
                for (i, d) in data[s..s + ((to - from) * 4) as usize].chunks_exact_mut(4).enumerate() {
                    let t = ((ux * ux + uy * uy).sqrt() * 256.0) as usize;
                    ux += sx;
                    uy += sy;
                    let c = u32::from_ne_bytes(ramp[t.min(256)]);
                    let k = match &clip {
                        Some(m) => k * m.data()[s / 4 + i] as u32 / 255,
                        None => k,
                    };
                    over(d, c, k);
                }
            }
        }
        Kind::Image(img, at) => {
            let s = &img.0;
            let Some(inv) = Mat::new(at.w / s.w as f64, 0.0, 0.0, at.h / s.h as f64, at.x, at.y).then(mat).inverse() else { return };
            let k = (o.alpha * 256.0) as u32;
            let data = px.data_mut();
            if !s.nearest && clip.is_none() && inv.b.abs() < 1e-9 && inv.c.abs() < 1e-9 {
                return straight(s, inv, k, area, data, w);
            }
            for y in area[1]..area[3] {
                let q = inv.at(p(0.5, y as f64 + 0.5));
                // welche Spalten im Bild liegen
                let (mut from, mut to) = (area[0] as f64, area[2] as f64);
                for (o, d, hi) in [(q.x, inv.a, s.w as f64), (q.y, inv.b, s.h as f64)] {
                    if d.abs() < 1e-9 {
                        if o < 0.0 || o >= hi {
                            to = from;
                        }
                        continue;
                    }
                    let (a, b) = (-o / d, (hi - o) / d);
                    from = from.max(a.min(b).ceil());
                    to = to.min(a.max(b).floor() + 1.0);
                }
                let (from, to) = (from as i32, to as i32);
                if from >= to {
                    continue;
                }
                // Festkomma mit 16 Nachkommastellen, weiche Bilder um einen halben Punkt versetzt
                let shift = if s.nearest { 0.0 } else { 0.5 };
                let fix = |x: f64| (x * 65536.0).floor() as i32;
                let (mut u, mut v) = (fix(q.x + inv.a * from as f64 - shift), fix(q.y + inv.b * from as f64 - shift));
                let (du, dv) = ((inv.a * 65536.0).round() as i32, (inv.b * 65536.0).round() as i32);
                let row = (y * w) as usize;
                for (x, d) in (row + from as usize..).zip(data[(row + from as usize) * 4..(row + to as usize) * 4].chunks_exact_mut(4)) {
                    let (i, j) = (u >> 16, v >> 16);
                    let (a, b) = ((u >> 8 & 255) as u32, (v >> 8 & 255) as u32);
                    u += du;
                    v += dv;
                    let c = if s.nearest {
                        if i < 0 || j < 0 || i >= s.w || j >= s.h {
                            continue;
                        }
                        pixel(s, i, j)
                    } else if i >= 0 && j >= 0 && i < s.w - 1 && j < s.h - 1 {
                        let o = (j * s.w + i) as usize;
                        let (top, low) = (&s.data[o * 4..o * 4 + 8], &s.data[(o + s.w as usize) * 4..(o + s.w as usize) * 4 + 8]);
                        blend(blend(dot(top, 0), dot(top, 1), a), blend(dot(low, 0), dot(low, 1), a), b)
                    } else {
                        let g = |i: i32, j: i32| pixel(s, i.clamp(0, s.w - 1), j.clamp(0, s.h - 1));
                        blend(blend(g(i, j), g(i + 1, j), a), blend(g(i, j + 1), g(i + 1, j + 1), a), b)
                    };
                    let k = match &clip {
                        Some(m) => k * m.data()[x] as u32 / 255,
                        None => k,
                    };
                    over(d, c, k);
                }
            }
        }
    }
}
/// Ungedrehtes Bild: die Spalten liegen in jeder Zeile gleich.
fn straight(s: &Pixels, inv: Mat, k: u32, area: [i32; 4], data: &mut [u8], w: i32) {
    let spot = |at: f64, size: i32| {
        let f = ((at - 0.5) * 256.0).floor() as i32;
        let (i, t) = (f >> 8, (f & 255) as u32);
        (i.clamp(0, size - 1), (i + 1).clamp(0, size - 1), t)
    };
    let inside = |at: f64, size: i32| at >= 0.0 && at < size as f64;
    let columns: Vec<(usize, usize, u32)> = (area[0]..area[2])
        .map(|x| inv.a * (x as f64 + 0.5) + inv.e)
        .map(|u| if inside(u, s.w) { spot(u, s.w) } else { (-1, 0, 0) })
        .map(|(i, j, t)| (i as usize, j as usize, t))
        .collect();
    let line = |j: i32| &s.data[(j * s.w * 4) as usize..((j + 1) * s.w * 4) as usize];
    for y in area[1]..area[3] {
        let v = inv.d * (y as f64 + 0.5) + inv.f;
        if !inside(v, s.h) {
            continue;
        }
        let (j0, j1, b) = spot(v, s.h);
        let (top, low) = (line(j0), line(j1));
        let at = ((y * w + area[0]) * 4) as usize;
        for (d, (i, n, a)) in data[at..].chunks_exact_mut(4).zip(&columns) {
            if *i == usize::MAX {
                continue;
            }
            let c = blend(blend(dot(top, *i), dot(top, *n), *a), blend(dot(low, *i), dot(low, *n), *a), b);
            over(d, c, k);
        }
    }
}
/// Bildpunkt als Zahl; gerechnet wird je zwei Farben auf einmal.
#[inline]
fn dot(row: &[u8], i: usize) -> u32 {
    u32::from_ne_bytes(row[i * 4..i * 4 + 4].try_into().unwrap())
}
const HALF: u32 = 0x00FF_00FF;
#[inline]
fn blend(a: u32, b: u32, t: u32) -> u32 {
    let low = (((a & HALF) * (256 - t) + (b & HALF) * t) >> 8) & HALF;
    let high = (((a >> 8) & HALF) * (256 - t) + ((b >> 8) & HALF) * t) & !HALF;
    low | high
}
#[inline]
fn pixel(s: &Pixels, i: i32, j: i32) -> u32 {
    dot(&s.data, (j * s.w + i) as usize)
}
/// Vorverrechnete Farbe mit Deckkraft k (0 … 256) darüberlegen.
#[inline]
fn over(d: &mut [u8], c: u32, k: u32) {
    let c = blend(0, c, k);
    let a = c.to_ne_bytes()[3] as u32;
    if a == 0 {
        return;
    }
    let inv = 255 - a;
    let to: &mut [u8; 4] = d.try_into().unwrap();
    let under = u32::from_ne_bytes(*to);
    // genau durch 255 geteilt
    let part = |x: u32| {
        let t = x * inv + 0x0080_0080;
        ((t + ((t >> 8) & HALF)) >> 8) & HALF
    };
    *to = (c + (part(under & HALF) | part((under >> 8) & HALF) << 8)).to_ne_bytes();
}

/// Pinsel und Stifte mit eingerechneter Deckkraft, einmal angelegt.
static FADED: LazyLock<Mutex<HashMap<(usize, i32), (Brush, Brush)>>> = LazyLock::new(Default::default);
pub struct Soft;
impl Soft {
    pub fn draw(dc: &Dc, b: &Brush, c: P, rx: f64, ry: f64, opacity: f64, _resolution: i32) {
        dc.soft(b, c, rx, ry, opacity);
    }
    pub fn fade(b: &Brush, opacity: f64) -> Brush {
        let level = ((opacity * 32.0).round_ties_even() as i32).clamp(0, 32);
        if level == 32 {
            return b.clone();
        }
        let mut all = FADED.lock().unwrap();
        if all.len() > 4000 {
            all.clear();
        }
        // der Pinsel bleibt gemerkt, sonst könnte seine Kennung neu vergeben werden
        all.entry((b.id(), level))
            .or_insert_with(|| {
                let c = b.color();
                (b.clone(), Brush::solid(Color { a: (c.a as f64 * level as f64 / 32.0).round() as u8, ..c }))
            })
            .1
            .clone()
    }
    pub fn fade_pen(b: &Brush, width: f64, opacity: f64) -> Pen {
        Pen::new(&Soft::fade(b, opacity), ((width * 20.0).round_ties_even()).max(1.0) / 20.0, true, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfade() {
        let (s, _) = parse("M 0,0 L 10,0 10,10 Z");
        assert_eq!(s.len(), 4);
        let (s, nz) = parse("F1 M1-2C3,4,5,6,7.5.5A 2,2 0 0 1 9,9z");
        assert!(nz);
        assert!(matches!(s[1], Seg::Cubic(_, _, q) if q == p(7.5, 0.5)));
    }

    #[test]
    fn fleck_und_bild() {
        let dc = Dc::new();
        dc.draw_ellipse(Some(&Brush::radial(vec![(Color::WHITE, 0.0), (Color::argb(0, 255, 255, 255), 1.0)])), None, p(20.0, 20.0), 10.0, 10.0);
        let i = dc.image(40, 40);
        let a = |x: i32, y: i32| i.data()[((y * 40 + x) * 4 + 3) as usize];
        assert!(a(20, 20) > 230 && a(5, 5) == 0 && (100..150).contains(&a(25, 20)));
        let dc = Dc::new();
        dc.draw_image(&i, r(0.0, 0.0, 80.0, 80.0));
        let j = dc.image(80, 80);
        assert!(j.data()[((40 * 80 + 40) * 4 + 3) as usize] > 220);
    }

    #[test]
    fn ausschnitt_begrenzt() {
        let dc = Dc::new();
        dc.push_clip(&Geometry::rect(r(0.0, 0.0, 10.0, 40.0)));
        dc.draw_rectangle(Some(&Brush::hex("#FF0000")), None, r(0.0, 0.0, 40.0, 40.0));
        dc.pop();
        let i = dc.image(40, 40);
        assert_eq!((i.data()[(5 * 40 + 5) * 4 + 3], i.data()[(5 * 40 + 20) * 4 + 3]), (255, 0));
    }
}
