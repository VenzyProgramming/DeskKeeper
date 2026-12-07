//! Tiere als Szenen: Bengalkatze, Mops und Schäferhund bringen die Symbole durcheinander.
//! Der ganze Ablauf wird beim Erstellen in Schritten von 1/60 s durchgespielt und aufgezeichnet.

use super::pet_data::*;
use super::*;
use std::sync::Mutex;

pub struct Anim {
    pub name: &'static str,
    pub row: i32,
    pub count: i32,
    pub fps: f64,
    pub mouth: &'static [(f64, f64)],
    pub paw: &'static [(f64, f64)],
}
/// Bildbogen eines Tiers: Bodenlinie `g`, Drehpunkt `px`.
pub struct Sheet {
    pub file: &'static [u8],
    pub w: i32,
    pub h: i32,
    pub g: f64,
    pub px: f64,
    pub anims: &'static [Anim],
}
static LOADED: LazyLock<Mutex<HashMap<usize, Image>>> = LazyLock::new(Default::default);
fn load(file: &'static [u8]) -> Image {
    LOADED.lock().unwrap().entry(file.as_ptr() as usize).or_insert_with(|| Image::png(file)).clone()
}
static CUT: LazyLock<Mutex<HashMap<(usize, [i32; 4]), Image>>> = LazyLock::new(Default::default);
fn cut(file: &'static [u8], at: [i32; 4]) -> Image {
    CUT.lock().unwrap().entry((file.as_ptr() as usize, at)).or_insert_with(|| load(file).pixels(at[0], at[1], at[2], at[3])).clone()
}
impl Sheet {
    pub fn of(&self, name: &str) -> usize {
        self.anims.iter().position(|a| a.name == name).unwrap_or(0)
    }
    /// Ein Bild in Kunstpixeln ab (0, 0); `left`: Blick nach links.
    fn frame(&self, dc: &Dc, anim: usize, frame: i32, left: bool) {
        let i = cut(self.file, [frame * self.w, self.anims[anim].row * self.h, self.w, self.h]);
        if left {
            dc.push_transform(Mat::new(-1.0, 0.0, 0.0, 1.0, self.w as f64, 0.0));
        }
        dc.draw_image(&i, m::r(0.0, 0.0, self.w as f64, self.h as f64));
        if left {
            dc.pop();
        }
    }
    /// Vorschaubild, Mitte `c`, etwa `width` breit.
    pub fn hero(&self, dc: &Dc, anim: &str, frame: i32, c: P, width: f64) {
        let (w, h) = (self.w as f64, self.h as f64);
        let k = (width / w).round_ties_even().max(1.0);
        let (top, left) = ((c.y - h / 2.0 * k).round(), (c.x - w / 2.0 * k).round());
        dc.draw_ellipse(Some(&SHADOW), None, m::p(c.x, top + (self.g + 0.5) * k), w * 0.34 * k, 2.2 * k);
        dc.push_transform(Mat::new(k, 0.0, 0.0, k, left, top));
        self.frame(dc, self.of(anim), frame, false);
        dc.pop();
    }
}
static EXTRAS: &[u8] = include_bytes!("../../assets/tiere-extras.png");
const BED: (i32, i32) = (40, 18);
const MOUND: (i32, i32) = (44, 16);
const STAGES: i32 = 6;
/// Hundekorb; vorn: nur der vordere Rand.
fn draw_bed(dc: &Dc, front: bool) {
    let top = if front { BED.1 * 9 / 16 } else { 0 };
    dc.draw_image(&cut(EXTRAS, [0, top, BED.0, BED.1 - top]), m::r(0.0, top as f64, BED.0 as f64, (BED.1 - top) as f64));
}

// Pixelschrift 3 × 5
const GLYPHS: &[(char, [&str; 5])] = &[
    ('A', [".#.", "#.#", "###", "#.#", "#.#"]),
    ('C', [".##", "#..", "#..", "#..", ".##"]),
    ('E', ["###", "#..", "##.", "#..", "###"]),
    ('F', ["###", "#..", "##.", "#..", "#.."]),
    ('H', ["#.#", "#.#", "###", "#.#", "#.#"]),
    ('I', ["###", ".#.", ".#.", ".#.", "###"]),
    ('O', [".#.", "#.#", "#.#", "#.#", ".#."]),
    ('S', [".##", "#..", ".#.", "..#", "##."]),
    ('T', ["###", ".#.", ".#.", ".#.", ".#."]),
    ('U', ["#.#", "#.#", "#.#", "#.#", "###"]),
    ('W', ["#.#", "#.#", "###", "###", "#.#"]),
    ('Z', ["###", "..#", ".#.", "#..", "###"]),
    ('!', [".#.", ".#.", ".#.", "...", ".#."]),
    ('?', ["##.", "..#", ".#.", "...", ".#."]),
];
fn pixel_text(dc: &Dc, text: &str, at: P, k: f64, b: &Brush) {
    for (i, c) in text.chars().enumerate() {
        let Some((_, g)) = GLYPHS.iter().find(|g| g.0 == c) else { continue };
        for (y, row) in g.iter().enumerate() {
            for (x, dot) in row.bytes().enumerate() {
                if dot == b'#' {
                    dc.draw_rectangle(Some(b), None, m::r(at.x + (i * 4 + x) as f64 * k, at.y + y as f64 * k, k, k));
                }
            }
        }
    }
}

const DT: f64 = 1.0 / 60.0;
const FRICTION: f64 = 3.2;
const CAP: f64 = 95.0;

#[derive(Clone, Copy, PartialEq)]
pub enum PetRaidKind {
    Cat,
    Pug,
    Shepherd,
}
use PetRaidKind::*;

#[derive(Clone, Copy)]
struct Pose {
    x: f64,
    y: f64,
    face: f64,
    anim: usize,
    frame: i32,
}
#[derive(Clone, Copy)]
struct Sample {
    t: f64,
    x: f64,
    y: f64,
    sy: f64,
    a: f64,
    above: bool,
}
#[derive(Clone)]
struct Fx {
    kind: &'static str,
    t: f64,
    life: f64,
    p: P,
    v: V,
    vz: f64,
    text: &'static str,
    dir: i32,
}
struct Mound {
    c: P,
    from: f64,
    to: f64,
    width: f64,
}
/// Ein Symbol im Spiel.
struct Ico {
    start: P,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    z: f64,
    vz: f64,
    sy: f64,
    a: f64,
    hold: f64,
    sink: f64,
    cool: f64,
    jit: f64,
    alive: bool,
    carried: bool,
    tries: i32,
    track: Vec<Sample>,
    gone: f64,
    last: Option<Sample>,
}
impl Ico {
    fn new(p: P) -> Self {
        Ico { start: p, x: p.x, y: p.y, vx: 0.0, vy: 0.0, z: 0.0, vz: 0.0, sy: 1.0, a: 1.0, hold: 0.0, sink: 0.0, cool: 0.0, jit: 0.0, alive: true, carried: false, tries: 0, track: Vec::new(), gone: f64::INFINITY, last: None }
    }
    fn at(&self) -> P {
        m::p(self.x, self.y)
    }
    fn free(&self) -> bool {
        self.alive && !self.carried && self.sink <= 0.0
    }
    fn stop(&mut self) {
        (self.vx, self.vy, self.vz) = (0.0, 0.0, 0.0);
    }
}

pub struct PetRaid {
    kind: PetRaidKind,
    sheet: &'static Sheet,
    k: f64,
    size: f64,
    length: f64,
    screens: Vec<R>,
    primary: R,
    random: Random,
    poses: Vec<Pose>,
    effects: Vec<Fx>,
    mounds: Vec<Mound>,
    bed: Option<P>,
    sleep_from: f64,
    blasts: Vec<(P, f64)>,
    last_impact: f64,
    end: f64,
    /// Tier mitten in der Aktion.
    pub preview: f64,
    /// Symbole, die nur wegen der Zeitgrenze verschwanden.
    pub leftovers: usize,
    ics: Vec<Ico>,
    known: HashMap<P, usize>,
    t: f64,
    ax: f64,
    ay: f64,
    vx: f64,
    vy: f64,
    anim_t: f64,
    wobble: f64,
    rate: f64,
    face: f64,
    anim: usize,
    forced: i32,
    carry: Option<usize>,
}

type Act<'a> = &'a mut dyn FnMut(&mut PetRaid, i32);
fn nothing(_: &mut PetRaid, _: i32) {}

impl PetRaid {
    pub fn new(kind: PetRaidKind, primary: R, targets: &[P], icon_size: f64, screens: Option<&[R]>) -> Self {
        let (sheet, length, seed) = match kind {
            Cat => (&CAT, 30.0, 31),
            Pug => (&PUG, 24.0, 47),
            Shepherd => (&SHEPHERD, 46.0, 59),
        };
        let k = (icon_size / 16.0).round_ties_even().max(2.0);
        let mut s = PetRaid {
            kind,
            sheet,
            k,
            size: icon_size,
            length,
            screens: screens.filter(|s| !s.is_empty()).map_or(vec![primary], |s| s.to_vec()),
            primary,
            random: Random::new(seed),
            poses: Vec::new(),
            effects: Vec::new(),
            mounds: Vec::new(),
            bed: None,
            sleep_from: f64::INFINITY,
            blasts: Vec::new(),
            last_impact: 1.0,
            end: 0.0,
            preview: 2.0,
            leftovers: 0,
            ics: targets.distinct_().into_iter().map(Ico::new).collect(),
            known: HashMap::new(),
            t: 0.0,
            ax: primary.x - 60.0 * k,
            ay: primary.bottom() - icon_size,
            vx: 0.0,
            vy: 0.0,
            anim_t: 0.0,
            wobble: 0.0,
            rate: 1.0,
            face: 1.0,
            anim: 0,
            forced: -1,
            carry: None,
        };
        let _ = match kind {
            Cat => s.cat(),
            Pug => s.pug(),
            Shepherd => s.shepherd(),
        };
        for i in 0..s.ics.len() {
            if s.ics[i].alive {
                s.leftovers += 1;
                s.dust_at(i);
                s.vanish(i);
            }
        }
        s.step();
        s.known = s.ics.iter().enumerate().map(|(n, i)| (i.start, n)).collect();
        s.blasts = s.ics.iter().map(|i| (i.start, i.gone.min(s.t))).collect();
        s.last_impact = s.blasts.iter().map(|b| b.1).reduce(f64::max).unwrap_or(1.0);
        s.end = s.t + 0.3;
        s
    }

    // ---------------------------------------------------------------- Abfrage

    fn sample(&self, start: P, time: f64) -> Option<Sample> {
        let s = &self.ics[*self.known.get(&start)?].track;
        let lo = s.partition_point(|x| x.t <= time).checked_sub(1)?;
        let a = s[lo];
        if let Some(b) = s.get(lo + 1).filter(|b| b.t - a.t < 1.6 * DT) {
            let q = (time - a.t) / (b.t - a.t);
            let mix = |x: f64, y: f64| x + (y - x) * q;
            return Some(Sample { t: time, x: mix(a.x, b.x), y: mix(a.y, b.y), sy: mix(a.sy, b.sy), a: mix(a.a, b.a), above: a.above });
        }
        Some(a)
    }

    // ---------------------------------------------------------------- Spiel

    fn gy(&self, i: usize) -> f64 {
        self.ics[i].y + self.size * 0.5
    }
    fn ground(&self, i: usize) -> P {
        m::p(self.ics[i].x, self.gy(i))
    }
    fn me(&self) -> P {
        m::p(self.ax, self.ay)
    }
    fn free(&self) -> Vec<usize> {
        (0..self.ics.len()).filter(|i| self.ics[*i].free()).collect()
    }
    fn any(&self) -> bool {
        self.ics.iter().any(Ico::free)
    }
    fn next(&self) -> f64 {
        self.random.next_f64()
    }
    fn on_screen(&self, p: P, margin: f64) -> bool {
        self.screens.iter().any(|s| s.grow(margin, margin).contains(p))
    }
    fn screen_of(&self, p: P) -> R {
        self.screens.iter().find(|s| s.contains(p)).or_else(|| self.screens.iter().min_by(|a, b| (a.center() - p).len2().total_cmp(&(b.center() - p).len2()))).copied().unwrap_or(self.primary)
    }
    fn set(&mut self, name: &str) {
        let i = self.sheet.of(name);
        if i != self.anim {
            self.anim = i;
            self.anim_t = 0.0;
        }
        self.forced = -1;
    }
    fn anchor(&self, mouth: bool, frame: i32) -> P {
        let a = &self.sheet.anims[self.anim];
        let p = (if mouth { a.mouth } else { a.paw })[frame as usize];
        m::p(self.ax + (p.0 - self.sheet.px) * self.k * self.face, self.ay + (p.1 - self.sheet.g) * self.k)
    }
    fn frame_now(&self) -> i32 {
        let a = &self.sheet.anims[self.anim];
        if self.forced >= 0 { self.forced } else { (self.anim_t * a.fps * self.rate) as i32 % a.count }
    }
    fn mouth(&self) -> P {
        self.anchor(true, self.frame_now())
    }
    /// Tempo, zu dem die Schrittfolge passt (Kunstpixel je Sekunde).
    fn nominal(&self, name: &str) -> f64 {
        match (self.kind, name) {
            (Cat, "walk") => 46.0,
            (Cat, "run") => 130.0,
            (Cat, "stalk") => 24.0,
            (Pug, "walk") => 40.0,
            (Pug, "carry") => 44.0,
            (Pug, "run") => 118.0,
            (Shepherd, "trot") => 56.0,
            (Shepherd, "carry") => 60.0,
            (Shepherd, "run") => 165.0,
            _ => 0.0,
        }
    }
    /// Ein Schritt; `None`, wenn die Zeit um ist.
    fn tick(&mut self) -> Option<()> {
        self.step();
        (self.t <= CAP).then_some(())
    }
    fn step(&mut self) {
        let frame = self.frame_now();
        self.poses.push(Pose { x: self.ax, y: self.ay, face: self.face, anim: self.anim, frame });
        if let Some(c) = self.carry {
            let m = self.anchor(true, frame);
            let (x, y) = (m.x + self.face * 6.0 * self.k + self.wobble, m.y + 5.0 * self.k);
            let i = &mut self.ics[c];
            (i.x, i.y, i.z) = (x, y, 0.0);
        }
        self.physics();
        for i in 0..self.ics.len() {
            self.record(i);
        }
        self.t += DT;
        self.anim_t += DT;
    }
    fn physics(&mut self) {
        let (k, size) = (self.k, self.size);
        let g = 420.0 * k;
        for n in 0..self.ics.len() {
            if !self.ics[n].alive {
                continue;
            }
            let i = &mut self.ics[n];
            i.cool = (i.cool - DT).max(0.0);
            i.jit = (i.jit - DT).max(0.0);
            if i.sink > 0.0 {
                i.sy = (i.sy - i.sink * DT).max(0.0);
                i.a = (i.sy * 2.2).clamp(0.0, 1.0);
                if i.sy <= 0.04 {
                    self.vanish(n);
                }
                continue;
            }
            i.sy += ((if i.hold > 0.0 { i.hold } else { 1.0 }) - i.sy) * 0.25;
            if i.carried {
                continue;
            }
            i.x += i.vx * DT;
            i.y += i.vy * DT;
            i.vz -= g * DT;
            i.z += i.vz * DT;
            if i.z <= 0.0 {
                i.z = 0.0;
                i.vz = if i.vz < -70.0 * k { -i.vz * 0.3 } else { 0.0 };
                let f = (-FRICTION * DT).exp();
                i.vx *= f;
                i.vy *= f;
                if i.vx.abs() < 2.0 && i.vy.abs() < 2.0 {
                    (i.vx, i.vy) = (0.0, 0.0);
                }
            }
            let at = i.at();
            if self.kind == Shepherd {
                // der Hund treibt zusammen, nichts rutscht über den Rand
                let s = self.screen_of(at).grow(-size * 0.5, -size * 0.5);
                let i = &mut self.ics[n];
                if i.x < s.x {
                    (i.x, i.vx) = (s.x, i.vx.abs() * 0.3);
                } else if i.x > s.right() {
                    (i.x, i.vx) = (s.right(), -i.vx.abs() * 0.3);
                }
                if i.y < s.y {
                    (i.y, i.vy) = (s.y, i.vy.abs() * 0.3);
                } else if i.y > s.bottom() {
                    (i.y, i.vy) = (s.bottom(), -i.vy.abs() * 0.3);
                }
            } else if !self.on_screen(at, size * 0.6) {
                self.vanish(n);
            }
        }
        // Stöße zwischen Symbolen
        let min = size * 1.05;
        let live = self.free();
        for (n, &ia) in live.iter().enumerate() {
            for &ib in &live[n + 1..] {
                let [a, b] = self.ics.get_disjoint_mut([ia, ib]).unwrap();
                let still = |i: &Ico| i.vx == 0.0 && i.vy == 0.0 && i.z == 0.0;
                if still(a) && still(b) || (a.z - b.z).abs() > size * 0.6 {
                    continue;
                }
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                if dx.abs() >= min || dy.abs() >= min {
                    continue;
                }
                let d = (dx * dx + dy * dy).sqrt();
                if d < 0.01 || d >= min {
                    continue;
                }
                let (nx, ny, over) = (dx / d, dy / d, (min - d) / 2.0);
                a.x -= nx * over;
                a.y -= ny * over;
                b.x += nx * over;
                b.y += ny * over;
                let rv = (b.vx - a.vx) * nx + (b.vy - a.vy) * ny;
                if rv < 0.0 {
                    let imp = -rv * 0.8;
                    a.vx -= nx * imp;
                    a.vy -= ny * imp;
                    b.vx += nx * imp;
                    b.vy += ny * imp;
                }
            }
        }
    }
    fn record(&mut self, n: usize) {
        let t = self.t;
        let i = &mut self.ics[n];
        if !i.alive && i.gone < t - 1e-6 {
            return;
        }
        let shiver = if i.jit > 0.0 { (self.random.next_below(3) - 1) as f64 * self.k * 0.5 } else { 0.0 };
        let now = Sample { t, x: i.x + shiver, y: i.y - i.z, sy: i.sy, a: i.a, above: i.carried };
        let was = i.last.unwrap_or(Sample { t, x: i.start.x, y: i.start.y, sy: 1.0, a: 1.0, above: false });
        if (now.x - was.x).abs() > 0.2 || (now.y - was.y).abs() > 0.2 || (now.sy - was.sy).abs() > 0.004 || (now.a - was.a).abs() > 0.004 || now.above != was.above {
            i.track.push(now);
            i.last = Some(now);
        }
    }
    fn vanish(&mut self, n: usize) {
        let i = &mut self.ics[n];
        if i.alive {
            i.alive = false;
            i.carried = false;
            i.gone = self.t;
            if self.carry == Some(n) {
                self.carry = None;
            }
        }
    }
    /// Weg in diese Richtung, bis das Symbol keinen Bildschirm mehr berührt.
    fn exit_distance(&self, p: P, dir: f64) -> f64 {
        let step = self.size * 0.3;
        let mut s = 0.0;
        while s < 20000.0 {
            if !self.on_screen(p + m::v(dir, 0.0) * s, self.size * 0.6) {
                return s;
            }
            s += step;
        }
        20000.0
    }
    fn exit_dir(&self, p: P) -> f64 {
        if self.exit_distance(p, 1.0) <= self.exit_distance(p, -1.0) { 1.0 } else { -1.0 }
    }
    /// Punkt seitlich neben allen Bildschirmen auf dieser Höhe.
    fn outside(&self, p: P) -> P {
        let dir = self.exit_dir(p);
        let mut x = p.x + dir * (self.exit_distance(p, dir) + (self.sheet.w + 6) as f64 * self.k);
        for _ in 0..200 {
            if !self.sprite_on_screen(x, p.y) {
                break;
            }
            x += dir * self.size;
        }
        m::p(x, p.y)
    }
    fn sprite_on_screen(&self, x: f64, y: f64) -> bool {
        let (w, k) = (self.sheet.w as f64, self.k);
        let b = m::r(x - w * k, y - self.sheet.g * k, 2.0 * w * k, self.sheet.h as f64 * k);
        self.screens.iter().any(|s| s.x <= b.right() && b.x <= s.right() && s.y <= b.bottom() && b.y <= s.bottom())
    }
    /// Anfang und Ende liegen ganz außerhalb aller Bildschirme.
    pub fn enters_and_leaves_offscreen(&self) -> (bool, bool) {
        let out = |p: Option<&Pose>| p.is_none_or(|p| !self.sprite_on_screen(p.x, p.y));
        (out(self.poses.first()), self.kind == Pug || out(self.poses.last()))
    }

    // ---------------------------------------------------------------- Bausteine

    /// Die gerade Strecke bleibt auf den Bildschirmen.
    fn clear(&self, a: P, b: P) -> bool {
        let n = (((b - a).len() / (self.size * 0.5)) as i32).max(2);
        (0..=n).all(|i| self.on_screen(a + (b - a) * (i as f64 / n as f64), self.size * 0.4))
    }
    fn walk(&mut self, to: P, name: &str, speed: f64) -> Option<()> {
        self.go(to, name, speed, 0.0, None, 0.0)
    }
    fn walk_to(&mut self, to: P, name: &str, speed: f64, face: f64) -> Option<()> {
        self.go(to, name, speed, 0.0, None, face)
    }
    fn go(&mut self, to: P, name: &str, speed: f64, kick: f64, herd: Option<P>, face: f64) -> Option<()> {
        let from = self.me();
        if self.on_screen(from, 0.0) && self.on_screen(to, 0.0) && !self.clear(from, to) {
            // über eine Ecke
            let (c1, c2) = (m::p(from.x, to.y), m::p(to.x, from.y));
            if let Some(v) = [c2, c1].into_iter().find(|c| self.clear(from, *c) && self.clear(*c, to)) {
                self.leg(v, name, speed, kick, herd, 0.0)?;
            }
        }
        self.leg(to, name, speed, kick, herd, face)
    }
    fn leg(&mut self, to: P, name: &str, speed: f64, kick: f64, herd: Option<P>, face: f64) -> Option<()> {
        self.set(name);
        let nominal = self.nominal(name);
        self.rate = if nominal > 0.0 { (speed / nominal).clamp(0.7, 2.2) } else { 1.0 };
        for _ in 0..6000 {
            let (dx, dy) = (to.x - self.ax, to.y - self.ay);
            let (d, st) = ((dx * dx + dy * dy).sqrt(), speed * self.k * DT);
            if dx.abs() > 0.6 * self.k {
                self.face = if dx > 0.0 { 1.0 } else { -1.0 };
            }
            if d <= st {
                (self.ax, self.ay, self.vx, self.vy) = (to.x, to.y, 0.0, 0.0);
                if face != 0.0 {
                    self.face = face;
                }
                return self.tick();
            }
            self.vx = dx / d * speed * self.k;
            self.vy = dy / d * speed * self.k;
            self.ax += self.vx * DT;
            self.ay += self.vy * DT;
            if kick > 0.0 {
                self.kick(kick);
            }
            if let Some(c) = herd {
                self.herd(c);
            }
            self.tick()?;
        }
        Some(())
    }
    /// Spielt eine Bewegung; `ev` bei jedem neuen Bild, `slide` mit dem Fortschritt.
    fn play_all(&mut self, name: &str, loops: f64, ev: Act, hold: f64, slide: &mut dyn FnMut(&mut PetRaid, f64), speed: f64) -> Option<()> {
        self.set(name);
        self.anim_t = 0.0;
        self.rate = 1.0;
        let a = &self.sheet.anims[self.anim];
        let fps = a.fps * speed;
        let frames = ((a.count as f64 * loops).round_ties_even() as i32).max(1);
        let total = ((frames as f64 / fps / DT).ceil() as i32).max(1);
        let mut last = -1;
        for i in 0..total {
            let idx = ((i as f64 * DT * fps) as i32).min(frames - 1) % a.count;
            self.forced = idx;
            if idx != last {
                ev(self, idx);
            }
            slide(self, (i + 1) as f64 / total as f64);
            last = idx;
            self.tick()?;
        }
        for _ in 0..(hold / DT) as i32 {
            self.tick()?;
        }
        self.forced = -1;
        Some(())
    }
    fn play(&mut self, name: &str, loops: f64, ev: Act, speed: f64) -> Option<()> {
        self.play_all(name, loops, ev, 0.0, &mut |_, _| (), speed)
    }
    fn wait(&mut self, sec: f64) -> Option<()> {
        for _ in 0..(sec / DT) as i32 {
            self.tick()?;
        }
        Some(())
    }
    fn kick(&mut self, power: f64) {
        let k = self.k;
        for n in self.free() {
            let gy = self.gy(n);
            let x = self.ics[n].x;
            if self.ics[n].cool > 0.0 || (gy - self.ay).abs() >= 9.0 * k || (x - self.ax).abs() >= self.length / 2.0 * k + 4.0 * k {
                continue;
            }
            let sp = (self.vx * self.vx + self.vy * self.vy).sqrt().max(1.0);
            let (ux, uy, side) = (self.vx / sp, self.vy / sp, if gy >= self.ay { 1.0 } else { -1.0 });
            let (r1, r2) = (self.next(), self.next());
            let i = &mut self.ics[n];
            i.vx = (ux * power * 0.8 + r1 * 60.0 - 30.0) * k;
            i.vy = (uy * power * 0.5 + side * power * 0.45) * k;
            i.vz = (80.0 + r2 * 60.0) * k;
            i.cool = 0.5;
            let (x, y) = (i.x, i.y - self.size * 0.2);
            self.star(x, y);
        }
    }
    fn herd(&mut self, c: P) {
        let (k, r) = (self.k, self.size * 2.3);
        for n in self.free() {
            let (dx, dy) = (self.ics[n].x - self.ax, (self.gy(n) - self.ay) * 1.2);
            let d = (dx * dx + dy * dy).sqrt();
            let i = &mut self.ics[n];
            let to = c - i.at();
            let len = to.len();
            if d >= r || len < self.size * 0.3 {
                continue;
            }
            let to = to / len;
            let a = 2600.0 * k * (1.0 - d / r) * DT;
            i.vx += to.x * a;
            i.vy += to.y * a;
            let (sp, cap) = ((i.vx * i.vx + i.vy * i.vy).sqrt(), 260.0 * k);
            if sp > cap {
                i.vx *= cap / sp;
                i.vy *= cap / sp;
            }
        }
    }
    /// Schleudert das Symbol so, dass es bis über den Rand gleitet.
    fn throw(&mut self, n: usize, dir: f64, hop: f64, spread: f64) {
        let speed = FRICTION * (self.exit_distance(self.ics[n].at(), dir) + self.size * 0.8) * 1.18;
        let v = speed * (1.0 + self.next() * 0.1);
        let r = self.next();
        let k = self.k;
        let i = &mut self.ics[n];
        i.vx = dir * v;
        i.vy = (r * 2.0 - 1.0) * spread * v;
        i.vz = hop * k;
        i.hold = 0.0;
        i.tries += 1;
    }
    fn drop(&mut self, at: P) {
        if let Some(n) = self.carry.take() {
            self.wobble = 0.0;
            let i = &mut self.ics[n];
            i.carried = false;
            (i.x, i.y, i.z) = (at.x, at.y, 0.0);
            i.stop();
            self.dust_at(n);
        }
    }

    // ---------------------------------------------------------------- Effekte

    fn fx(&mut self, kind: &'static str, life: f64, p: P) -> &mut Fx {
        self.effects.push(Fx { kind, t: self.t, life, p, v: m::v(0.0, 0.0), vz: 0.0, text: "", dir: 1 });
        self.effects.last_mut().unwrap()
    }
    fn star(&mut self, x: f64, y: f64) {
        self.fx("star", 0.3, m::p(x, y));
    }
    /// Stern an der getroffenen Seite.
    fn hit(&mut self, n: usize, dir: f64) {
        let i = &self.ics[n];
        let (x, y) = (i.x - dir * self.size * 0.4, i.y);
        self.star(x, y);
    }
    fn dust_at(&mut self, n: usize) {
        let p = self.ground(n);
        self.fx("dust", 0.4, p);
    }
    fn say(&mut self, text: &'static str, x: f64, y: f64, life: f64) {
        self.fx("text", life, m::p(x, y)).text = text;
    }
    fn dirt(&mut self, x: f64, y: f64, dir: f64, n: i32) {
        let k = self.k;
        for _ in 0..n {
            let (a, b, c, d) = (self.next(), self.next(), self.next(), self.random.next_below(3));
            let f = self.fx("dirt", 1.1, m::p(x, y));
            f.v = m::v(dir * (60.0 + a * 110.0) * k, (b * 50.0 - 25.0) * k);
            f.vz = (70.0 + c * 80.0) * k;
            f.dir = d;
        }
    }
    fn nearest(&self, l: &[usize], p: P) -> usize {
        *l.iter().min_by(|a, b| (self.ground(**a) - p).len2().total_cmp(&(self.ground(**b) - p).len2())).unwrap()
    }
    fn middle(&self, l: &[usize]) -> P {
        let n = l.len().max(1) as f64;
        m::p(l.iter().map(|i| self.ics[*i].x).sum::<f64>() / n, l.iter().map(|i| self.ics[*i].y).sum::<f64>() / n)
    }

    // ---------------------------------------------------------------- Katze

    fn cat(&mut self) -> Option<()> {
        let (k, size) = (self.k, self.size);
        let mid = self.primary.center();
        let key = |i: &Ico| (!self.primary.contains(i.start), (i.start - mid).len2());
        let first = (0..self.ics.len()).min_by(|a, b| key(&self.ics[*a]).partial_cmp(&key(&self.ics[*b])).unwrap())?;
        let at = self.ics[first].at();
        let d = if at.x - self.screen_of(at).x > 44.0 * k { 1.0 } else { -1.0 };
        let stance = m::p(at.x - d * 34.0 * k, self.gy(first) + 3.0 * k);
        let entry = self.outside(stance);
        (self.ax, self.ay, self.face) = (entry.x, entry.y, d);
        let mut near = stance - m::v(d * 3.0 * size, 0.0);
        if !self.on_screen(near, 0.0) {
            near = stance;
        }
        self.walk(near, "run", 190.0)?;
        self.walk_to(stance, "stalk", 34.0, d)?;
        self.play("wiggle", 2.0, &mut nothing, 1.0)?;
        let x0 = self.ax;
        let mut land = |s: &mut PetRaid, f: i32| {
            if f != 3 {
                return;
            }
            s.ics[first].hold = 0.5;
            let c = s.ics[first].at();
            s.star(c.x, c.y - size * 0.2);
            let (x, y) = (s.ax + d * 6.0 * k, s.ay - 36.0 * k);
            s.say("!", x, y, 0.9);
            for n in s.free() {
                let v = s.ics[n].at() - c;
                let (dd, r) = (v.len(), size * 2.4);
                if n == first || dd < 0.1 || dd > r {
                    continue;
                }
                let v = v / dd * (90.0 * k * (1.2 - dd / r));
                let i = &mut s.ics[n];
                i.vx += v.x;
                i.vy += v.y;
                i.vz = (70.0 + 50.0 * (1.0 - dd / r)) * k;
            }
        };
        self.play_all("pounce", 1.0, &mut land, 0.55, &mut |s, u| s.ax = x0 + d * 15.0 * k * Fly::smooth((u * 1.7).min(1.0)), 1.0)?;
        self.ics[first].hold = 0.0;
        self.preview = self.t + 0.25;
        self.swat(first, d, 1.5)?;
        let (mut round, mut teased) = (0, false);
        while self.any() && self.t < CAP - 6.0 {
            round += 1;
            let free = self.free();
            if round % 6 == 0 && free.len() > 4 {
                // quer durch die Symbole
                let mut l: Vec<(i32, usize)> = free.iter().map(|n| (self.random.next(), *n)).collect();
                l.sort_by_key(|x| x.0);
                let stops: Vec<P> = l.iter().take(4).map(|x| self.ground(x.1) + m::v((self.random.next_f64() - 0.5) * size, 2.0 * k)).collect();
                for s in stops {
                    self.go(s, "run", 230.0, 190.0, None, 0.0)?;
                }
                continue;
            }
            let here = self.me();
            let next = self.nearest(&free, here);
            if self.ics[next].tries >= 3 {
                self.dust_at(next);
                self.vanish(next);
                continue;
            }
            let dir = self.exit_dir(self.ics[next].at());
            let spot = |s: &PetRaid| s.ground(next) + m::v(-dir * 19.0 * k, 3.0 * k);
            let stand = spot(self);
            let far = (stand - here).len() > 3.0 * size;
            self.walk_to(stand, if far { "run" } else { "walk" }, if far { 200.0 } else { 80.0 }, dir)?;
            if !self.ics[next].alive || self.ics[next].carried {
                continue;
            }
            if !teased && self.exit_distance(self.ics[next].at(), dir) < 2.6 * size {
                // erst vorsichtig anstupsen, dann herunter damit
                teased = true;
                let mut nudge = |s: &mut PetRaid, f: i32| {
                    if f == 2 {
                        s.ics[next].vx = dir * 40.0 * k;
                        s.hit(next, dir);
                    }
                };
                self.play("swat", 1.0, &mut nudge, 1.2)?;
                self.play("sit", 1.0, &mut nothing, 1.4)?;
                self.walk_to(spot(self), "walk", 50.0, dir)?;
            }
            self.swat(next, dir, 1.7)?;
        }
        self.play("sit", 1.0, &mut nothing, 1.0)?;
        self.walk(self.outside(self.me()), "run", 200.0)
    }
    /// Ein Hieb, und das Symbol fliegt.
    fn swat(&mut self, n: usize, dir: f64, speed: f64) -> Option<()> {
        let mut hit = |s: &mut PetRaid, f: i32| {
            if f == 2 && s.ics[n].alive {
                s.throw(n, dir, 60.0, 0.08);
                s.hit(n, dir);
            }
        };
        self.play("swat", 1.0, &mut hit, speed)
    }

    // ---------------------------------------------------------------- Mops

    fn pug(&mut self) -> Option<()> {
        let (k, size, home) = (self.k, self.size, self.primary);
        let mut mine: Vec<usize> = (0..self.ics.len()).filter(|i| home.contains(self.ics[*i].start)).collect();
        if mine.is_empty() {
            mine = (0..self.ics.len()).collect();
        }
        let right = mine.iter().map(|i| self.ics[*i].x).reduce(f64::max)?;
        let bx = (right + 5.0 * size).min(home.right() - 3.0 * size).max(home.x + 3.0 * size);
        let b = m::p(bx, home.bottom() - 1.2 * size);
        self.bed = Some(b);
        let mdx = self.sheet.anims[self.sheet.of("carry")].mouth[0].0 - self.sheet.px;
        // das nächste Symbol in den Korb tragen
        let c0 = *mine.iter().min_by(|x, y| (self.ics[**x].at() - b).len2().total_cmp(&(self.ics[**y].at() - b).len2()))?;
        let entry = self.outside(self.ground(c0));
        (self.ax, self.ay) = (entry.x, entry.y);
        self.face = if self.ics[c0].x >= self.ax { 1.0 } else { -1.0 };
        self.fetch(c0, mdx)?;
        self.walk_to(b + m::v(12.0 * k, 3.0 * k), "carry", 80.0, -1.0)?;
        let dropped = self.carry;
        self.drop(b - m::v(0.0, size * 0.3));
        if let Some(n) = dropped {
            self.ics[n].sink = 1.4;
        }
        let (x, y) = (self.ax, self.ay - 30.0 * k);
        self.say("?", x, y, 0.9);
        self.play("sit", 1.0, &mut nothing, 1.5)?;
        let mut round = 0;
        while self.any() && self.t < CAP - 8.0 {
            round += 1;
            let here = self.me();
            let free = self.free();
            let seed = self.nearest(&free, here);
            let s = self.ics[seed].at();
            let group: Vec<usize> = free.iter().copied().filter(|i| (self.ics[*i].y - s.y).abs() < size * 2.6 && (self.ics[*i].x - s.x).abs() < size * 4.0).collect();
            let mid = self.middle(&group);
            let gc = mid + m::v(0.0, size * 0.5);
            if free.len() <= 4 && group.len() == free.len() || self.ics[seed].tries >= 3 {
                // die letzten: platt liegen
                let off = (self.sheet.anims[self.sheet.of("sploot")].paw[0].0 - self.sheet.px) * k;
                self.walk(m::p(gc.x - self.face * off, gc.y + 3.0 * k), "walk", 70.0)?;
                let mut under: Vec<usize> = self.free().into_iter().filter(|i| (self.ics[*i].x - gc.x).abs() < size * 1.6 && (self.gy(*i) - gc.y).abs() < size * 1.2).collect();
                if under.is_empty() {
                    under = vec![seed];
                }
                let mut flat = |s: &mut PetRaid, f: i32| {
                    if f == 0 {
                        for n in &under {
                            s.ics[*n].sink = 0.8;
                            s.dust_at(*n);
                        }
                        let p = m::p(s.ax + 8.0 * k, s.ay - 16.0 * k);
                        s.fx("zzz", 2.6, p);
                    }
                };
                self.play("sploot", 1.0, &mut flat, 1.0)?;
                self.play("sploot", 1.0, &mut nothing, 1.0)?;
                continue;
            }
            if round % 4 == 0 && free.len() > 6 {
                // im Kreis herum
                for s in 0..=16 {
                    let a = std::f64::consts::PI * 0.5 + s as f64 * std::f64::consts::TAU * 1.2 / 16.0;
                    self.go(gc + m::v(size * 3.2 * a.cos(), size * 2.0 * a.sin()), "run", 190.0, 170.0, None, 0.0)?;
                }
                continue;
            }
            // Nieser von der Rückseite der Gruppe zum näheren Rand
            let spot = |s: &PetRaid, dir: f64| {
                let back = group.iter().map(|i| s.ics[*i].x * dir).reduce(f64::min).unwrap() * dir;
                m::p(back - dir * (mdx + 9.0) * k, gc.y + 2.0 * k)
            };
            let mut dir = self.exit_dir(mid);
            let mut stand = spot(self, dir);
            if !self.on_screen(stand, -size * 0.3) {
                dir = -dir;
                stand = spot(self, dir);
            }
            let far = (stand - here).len() > 3.0 * size;
            self.walk_to(stand, if far { "run" } else { "walk" }, if far { 180.0 } else { 70.0 }, dir)?;
            self.play("sniff", 1.0, &mut nothing, 1.3)?;
            if round == 1 {
                self.preview = self.t + 0.3;
            }
            let mut sneeze = |s: &mut PetRaid, f: i32| {
                if f == 2 {
                    s.sneeze(dir);
                }
            };
            self.play_all("idle", 1.0, &mut sneeze, 0.25, &mut |_, _| (), 1.0)?;
        }
        // in den Korb und schlafen
        self.walk_to(b + m::v(2.0 * k, 4.0 * k), "run", 170.0, -1.0)?;
        self.sleep_from = self.t;
        let p = m::p(self.ax + 6.0 * k, self.ay - 16.0 * k);
        self.fx("zzz", 60.0, p);
        self.play("sploot", 1.0, &mut nothing, 1.0)
    }
    fn fetch(&mut self, n: usize, mdx: f64) -> Option<()> {
        let f = if self.ics[n].x >= self.ax { 1.0 } else { -1.0 };
        let stand = self.ground(n) + m::v(-f * (mdx + 4.0) * self.k, 2.0 * self.k);
        let far = (stand - self.me()).len() > 3.0 * self.size;
        let (name, speed) = match (far, self.kind == Shepherd) {
            (true, true) => ("run", 260.0),
            (true, false) => ("run", 180.0),
            (false, true) => ("trot", 90.0),
            (false, false) => ("walk", 70.0),
        };
        self.walk_to(stand, name, speed, f)?;
        if self.kind == Pug {
            self.play("sniff", 1.0, &mut nothing, 1.0)?;
        }
        if self.ics[n].alive && !self.ics[n].carried {
            self.ics[n].carried = true;
            self.ics[n].stop();
            self.carry = Some(n);
        }
        Some(())
    }
    fn sneeze(&mut self, dir: f64) {
        let (k, size) = (self.k, self.size);
        let p = self.mouth();
        self.fx("puff", 0.6, p).dir = dir as i32;
        let (x, y) = (self.ax, self.ay - 30.0 * k);
        self.say(crate::word("sneeze"), x, y, 0.9);
        for n in self.free() {
            let along = (self.ics[n].x - self.ax) * dir;
            if along < -2.0 * k || along > size * 9.0 || (self.gy(n) - self.ay).abs() > size * 2.8 {
                continue;
            }
            let hop = 110.0 + self.next() * 60.0;
            self.throw(n, dir, hop, 0.12);
        }
        self.ax -= dir * 3.0 * k;
    }

    // ---------------------------------------------------------------- Schäferhund

    fn shepherd(&mut self) -> Option<()> {
        if self.ics.is_empty() {
            return Some(());
        }
        use std::f64::consts::{PI, TAU};
        let (k, size) = (self.k, self.size);
        let mdx = self.sheet.anims[self.sheet.of("carry")].mouth[0].0 - self.sheet.px;
        let (mut first, mut shaken) = (true, false);
        for _ in 0..40 {
            if !self.any() || self.t >= CAP - 8.0 {
                break;
            }
            let here = self.me();
            let groups = self.clusters();
            let near = |g: &Vec<usize>| g.iter().map(|i| (self.ground(*i) - here).len2()).fold(f64::INFINITY, f64::min);
            let group = if first {
                groups.iter().min_by_key(|g| (!self.primary.contains(self.ics[g[0]].at()), std::cmp::Reverse(g.len())))
            } else {
                groups.iter().min_by(|a, b| near(a).total_cmp(&near(b)))
            }?
            .clone();
            let before = self.free().len();
            let mid = self.middle(&group);
            let s = self.screen_of(mid);
            let mut inner = s.grow(-2.6 * size, -2.2 * size);
            if inner.is_empty() {
                inner = s;
            }
            let c = m::p(mid.x.min(inner.right()).max(inner.x), mid.y.min(inner.bottom()).max(inner.y));
            let n = group.len();
            let pile_r = 0.62 * size * (n as f64).sqrt() + 0.6 * size;
            let reach = |f: &dyn Fn(P) -> f64| group.iter().map(|i| f(self.ics[*i].at())).fold(0.0, f64::max);
            let rx0 = reach(&|p| (p.x - c.x).abs()) + 2.4 * size;
            let ry0 = reach(&|p| (p.y - c.y).abs()) + 2.0 * size;
            let path = s.grow(-size * 0.45, -size * 0.45);
            let lift = self.sheet.g * k * 0.6;
            let inside = |p: P| m::p(p.x.min(path.right()).max(path.x), p.y.min(path.bottom()).max(path.y + lift));
            let p0 = inside(c + m::v(0.0, size * 0.5 + ry0));
            let mut bark = |s: &mut PetRaid, f: i32| {
                if f == 1 {
                    s.bark();
                }
            };
            if first {
                let e = self.outside(p0);
                (self.ax, self.ay) = (e.x, e.y);
                self.face = if p0.x >= self.ax { 1.0 } else { -1.0 };
                self.walk(p0, "run", 240.0)?;
                self.play("bark", 3.0, &mut bark, 1.0)?;
            } else {
                self.walk(p0, "run", 270.0)?;
                if n >= 3 {
                    self.play("bark", 1.0, &mut bark, 1.0)?;
                }
            }
            if n >= 3 {
                // Runden um die Symbole, enger werdend
                if first {
                    self.preview = self.t + 1.2;
                }
                let (laps, end) = (if n >= 6 { 1.6 } else { 1.2 }, pile_r + 1.4 * size);
                let pts = ((laps * TAU * (rx0 + ry0 + 2.0 * end) / 4.0 / (0.8 * size)) as i32).clamp(14, 54);
                for i in 1..=pts {
                    let q = i as f64 / pts as f64;
                    let a = PI / 2.0 + q * TAU * laps;
                    let (rx, ry) = (rx0 + (end - rx0) * q, ry0 + (end - ry0) * q);
                    self.go(inside(c + m::v(rx * a.cos(), size * 0.5 + ry * a.sin())), "run", 300.0, 0.0, Some(c), 0.0)?;
                }
                self.wait(0.25)?;
            }
            first = false;
            // Ausreißer dieser Gruppe holen
            for _ in 0..n + 3 {
                let me = self.me();
                let stray = group.iter().copied().filter(|i| self.ics[*i].free() && (self.ics[*i].at() - c).len() > pile_r * 1.3).min_by(|a, b| (self.ics[*a].at() - me).len2().total_cmp(&(self.ics[*b].at() - me).len2()));
                let Some(stray) = stray else { break };
                self.fetch(stray, mdx)?;
                if self.carry.is_none() {
                    continue;
                }
                if !shaken {
                    shaken = true;
                    let mut sway = |s: &mut PetRaid, f: i32| s.wobble = [-3.0, 3.0, -3.0, 3.0, -2.0, 0.0].get(f as usize).map_or(s.wobble, |w| w * k);
                    self.play("shake", 2.0, &mut sway, 1.0)?;
                    self.wobble = 0.0;
                }
                let mut d = self.me() - c;
                if d.len() < 1.0 {
                    d = m::v(1.0, 0.0);
                }
                let d = d.norm();
                self.walk(inside(c + d * (pile_r + size * 0.9) + m::v(0.0, size * 0.5)), "carry", 120.0)?;
                self.drop(c + d * (pile_r * 0.9));
            }
            // neben dem Haufen buddeln, Erde fliegt auf den Haufen
            let mut side = if self.ax < c.x { -1.0 } else { 1.0 };
            let beside = |side: f64| m::p(c.x + side * (pile_r + 24.0 * k), c.y + size * 0.5 + 2.0 * k);
            if !path.contains(beside(side)) {
                side = -side;
            }
            self.walk_to(inside(beside(side)), "trot", 110.0, side)?;
            let me = self.me();
            let mut pile: Vec<usize> = self
                .free()
                .into_iter()
                .filter(|i| {
                    let d = (self.ics[*i].at() - c).len();
                    group.contains(i) && d <= pile_r * 2.2 || d <= pile_r * 1.6
                })
                .collect();
            pile.sort_by(|a, b| (self.ics[*b].at() - me).len().total_cmp(&(self.ics[*a].at() - me).len()));
            if pile.is_empty() {
                continue;
            }
            let loops = match n {
                0..=2 => 2.0,
                3..=5 => 3.0,
                _ => 4.0,
            };
            let dig = &self.sheet.anims[self.sheet.of("dig")];
            let span = dig.count as f64 * loops / dig.fps;
            self.mounds.push(Mound { c: c + m::v(0.0, size * 0.55), from: self.t, to: self.t + span + 0.4, width: (pile_r * 2.0 + size) / k });
            let per = ((pile.len() as f64 / (loops * 2.0)).ceil() as usize).max(1);
            let mut next = 0;
            let mut shovel = |s: &mut PetRaid, f: i32| {
                if f != 0 && f != 3 {
                    return;
                }
                let paw = s.anchor(false, s.frame_now());
                let (y, dir) = (s.ay - 2.0 * k, -s.face);
                s.dirt(paw.x, y, dir, 7);
                for _ in 0..per {
                    let Some(i) = pile.get(next) else { break };
                    if s.ics[*i].alive {
                        s.ics[*i].sink = 1.1;
                    }
                    next += 1;
                }
            };
            self.play("dig", loops, &mut shovel, 1.0)?;
            for i in &pile {
                let i = &mut self.ics[*i];
                if i.alive && i.sink <= 0.0 {
                    i.sink = 1.1;
                }
            }
            self.wait(0.4)?;
            if self.free().len() >= before {
                // nichts geschafft: an Ort und Stelle einbuddeln
                for i in group {
                    if self.ics[i].free() {
                        self.ics[i].sink = 1.1;
                        self.dust_at(i);
                    }
                }
            }
        }
        self.play("lie", 2.0, &mut nothing, 1.0)?;
        self.walk(self.outside(self.me()), "run", 240.0)
    }
    /// Freie Symbole in Gruppen: benachbart und auf demselben Bildschirm.
    fn clusters(&self) -> Vec<Vec<usize>> {
        let mut left = self.free();
        let link = 3.6 * self.size;
        let mut all = Vec::new();
        while !left.is_empty() {
            let mut g = vec![left.remove(0)];
            let screen = self.screen_of(self.ics[g[0]].at());
            let mut i = 0;
            while i < g.len() {
                let a = self.ics[g[i]].at();
                for j in (0..left.len()).rev() {
                    let o = self.ics[left[j]].at();
                    if (o.x - a.x).abs() <= link && (o.y - a.y).abs() <= link && self.screen_of(o) == screen {
                        g.push(left.remove(j));
                    }
                }
                i += 1;
            }
            all.push(g);
        }
        all
    }
    fn bark(&mut self) {
        let p = self.mouth();
        self.say(crate::word("woof"), p.x + self.face * 8.0 * self.k, p.y - 12.0 * self.k, 0.8);
        let face = self.face as i32;
        self.fx("lines", 0.4, p).dir = face;
        for n in self.free() {
            self.ics[n].jit = 0.45;
        }
    }

    // ---------------------------------------------------------------- Zeichnen

    fn current(&self, time: f64) -> Option<Pose> {
        let i = time / DT;
        if i < 0.0 {
            return None;
        }
        if let Some(p) = self.poses.get(i as usize) {
            return Some(*p);
        }
        let last = self.poses.last().filter(|_| time >= self.sleep_from && self.bed.is_some())?;
        // der Mops schläft im Korb weiter
        let anim = self.sheet.of("sploot");
        let a = &self.sheet.anims[anim];
        Some(Pose { anim, frame: (time * a.fps * 0.6) as i32 % a.count, ..*last })
    }
    fn in_bed(&self, dc: &Dc, b: P, front: bool) {
        let k = self.k;
        dc.push_transform(Mat::new(k, 0.0, 0.0, k, (b.x - BED.0 as f64 / 2.0 * k).round(), (b.y - BED.1 as f64 * 0.62 * k).round()));
        draw_bed(dc, front);
        dc.pop();
    }
    fn dot(&self, dc: &Dc, b: &Brush, x: f64, y: f64, w: f64) {
        let k = self.k;
        dc.draw_rectangle(Some(b), None, m::r((x / k).round() * k, (y / k).round() * k, w * k, k));
    }
    fn draw_fx(&self, dc: &Dc, f: &Fx, age: f64) {
        let (k, p, u) = (self.k, f.p, age / f.life);
        match f.kind {
            "star" => {
                let b = Soft::fade(&STAR, 1.0 - u);
                let r = 1 + (4.0 * u) as i32;
                for i in -r..=r {
                    self.dot(dc, &b, p.x + i as f64 * k, p.y, 1.0);
                    self.dot(dc, &b, p.x, p.y + i as f64 * k, 1.0);
                }
                self.dot(dc, &Soft::fade(&WHITE, 1.0 - u), p.x, p.y, 1.0);
            }
            "dust" => {
                let b = Soft::fade(&DUST, 0.7 * (1.0 - u));
                let r = (1.5 + 3.0 * u) * k;
                for s in [-1.0, 1.0] {
                    dc.draw_ellipse(Some(&b), None, m::p(p.x + s * (3.0 + 7.0 * u) * k, p.y - k), r, r * 0.7);
                }
            }
            "puff" => {
                let b = Soft::fade(&PUFF, 0.8 * (1.0 - u));
                for i in 0..4 {
                    let n = i as f64;
                    let r = (1.5 + 2.6 * u + n * 0.4) * k;
                    let at = m::p(p.x + f.dir as f64 * (2.0 + 10.0 * u) * k + (n - 1.5) * 2.2 * k, p.y - k + (i % 2) as f64 * 2.0 * k - 3.0 * u * k);
                    dc.draw_ellipse(Some(&b), None, at, r, r);
                }
            }
            "dirt" => {
                let z = (f.vz * age - 0.5 * 380.0 * k * age * age).max(0.0);
                let q = p + f.v * age.min(f.vz / (380.0 * k) * 2.0);
                self.dot(dc, &Soft::fade(&DIRT[f.dir as usize], (2.5 * (1.0 - u)).min(1.0)), q.x, q.y - z, 1.0);
            }
            "text" => {
                let a = (3.0 * (1.0 - u)).min(1.0);
                let w = (f.text.chars().count() * 4 - 1) as f64;
                let (ink, white) = (Soft::fade(&INK, a), Soft::fade(&WHITE, a));
                let x0 = ((p.x - w * k / 2.0) / k).round() * k;
                let y0 = ((p.y - 10.0 * k - 6.0 * u * k) / k).round() * k;
                dc.draw_rectangle(Some(&ink), None, m::r(x0 - 3.0 * k, y0 - 3.0 * k, (w + 5.0) * k, 11.0 * k));
                dc.draw_rectangle(Some(&white), None, m::r(x0 - 2.0 * k, y0 - 2.0 * k, (w + 3.0) * k, 9.0 * k));
                for i in 0..3 {
                    self.dot(dc, &white, x0 + k, y0 + (7 + i) as f64 * k, (3 - i) as f64);
                }
                pixel_text(dc, f.text, m::p(x0, y0), k, &ink);
            }
            "zzz" => {
                for i in 0..3 {
                    let uu = (age / 1.6 + i as f64 / 3.0) % 1.0;
                    let at = m::p(((p.x + 6.0 * uu * k + i as f64 * k) / k).round() * k, ((p.y - 14.0 * uu * k) / k).round() * k);
                    pixel_text(dc, "Z", at, k, &Soft::fade(&ZED, 1.0 - uu));
                }
            }
            _ => {
                let b = Soft::fade(&WHITE, 0.85 * (1.0 - u));
                for i in -1..=1 {
                    for s in 0..3 {
                        let s = s as f64;
                        self.dot(dc, &b, p.x + f.dir as f64 * (4.0 + s + 4.0 * u) * k, p.y + i as f64 * (3.0 + s * 0.6) * k, 1.0);
                    }
                }
            }
        }
    }
}

static SHADOW: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#40000000"));
static STAR: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#FFF0A0"));
static WHITE: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#FFFFFF"));
static INK: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#1E1E28"));
static DUST: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#D2D6E0"));
static PUFF: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#F0F4FA"));
static ZED: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#E6ECFF"));
static DIRT: LazyLock<[Brush; 3]> = LazyLock::new(|| ["#7B5230", "#5E3E22", "#9A6C40"].map(Brush::hex));

impl Attack for PetRaid {
    fn blasts(&self) -> Vec<(P, f64)> {
        self.blasts.clone()
    }
    fn last_impact(&self) -> f64 {
        self.last_impact
    }
    fn end(&self) -> f64 {
        self.end
    }
    fn explodes(&self) -> bool {
        false
    }
    fn reach(&self) -> f64 {
        self.size * 0.4
    }
    fn draws_moved_icons(&self) -> bool {
        true
    }
    fn move_(&self, start: P, t: f64) -> Option<P> {
        self.sample(start, t).map(|s| m::p(s.x, s.y))
    }
    fn look(&self, start: P, t: f64) -> (f64, f64) {
        self.sample(start, t).map_or((1.0, 1.0), |s| (s.sy, s.a))
    }
    fn above(&self, start: P, t: f64) -> bool {
        self.sample(start, t).is_some_and(|s| s.above)
    }
    /// Unter den Symbolen: Schatten, Hundekorb.
    fn draw(&self, dc: &Dc, t: f64) {
        if let Some(b) = self.bed {
            self.in_bed(dc, b, false);
        }
        if let Some(p) = self.current(t) {
            dc.draw_ellipse(Some(&SHADOW), None, m::p(p.x, p.y + self.k), self.length * 0.46 * self.k, 2.2 * self.k);
        }
    }
    /// Über den Symbolen: Erdhügel, Tier, vorderer Korbrand, Effekte.
    fn draw_above(&self, dc: &Dc, t: f64) {
        let k = self.k;
        for d in &self.mounds {
            let fade = 1.0 - ((t - (self.end + 0.2)) / 0.6).clamp(0.0, 1.0);
            if t < d.from || fade <= 0.0 {
                continue;
            }
            let grow = ((t - d.from) / (d.to - d.from)).clamp(0.0, 1.0);
            let stage = (grow * (STAGES - 1) as f64).round() as i32;
            let (w, h) = (MOUND.0 as f64, MOUND.1 as f64);
            let s = (d.width / w).round_ties_even().max(1.0) * k;
            dc.push_opacity(fade);
            dc.push_transform(Mat::new(s, 0.0, 0.0, s, (d.c.x - w / 2.0 * s).round(), (d.c.y - (h - 1.0) * s).round()));
            dc.draw_image(&cut(EXTRAS, [stage * MOUND.0, BED.1, MOUND.0, MOUND.1]), m::r(0.0, 0.0, w, h));
            dc.pop();
            dc.pop();
        }
        if let Some(p) = self.current(t) {
            let s = self.sheet;
            let left = if p.face > 0.0 { p.x - s.px * k } else { p.x - (s.w as f64 - s.px) * k };
            dc.push_transform(Mat::new(k, 0.0, 0.0, k, left.round(), (p.y - s.g * k).round()));
            s.frame(dc, p.anim, p.frame, p.face < 0.0);
            dc.pop();
        }
        if let Some(b) = self.bed.filter(|_| t < self.sleep_from) {
            self.in_bed(dc, b, true);
        }
        for f in &self.effects {
            let age = t - f.t;
            if (0.0..=f.life).contains(&age) {
                self.draw_fx(dc, f, age);
            }
        }
    }
}
