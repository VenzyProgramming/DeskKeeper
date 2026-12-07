use super::*;

pub static PLANES_LIGHTNING_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::both(
        "M50,0 C49.4,0.5 48.3,1 47.5,1.3 L44.9,2.4 L42.4,3.1 L39,3.5 L34.7,4 L30.5,4.5 L25.4,5.1 L22.2,6.4 L23.2,9.4 L22.4,10.3 L19.5,10.7 L4.2,11.6 L1.6,12 L-29.7,11.7 L-34,12.6 L-41.5,8.6 L-41.5,4.2 L-35.5,3.6 L-35.5,0 Z",
    )
});
pub static PLANES_LIGHTNING_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M2.4,11.8 L-14.1,34.2 L-24,34.2 L-29.7,11.7 Z"));
pub static PLANES_LIGHTNING_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-31,11.8 L-34.1,13.8 L-40.9,23.3 L-45.9,23.3 L-50,7.2 L-50,6.2 L-40.5,4.6 Z"));
pub static PLANES_LIGHTNING_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-24,8.6 L-34.6,14.3 L-45,14.3 L-41.5,8.4 Z"));
pub static PLANES_LIGHTNING_INTAKES: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M22.4,6.6 L23,9.2 L21.8,9.7 C21.4,8.6 21,7.6 20.4,7 Z"));
pub static PLANES_LIGHTNING_NOZZLE: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-35.5,3.5 L-38.8,2.8 L-40.4,1.9 L-40.4,0 L-35.5,0 Z"));
pub static PLANES_LIGHTNING_CANOPY: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M37.6,0 C37,1.5 35.6,2.5 33.4,2.9 L30,3.2 L25,3.2 L22.6,2.7 C21.4,1.8 20.8,0.9 20.6,0 Z"));
pub static PLANES_LIGHTNING_GLINT: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M35.6,-1.4 C34,-2.2 31,-2.5 28,-2.5"));
pub static PLANES_LIGHTNING_SEAMS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        "M0.8,13.4 L-13.4,32.8 M0.8,-13.4 L-13.4,-32.8 M-26.6,12.2 L-21.6,32.6 M-26.6,-12.2 L-21.6,-32.6 M-6,1.6 L-24,1.6 L-24,5.6 L-6,5.6 L-6,1.6 M-6,-1.6 L-24,-1.6 L-24,-5.6 L-6,-5.6 L-6,-1.6 M20,1.1 L-30,1.1 M20,-1.1 L-30,-1.1 M42.4,3.1 L25.4,5.1 M42.4,-3.1 L25.4,-5.1 M19.5,10.7 L19.5,7.2 L23,5.8 M19.5,-10.7 L19.5,-7.2 L23,-5.8 M-29.7,11.7 L-36,8 L-41.5,8.4 M-29.7,-11.7 L-36,-8 L-41.5,-8.4 M-36,3.6 L-36,8 M-36,-3.6 L-36,-8 M-40.9,23.3 L-37,15 M-40.9,-23.3 L-37,-15 M-35.5,3.5 L-35.5,0 M-35.5,-3.5 L-35.5,-0",
    )
});
pub static PLANES_LIGHTNING_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#646C73"));
pub static PLANES_LIGHTNING_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5A6168"));
pub static PLANES_LIGHTNING_GOLD: LazyLock<Brush> = LazyLock::new(|| Fly::b("#7A6A3C"));
pub static PLANES_LIGHTNING_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2A2E32"));
pub static PLANES_LIGHTNING_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3A4045", 0.35));
pub static PLANES_LIGHTNING_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#525A60", 0.22));
pub static PLANES_LIGHTNING_SHINE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#B8A874", 0.35));
pub static PLANES_FELON_BODY: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M50,0 C42,1.4 33,3.6 27.8,4.4 L20,4.9 L11.2,12.6 L-0.3,15.8 L-9.1,15 L-27.5,15 L-36.1,11.3 L-38.1,10.4 L-38.2,10.1 L-38.4,4.1 L-38.7,3.4 L-50,0 Z"));
pub static PLANES_FELON_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-0.3,15.8 L-22.8,35.6 L-27.4,35.6 L-29.9,32.1 L-32.2,19.1 L-27.5,15 L-9.1,14 Z"));
pub static PLANES_FELON_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-27.8,15 L-39.8,25.5 L-44,24.3 L-46.1,12.6 L-36,11.3 Z"));
pub static PLANES_FELON_BOOM: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-19.3,12.4 L-26.4,14.1 L-46.1,12.6 L-36.1,11.3 L-19.9,11.4 Z"));
pub static PLANES_FELON_NOZZLES: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-38.4,4.1 L-38.2,10.1 L-40,9.8 L-43,9 L-43.2,5.6 L-40.2,4.5 Z"));
pub static PLANES_FELON_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-23.4,12.7 L-32.5,16.9 L-35.7,16.9 L-38.6,12.9 L-32.8,12.4 L-29.6,12.4 Z"));
pub static PLANES_FELON_LEVCON: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M20,4.9 L11.2,12.6 L8.2,13.4 L12.6,5.9 L19.8,5 Z"));
pub static PLANES_FELON_CANOPY: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M37.5,0 L34.9,2.4 L28.9,2.8 L25.7,2.7 L21.1,0 Z"));
pub static PLANES_FELON_GLASS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M37.1,0 L34.5,2.2 L29.8,2.6 L31,0 Z M30.5,0 L29.1,2.6 L25.5,2.6 L24.7,0 Z"));
pub static PLANES_FELON_CAMO: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M26,-4.6 L12,-11.6 L5,-13.6 L11,-6 Z M14,6 L2,14.2 L-6,14.6 L4,7 Z M-4,-16.6 L-14,-27 L-19.5,-31 L-12,-17.4 Z M-6,17 L-16,28 L-22,33.6 L-25,31 L-14,20 Z M-26,-21 L-29.4,-30 L-27.6,-33 L-24,-24 Z M-10,-3 L-28,-2 L-32,2 L-14,2 Z M-31,13 L-39,20.6 L-43,23.2 L-44.6,15 Z M-30,-13.4 L-38,-20 L-42,-14 Z M2,-8 L-8,-12.4 L-16,-12.4 L-6,-7 Z M-18,6 L-26,9.6 L-34,9.8 L-24,5.6 Z",
    )
});
pub static PLANES_FELON_SEAMS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        "M19.8,5 L12.6,5.9 L8.2,13.4 M19.8,-5 L12.6,-5.9 L8.2,-13.4 M-0.3,15.8 L-8.4,15.8 L-9.1,15 L-27.5,15 M-0.3,-15.8 L-8.4,-15.8 L-9.1,-15 L-27.5,-15 M-18.8,32 L-21.9,32 L-3.5,15.8 M-18.8,-32 L-21.9,-32 L-3.5,-15.8 M-31.2,25 L-26.6,25 M-31.2,-25 L-26.6,-25 M-29.9,32.1 L-27.9,32.1 L-26.6,25 L-28.3,15.7 M-29.9,-32.1 L-27.9,-32.1 L-26.6,-25 L-28.3,-15.7 M-22.8,9.1 L-28.9,9.7 L-36.1,10.2 M-22.8,-9.1 L-28.9,-9.7 L-36.1,-10.2 M-23,4.4 L-28.8,4.1 L-35.3,3.8 L-38.4,4.1 M-23,-4.4 L-28.8,-4.1 L-35.3,-3.8 L-38.4,-4.1 M-29.2,3.5 L-35.4,3.2 L-38.7,3.4 M-29.2,-3.5 L-35.4,-3.2 L-38.7,-3.4 M-43.2,5.6 L-43,9 M-43.2,-5.6 L-43,-9 M-40.3,4.5 L-40,9.8 M-40.3,-4.5 L-40,-9.8 M-35.1,12.6 L-46.1,12.6 M-35.1,-12.6 L-46.1,-12.6 M-19.3,12.4 L-21.3,12.7 L-22.8,12.5 L-23,12 L-19.9,11.4 M-19.3,-12.4 L-21.3,-12.7 L-22.8,-12.5 L-23,-12 L-19.9,-11.4 M-23,12 L-24,11.7 L-25.5,11.4 M-23,-12 L-24,-11.7 L-25.5,-11.4",
    )
});
pub static PLANES_FELON_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#9AA6AE"));
pub static PLANES_FELON_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8B979F"));
pub static PLANES_FELON_PATCH: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6F7D88"));
pub static PLANES_FELON_GOLD: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8A7A48"));
pub static PLANES_FELON_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2B3034"));
pub static PLANES_FELON_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#56616A", 0.35));
pub static PLANES_FELON_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#7C8890", 0.22));
pub static PLANES_SPIRIT_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M20,0 L-12.5,50 L-13.4,50 L-18.4,42.6 L-8.6,25.7 L-17.4,12.9 L-14.4,8 L-17.2,4.2 L-20,0 Z"));
pub static PLANES_SPIRIT_HUMP: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M17.5,0 C15.5,2.4 11,4 7,4.3 L-9,4.4 L-17.2,4.2 L-20,0 Z"));
pub static PLANES_SPIRIT_INTAKES: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M8,4.4 L6.4,7 L8,9.6 L6,10 L4.8,7.2 L5.4,4.2 Z"));
pub static PLANES_SPIRIT_CHEEKS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M9.6,4.2 C9,6.4 9,8.6 9.8,10.4 L6,10.6 L4.4,7.2 L5.2,4.2 Z"));
pub static PLANES_SPIRIT_EXHAUST: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-9,4.4 L-16.4,4.6 L-14.4,8 L-16.6,11.6 L-9,11 Z"));
pub static PLANES_SPIRIT_GLASS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M15.6,0.3 L14.6,2.2 L13.6,2.2 L14.4,0.3 Z M13.4,0.3 L12.6,2.4 L11.8,2.4 L12.4,0.3 Z"));
pub static PLANES_SPIRIT_MARKS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        "M-10.4,47.6 L-15.9,42.6 L-6.1,25.7 L-14.6,13.4 M-10.4,-47.6 L-15.9,-42.6 L-6.1,-25.7 L-14.6,-13.4 M14.6,3.6 L-8.6,40.6 M14.6,-3.6 L-8.6,-40.6 M-9,4.4 L-9,11 M-9,-4.4 L-9,-11 M6,4.2 L-9,4.4 M6,-4.2 L-9,-4.4",
    )
});
pub static PLANES_SPIRIT_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#4B5664"));
pub static PLANES_SPIRIT_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#434D5A"));
pub static PLANES_SPIRIT_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1A1E23"));
pub static PLANES_SPIRIT_TILES: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6C7682"));
pub static PLANES_SPIRIT_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2C333B", 0.25));
pub static PLANES_SPIRIT_MARK: LazyLock<Pen> = LazyLock::new(|| Fly::p("#8C96A0", 0.22));
pub static PLANES_SPIRIT_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3A424C", 0.2));
pub static PLANES_BOMB_GREY: LazyLock<Brush> = LazyLock::new(|| Fly::b("#7C848A"));
pub static PLANES_BOMB_OLIVE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5B6550"));
pub static PLANES_SEEKER2: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B9C7D2"));
impl Planes {
    pub fn f35(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut bay: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_LIGHTNING_WING, &*PLANES_LIGHTNING_TAIL, &*PLANES_LIGHTNING_BODY]);
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_LIGHTNING_SHADE), Some(&*PLANES_LIGHTNING_EDGE), &*PLANES_LIGHTNING_TAIL);
        dc.draw_geometry(Some(&*PLANES_LIGHTNING_SHADE), Some(&*PLANES_LIGHTNING_EDGE), &*PLANES_LIGHTNING_WING);
        dc.draw_geometry(Some(&*PLANES_LIGHTNING_TOP), Some(&*PLANES_LIGHTNING_EDGE), &*PLANES_LIGHTNING_BODY);
        dc.draw_geometry(Some(&*PLANES_LIGHTNING_DARK), Some(&*PLANES_LIGHTNING_EDGE), &*PLANES_LIGHTNING_NOZZLE);
        for i in 0..7 {
            let mut y: f64 = -3.0 + (i as f64);

            dc.draw_line(&*PLANES_LIGHTNING_SEAM, m::p(-38.6, y), m::p(-40.2, y * 0.75));
        }
        dc.draw_geometry(Some(&*PLANES_LIGHTNING_DARK), None, &*PLANES_LIGHTNING_INTAKES);
        dc.draw_geometry(None, Some(&*PLANES_LIGHTNING_SEAM), &*PLANES_LIGHTNING_SEAMS);
        dc.draw_geometry(Some(&*PLANES_LIGHTNING_SHADE), Some(&*PLANES_LIGHTNING_EDGE), &*PLANES_LIGHTNING_FINS);
        dc.draw_geometry(Some(&*PLANES_LIGHTNING_GOLD), Some(&*PLANES_LIGHTNING_EDGE), &*PLANES_LIGHTNING_CANOPY);
        dc.draw_geometry(None, Some(&*PLANES_LIGHTNING_SHINE), &*PLANES_LIGHTNING_GLINT);
        Soft::draw(dc, &*PLANES_HOG_RED, m::p(-18.0, -34.2), 1.0, 1.0, 1.0, 64);
        Soft::draw(dc, &*PLANES_HOG_GREEN, m::p(-18.0, 34.2), 1.0, 1.0, 1.0, 64);
        dc.pop();
    }
    pub fn su57(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut bay: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_FELON_WING, &*PLANES_FELON_TAIL, &*PLANES_FELON_BODY]);
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_FELON_SHADE), Some(&*PLANES_FELON_EDGE), &*PLANES_FELON_TAIL);
        dc.draw_geometry(Some(&*PLANES_FELON_SHADE), Some(&*PLANES_FELON_EDGE), &*PLANES_FELON_WING);
        dc.draw_geometry(Some(&*PLANES_FELON_TOP), Some(&*PLANES_FELON_EDGE), &*PLANES_FELON_BODY);
        dc.draw_geometry(Some(&*PLANES_FELON_DARK), Some(&*PLANES_FELON_EDGE), &*PLANES_FELON_NOZZLES);
        dc.draw_geometry(Some(&*PLANES_FELON_SHADE), Some(&*PLANES_FELON_EDGE), &*PLANES_FELON_LEVCON);
        dc.push_clip(&*PLANES_FELON_SKIN);
        dc.draw_geometry(Some(&*PLANES_FELON_PATCH), None, &*PLANES_FELON_CAMO);
        dc.pop();
        dc.draw_geometry(Some(&*PLANES_FELON_TOP), Some(&*PLANES_FELON_EDGE), &*PLANES_FELON_BOOM);
        dc.draw_geometry(None, Some(&*PLANES_FELON_SEAM), &*PLANES_FELON_SEAMS);
        dc.draw_rectangle(None, Some(&*PLANES_FELON_SEAM), m::r(-42.7, -1.1, 4.3, 2.2));
        dc.draw_geometry(Some(&*PLANES_FELON_SHADE), Some(&*PLANES_FELON_EDGE), &*PLANES_FELON_FINS);
        dc.draw_geometry(Some(&*PLANES_FELON_DARK), Some(&*PLANES_FELON_EDGE), &*PLANES_FELON_CANOPY);
        dc.draw_geometry(Some(&*PLANES_FELON_GOLD), None, &*PLANES_FELON_GLASS);
        dc.draw_ellipse(Some(&*PLANES_FELON_DARK), Some(&*PLANES_FELON_EDGE), m::p(37.8, 0.8), 1.9, 0.7);
        for mut s in vec![-1.0, 1.0] {
            Art::star(dc, m::p(-15.0, 24.0 * s), 1.8, 0.0);
        }
        Soft::draw(dc, &*PLANES_HOG_RED, m::p(-25.0, -35.6), 1.0, 1.0, 1.0, 64);
        Soft::draw(dc, &*PLANES_HOG_GREEN, m::p(-25.0, 35.6), 1.0, 1.0, 1.0, 64);
        dc.pop();
    }
    pub fn b2(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_SPIRIT_WING]);
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_SPIRIT_SHADE), Some(&*PLANES_SPIRIT_EDGE), &*PLANES_SPIRIT_WING);
        dc.draw_geometry(Some(&*PLANES_SPIRIT_TOP), Some(&*PLANES_SPIRIT_EDGE), &*PLANES_SPIRIT_HUMP);
        dc.draw_geometry(Some(&*PLANES_SPIRIT_TILES), Some(&*PLANES_SPIRIT_SEAM), &*PLANES_SPIRIT_EXHAUST);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_line(&*PLANES_SPIRIT_SEAM, m::p(-9.0, 7.6 * s), m::p(-14.4, 8.0 * s));
        }
        dc.draw_geometry(Some(&*PLANES_SPIRIT_TOP), Some(&*PLANES_SPIRIT_EDGE), &*PLANES_SPIRIT_CHEEKS);
        dc.draw_geometry(Some(&*PLANES_SPIRIT_DARK), None, &*PLANES_SPIRIT_INTAKES);
        dc.draw_geometry(None, Some(&*PLANES_SPIRIT_MARK), &*PLANES_SPIRIT_MARKS);
        dc.draw_geometry(Some(&*PLANES_SPIRIT_DARK), Some(&*PLANES_SPIRIT_EDGE), &*PLANES_SPIRIT_GLASS);
        if (t % 1.5) < 0.08 {
            Soft::draw(dc, &*PLANES_HOG_RED, m::p(-13.0, -50.0), 0.8, 0.8, 1.0, 64);
            Soft::draw(dc, &*PLANES_HOG_GREEN, m::p(-13.0, 50.0), 0.8, 0.8, 1.0, 64);
        }
        dc.pop();
    }
    pub fn sdb(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64) {
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_BOMB_GREY), Some(&*PLANES_BOMB_EDGE), &Fly::both("M-1,0.4 L-3.4,5.5 L-4.2,5.5 L-2.6,0.4 Z"));
        dc.draw_rounded_rectangle(Some(&*PLANES_BOMB_GREY), Some(&*PLANES_BOMB_EDGE), m::r(-9.0, -0.9, 18.0, 1.8), 0.9, 0.9);
        dc.draw_geometry(Some(&*PLANES_BOMB_GREY), Some(&*PLANES_BOMB_EDGE), &Fly::both("M-8,0.8 L-9.6,2.6 L-10.2,2.6 L-9.2,0.8 Z"));
        dc.draw_ellipse(Some(&*PLANES_SEEKER2), None, m::p(8.4, 0.0), 0.6, 0.6);
        dc.pop();
    }
    pub fn jdam(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64) {
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_rounded_rectangle(Some(&*PLANES_BOMB_OLIVE), Some(&*PLANES_BOMB_EDGE), m::r(-9.0, -1.6, 18.0, 3.2), 1.6, 1.6);
        dc.draw_rectangle(Some(&*PLANES_BOMB_GREY), Some(&*PLANES_BOMB_EDGE), m::r(-9.5, -1.4, 4.5, 2.8));
        dc.draw_geometry(Some(&*PLANES_BOMB_GREY), Some(&*PLANES_BOMB_EDGE), &Fly::both("M-7,1.4 L-9.8,3.8 L-10.6,3.8 L-9,1.4 Z"));
        dc.draw_geometry(Some(&*PLANES_BOMB_GREY), Some(&*PLANES_BOMB_EDGE), &Fly::both("M1,1.5 L-3,2.4 L-4,1.5 Z"));
        dc.pop();
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct StealthRaid {
    pub kind: StealthRaidKind,
    pub passes: Vec<StealthRaidPass>,
    pub weapons: Vec<StealthRaidWeapon>,
    pub span: f64,
    pub u: f64,
    pub speed: f64,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
}

impl StealthRaid {
    pub fn new(mut kind: StealthRaidKind, mut area: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.kind = kind;
        let mut meters: f64 = (if kind == StealthRaidKind::F35 { 10.7 } else { 14.1 });

        this.span = Scale::per_meter(icon_size) * meters;
        this.u = this.span / (if kind == StealthRaidKind::F35 { 68.0 } else { 70.0 });
        this.speed = m::max(this.span * 7.0, area.w / 2.4);
        this.reach = icon_size * 0.5;
        let mut capacity: i32 = (if kind == StealthRaidKind::F35 { 8 } else { 6 });

        let mut open: Vec<P> = targets.order_by(|p: P| p.x);

        let mut groups: Vec<Vec<P>> = Vec::new();

        while (open.len() as i32) > 0 {
            let mut seed: P = open[0];

            let mut g: Vec<P> = open.order_by(|p: P| (p - seed).len2()).take_(capacity).where_(|p: P| (p - seed).len() < icon_size * 6.0);

            groups.push(g.clone());
            open.remove_all_(|a_: P| g.contains(&a_));
        }
        let mut diag: f64 = m::sqrt(area.w * area.w + area.h * area.h);

        let mut t: f64 = 0.4;

        let mut blasts: Vec<(P, f64)> = Vec::new();

        for i in 0..(groups.len() as i32) {
            let mut g: Vec<P> = groups[(i) as usize].clone();

            let mut c: P = m::p(g.average_by(|p: P| p.x), g.average_by(|p: P| p.y));

            let mut angle: f64 = (if i % 2 == 0 { 0.0 } else { m::PI }) + ((i % 3 - 1) as f64) * 0.35;

            let mut dir: V = m::v(m::cos(angle), m::sin(angle));

            let mut half: f64 = diag * 0.6 + this.span * 2.0;

            let mut from: P = c - dir * half;

            let mut length: f64 = 2.0 * half / this.speed;

            let mut lead: f64 = this.span * 2.4;

            let mut release: f64 = t + (half - lead) / this.speed;

            this.passes.push(StealthRaidPass {
                start: t,
                end: t + length,
                from: from,
                dir: dir,
                length: length,
                release: release,
            });
            for k in 0..(g.len() as i32) {
                let mut fire: f64 = release + (k as f64) * 0.07;

                let mut at: P = from + dir * ((fire - t) * this.speed);

                let mut side: V = m::v(-dir.y, dir.x) * ((if k % 2 == 0 { 1.0 } else { -1.0 }) * this.span * 0.08);

                let mut flight: f64 = (if kind == StealthRaidKind::F35 { 1.25 } else { 0.9 });

                this.weapons.push(StealthRaidWeapon {
                    from: at + side,
                    to: g[(k) as usize],
                    fire: fire,
                    impact: fire + flight,
                });
                blasts.push((g[(k) as usize], fire + flight));
            }
            t += m::max(length * 0.42, 1.2);
        }
        this.blasts = blasts.clone();
        this.blast_sizes = Some(blasts.select(|_| (if kind == StealthRaidKind::F35 { 0.85 } else { 1.0 })));
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 2.0 });
        this.end = m::max(
            this.last_impact + 0.3,
            (if (this.passes.len() as i32) > 0 { this.passes.max_by(|p: StealthRaidPass| p.end) } else { 2.0 }),
        );
        this
    }
}

impl Attack for StealthRaid {
    fn blasts(&self) -> Vec<(P, f64)> {
        self.blasts.clone()
    }
    fn blast_sizes(&self) -> Option<Vec<f64>> {
        self.blast_sizes.clone()
    }
    fn last_impact(&self) -> f64 {
        self.last_impact
    }
    fn end(&self) -> f64 {
        self.end
    }
    fn explodes(&self) -> bool {
        true
    }
    fn reach(&self) -> f64 {
        self.reach
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        for mut w in self.weapons.iter().cloned() {
            if t < w.fire || t >= w.impact {
                continue;
            }
            let mut k: f64 = Fly::smooth((t - w.fire) / (w.impact - w.fire));

            let mut mid: P = w.from + (w.to - w.from) * 0.5 + m::v(0.0, -self.span * 0.15);

            let mut p: P = Fly::bez(w.from, mid, w.to, k);

            let mut q: P = Fly::bez(w.from, mid, w.to, m::max(0.0, k - 0.02));

            let mut heading: f64 = m::atan2(p.y - q.y, p.x - q.x);

            if self.kind == StealthRaidKind::F35 {
                Planes::sdb(dc, p, heading, self.u * 0.9);
            } else {
                Planes::rocket(dc, q, p, self.u * 1.4, t);
                Planes::maverick(dc, p, heading, self.u * 0.9);
            }
        }
        for mut pass in self.passes.iter().cloned() {
            if t < pass.start || t > pass.end {
                continue;
            }
            let mut at: P = pass.from + pass.dir * ((t - pass.start) * self.speed);

            let mut heading: f64 = m::atan2(pass.dir.y, pass.dir.x);

            let mut bay: f64 = Fly::smooth((t - (pass.release - 0.6)) / 0.3) * (1.0 - Fly::smooth((t - (pass.release + 0.7)) / 0.3));

            if self.kind == StealthRaidKind::F35 {
                Planes::f35(dc, at, heading, self.u, 0.45, t, bay);
            } else {
                Planes::su57(dc, at, heading, self.u, 0.45, t, bay);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum StealthRaidKind {
    #[default]
    F35,
    Su57,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StealthRaidPass {
    pub start: f64,
    pub end: f64,
    pub from: P,
    pub dir: V,
    pub length: f64,
    pub release: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StealthRaidWeapon {
    pub from: P,
    pub to: P,
    pub fire: f64,
    pub impact: f64,
}

#[derive(Clone, Default, PartialEq)]
pub struct SpiritRaid {
    pub passes: Vec<SpiritRaidPass>,
    pub bombs: Vec<SpiritRaidBomb>,
    pub area: R,
    pub span: f64,
    pub u: f64,
    pub speed: f64,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
}

impl SpiritRaid {
    pub fn new(mut area: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.area = area;
        this.span = Scale::per_meter(icon_size) * 52.4;
        this.u = this.span / 100.0;
        this.speed = m::max(area.w / 4.6, this.span * 1.4);
        this.reach = icon_size * 0.7;
        let mut bands: Vec<Vec<P>> = targets.order_by(|p: P| p.y).select(|p: P| vec![p]);

        let mut merged: bool = true;

        while merged && (bands.len() as i32) > 1 {
            merged = false;
            let mut best: i32 = -1;

            let mut gap: f64 = f64::MAX;

            {
                let mut i: i32 = 0;
                while i + 1 < (bands.len() as i32) {
                    let mut g: f64 = bands[(i + 1) as usize].min_by(|p: P| p.y) - bands[(i) as usize].max_by(|p: P| p.y);

                    if g < gap {
                        gap = g;
                        best = i;
                    }
                    i += 1;
                }
            }
            if gap < icon_size * 2.5 || (bands.len() as i32) > 3 {
                {
                    let v_ = bands[(best + 1) as usize].clone();
                    bands[(best) as usize].extend(v_)
                };
                bands.remove((best + 1) as usize);
                merged = true;
            }
        }
        let mut t: f64 = 0.4;
        let mut fall: f64 = 1.7;
        let mut lead: f64 = this.speed * fall * 0.55;

        let mut blasts: Vec<(P, f64)> = Vec::new();

        for i in 0..(bands.len() as i32) {
            let mut dir: i32 = (if i % 2 == 0 { 1 } else { -1 });

            let mut y: f64 = bands[(i) as usize].average_by(|p: P| p.y);

            let mut x0: f64 = (if dir > 0 { area.x - this.span } else { area.right() + this.span });

            let mut length: f64 = (area.w + 2.0 * this.span) / this.speed;

            let mut pass: SpiritRaidPass = SpiritRaidPass {
                start: t,
                end: t + length,
                y: y,
                dir: dir,
            };

            this.passes.push(pass);
            for mut target in bands[(i) as usize].order_by(|p: P| p.x * (dir as f64)) {
                let mut x_drop: f64 = target.x - (dir as f64) * lead;

                let mut drop: f64 = t + m::abs(x_drop - x0) / this.speed;

                let mut from: P = m::p(x_drop, y);

                this.bombs.push(SpiritRaidBomb {
                    from: from,
                    to: target,
                    drop: drop,
                    impact: drop + fall,
                });
                blasts.push((target, drop + fall));
            }
            t += length * 0.75 + 0.4;
        }
        this.blasts = blasts.clone();
        this.blast_sizes = Some(blasts.select(|_| 1.35));
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 2.0 });
        this.end = m::max(this.last_impact + 0.3, t);
        this
    }
}

impl Attack for SpiritRaid {
    fn blasts(&self) -> Vec<(P, f64)> {
        self.blasts.clone()
    }
    fn blast_sizes(&self) -> Option<Vec<f64>> {
        self.blast_sizes.clone()
    }
    fn last_impact(&self) -> f64 {
        self.last_impact
    }
    fn end(&self) -> f64 {
        self.end
    }
    fn explodes(&self) -> bool {
        true
    }
    fn reach(&self) -> f64 {
        self.reach
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        for mut b in self.bombs.iter().cloned() {
            if t < b.drop || t >= b.impact {
                continue;
            }
            let mut k: f64 = (t - b.drop) / (b.impact - b.drop);

            let mut p: P = b.from + (b.to - b.from) * (k * k * 0.4 + k * 0.6);

            let mut d: V = b.to - b.from;

            Planes::jdam(dc, p, m::atan2(d.y, d.x), self.u * (1.4 - 0.6 * k));
        }
        for mut pass in self.passes.iter().cloned() {
            if t < pass.start || t > pass.end {
                continue;
            }
            let mut x0: f64 = (if pass.dir > 0 { self.area.x - self.span } else { self.area.right() + self.span });

            let mut at: P = m::p(x0 + (pass.dir as f64) * (t - pass.start) * self.speed, pass.y);

            Planes::b2(dc, at, (if pass.dir > 0 { 0.0 } else { m::PI }), self.u, 1.2, t);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SpiritRaidPass {
    pub start: f64,
    pub end: f64,
    pub y: f64,
    pub dir: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SpiritRaidBomb {
    pub from: P,
    pub to: P,
    pub drop: f64,
    pub impact: f64,
}

pub static VACUUMRAID_SHELL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E9ECEF"));
pub static VACUUMRAID_SHELL_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C9CED3"));
pub static VACUUMRAID_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2C3136"));
pub static VACUUMRAID_BUMPER: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3A3F45"));
pub static VACUUMRAID_LIDAR: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1E2226"));
pub static VACUUMRAID_BRUSH_ARM: LazyLock<Brush> = LazyLock::new(|| Fly::b("#4C88D8"));
pub static VACUUMRAID_DOCK_BODY: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3338"));
pub static VACUUMRAID_CONTACT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B9C0C6"));
pub static VACUUMRAID_LED: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E040FF80"));
pub static VACUUMRAID_SUCTION: LazyLock<Brush> = LazyLock::new(|| Art::glow("#704CC2FF"));
pub static VACUUMRAID_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#1E2226", 0.04));
pub static VACUUMRAID_BRISTLE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2A2E33", 0.035));
#[derive(Clone, Default)]
pub struct VacuumRaid {
    pub keys: Vec<(f64, P, f64)>,
    pub sucked: HashMap<P, (f64, f64)>,
    pub suck_times: Vec<f64>,
    pub dock: P,
    pub radius: f64,
    pub blasts: Vec<(P, f64)>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
}

impl VacuumRaid {
    pub fn new(mut primary: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.radius = icon_size * 0.8;
        this.reach = icon_size * 0.4;
        this.dock = m::p(primary.right() - this.radius * 2.6, primary.bottom() - this.radius * 1.6);
        let mut speed: f64 = icon_size * 7.0;
        let mut turn_rate: f64 = 6.0;

        let mut p: P = this.dock + m::v(0.0, -this.radius * 1.4);

        let mut h: f64 = -m::PI / 2.0;
        let mut t: f64 = 0.5;

        this.keys.push((0.0, this.dock, -m::PI / 2.0));
        this.keys.push((t, p, h));
        let mut open: Vec<P> = targets.to_vec();

        let mut blasts: Vec<(P, f64)> = Vec::new();

        fn go_f(mut to: P, this: &mut VacuumRaid, speed: f64, turn_rate: f64, p: &mut P, h: &mut f64, t: &mut f64) {
            let mut d: V = to - (*p);

            if d.len() < 1.0 {
                return;
            }
            let mut head: f64 = m::atan2(d.y, d.x);
            let mut turn: f64 = m::abs(VacuumRaid::wrap(head - (*h)));

            if turn > 0.05 {
                (*t) += turn / turn_rate;
                this.keys.push(((*t), (*p), head));
            }
            (*h) = head;
            (*t) += d.len() / speed;
            this.keys.push(((*t), to, head));
            (*p) = to;
        }
        while (open.len() as i32) > 0 {
            let mut here: P = p;

            let mut next: P = open.order_by(|q: P| (q - here).len2()).first_();

            open.remove_item(&next);
            go_f(next, &mut this, speed, turn_rate, &mut p, &mut h, &mut t);
            let mut at: f64 = t;

            let mut target: P = next;

            this.sucked.insert(target, (at, 0.0));
            blasts.push((target, at));
            this.suck_times.push(at);
            t += 0.12;
            this.keys.push((t, p, h));
        }
        go_f(this.dock + m::v(0.0, -this.radius * 1.4), &mut this, speed, turn_rate, &mut p, &mut h, &mut t);
        go_f(this.dock, &mut this, speed, turn_rate, &mut p, &mut h, &mut t);
        this.blasts = blasts.clone();
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 1.0 });
        this.end = t + 0.3;
        this
    }
    pub fn wrap(mut a: f64) -> f64 {
        while a > m::PI {
            a -= m::TAU;
        }
        while a < -m::PI {
            a += m::TAU;
        }
        return a;
    }
    pub fn pose(&self, mut t: f64) -> (P, f64) {
        if t <= self.keys[0].0 {
            return (self.keys[0].1, self.keys[0].2);
        }
        for i in 1..(self.keys.len() as i32) {
            if t <= self.keys[(i) as usize].0 {
                let mut k: f64 = Fly::smooth((t - self.keys[(i - 1) as usize].0) / m::max(1e-6, self.keys[(i) as usize].0 - self.keys[(i - 1) as usize].0));

                return (
                    self.keys[(i - 1) as usize].1 + (self.keys[(i) as usize].1 - self.keys[(i - 1) as usize].1) * k,
                    Fly::turn(self.keys[(i - 1) as usize].2, self.keys[(i) as usize].2, k),
                );
            }
        }
        return (self.keys[self.keys.len() - 1].1, self.keys[self.keys.len() - 1].2);
    }
}

impl Attack for VacuumRaid {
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
        self.reach
    }
    fn draws_moved_icons(&self) -> bool {
        true
    }
    fn move_(&self, mut start: P, mut t: f64) -> Option<P> {
        let Some(mut s) = self.sucked.get(&start).cloned() else {
            return None;
        };
        if t < s.0 - 0.35 {
            return None;
        }

        let mut k: f64 = Fly::smooth((t - (s.0 - 0.35)) / 0.35);

        return Some(start + (self.pose(m::min(t, s.0)).0 - start) * k);
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        dc.push_transform(Fly::frame(self.dock, 0.0, self.radius));
        dc.draw_rounded_rectangle(Some(&*VACUUMRAID_DOCK_BODY), Some(&*VACUUMRAID_EDGE), m::r(-0.9, 0.2, 1.8, 0.7), 0.2, 0.2);
        dc.draw_rectangle(Some(&*VACUUMRAID_CONTACT), None, m::r(-0.5, 0.12, 0.25, 0.1));
        dc.draw_rectangle(Some(&*VACUUMRAID_CONTACT), None, m::r(0.25, 0.12, 0.25, 0.1));
        Soft::draw(dc, &*VACUUMRAID_LED, m::p(0.0, 0.55), 0.12, 0.12, (if (t % 1.4) < 0.7 { 1.0 } else { 0.4 }), 64);
        dc.pop();
        if t > self.end + 0.3 {
            return;
        }
        let (mut p, mut h) = self.pose(t);
        let mut full: i32 = self.suck_times.count_(|x: f64| x <= t);

        let mut sucking: bool = self.suck_times.any_(|x: f64| t > x - 0.35 && t < x + 0.12);

        if sucking {
            Soft::draw(dc, &*VACUUMRAID_SUCTION, p, self.radius * 1.25, self.radius * 1.25, 0.8, 64);
        }
        dc.push_transform(Mat::shift(self.radius * 0.08, self.radius * 0.12));
        dc.draw_ellipse(Some(&*FLY_SHADOW), None, p, self.radius, self.radius);
        dc.pop();
        dc.push_transform(Fly::frame(p, h, self.radius));
        for mut s in vec![-1.0, 1.0] {
            let mut c: P = m::p(0.62, 0.62 * s);

            for b in 0..3 {
                let mut a: f64 = t * 14.0 * s + (b as f64) * m::TAU / 3.0;

                dc.draw_line(&*VACUUMRAID_BRISTLE, c, c + m::v(m::cos(a), m::sin(a)) * 0.36);
            }
            dc.draw_ellipse(Some(&*VACUUMRAID_BRUSH_ARM), None, c, 0.07, 0.07);
        }
        dc.draw_ellipse(Some(&*VACUUMRAID_SHELL), Some(&*VACUUMRAID_EDGE), m::p(0.0, 0.0), 1.0, 1.0);
        dc.draw_geometry(Some(&*VACUUMRAID_BUMPER), None, &Fly::g("M0.98,-0.2 A1,1 0 0 1 0.98,0.2 L0.88,0.18 A0.9,0.9 0 0 0 0.88,-0.18 Z M0.2,-0.98 A1,1 0 0 1 0.98,-0.2 L0.88,-0.18 A0.9,0.9 0 0 0 0.18,-0.88 Z M0.98,0.2 A1,1 0 0 1 0.2,0.98 L0.18,0.88 A0.9,0.9 0 0 0 0.88,0.18 Z"));
        dc.draw_ellipse(Some(&*VACUUMRAID_SHELL_SHADE), None, m::p(-0.05, 0.0), 0.72, 0.72);
        dc.draw_ellipse(Some(&*VACUUMRAID_TOP), None, m::p(-0.05, 0.0), 0.62, 0.62);
        let mut fill: f64 = m::min(1.0, (full as f64) / m::max(1.0, ((self.blasts.len() as i32) as f64)));

        dc.draw_line(&Pen::new(&*VACUUMRAID_BRUSH_ARM, 0.07, true, false), m::p(-0.45, -0.3), m::p(-0.45, -0.3 + 0.6 * fill));
        dc.draw_ellipse(Some(&*VACUUMRAID_LIDAR), Some(&*VACUUMRAID_EDGE), m::p(0.25, 0.0), 0.2, 0.2);
        dc.draw_ellipse(Some(&*VACUUMRAID_SHELL_SHADE), None, m::p(0.25, 0.0), 0.08, 0.08);
        Soft::draw(dc, &*VACUUMRAID_LED, m::p(-0.2, 0.25), 0.07, 0.07, 1.0, 64);
        dc.pop();
    }
}

pub const GRAVITYRAID_COAST: f64 = 0.25;
pub static GRAVITYRAID_PULSE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#604CC2FF"));
pub static GRAVITYRAID_SLAM: LazyLock<Brush> = LazyLock::new(|| Art::glow("#80FFFFFF"));
pub static GRAVITYRAID_STREAK: LazyLock<Pen> = LazyLock::new(|| Fly::p("#50FFFFFF", 2.0));
#[derive(Clone, Default)]
pub struct GravityRaid {
    pub fallers: HashMap<P, GravityRaidFaller>,
    pub screens: Vec<R>,
    pub icon_size: f64,
    pub back: f64,
    pub blasts: Vec<(P, f64)>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
}

impl GravityRaid {
    pub fn new(mut area: R, mut targets: &[P], mut icon_size: f64, mut screens: Option<&[R]>) -> Self {
        let mut this = Self::default();
        this.icon_size = icon_size;
        this.screens = (if screens.is_some_and(|l_| !l_.is_empty()) { screens.unwrap().to_vec() } else { vec![area] });
        this.reach = icon_size * 0.4;
        let mut rnd: Random = Random::new(981);

        this.back = 2.6;
        let mut blasts: Vec<(P, f64)> = Vec::new();

        for mut p in targets.iter().cloned() {
            let mut screen: R = this.screens.first_orby(|r: R| r.contains(p));

            if screen.is_empty() {
                screen = area;
            }
            let mut lift: f64 = icon_size * (0.6 + 0.9 * rnd.next_f64());
            let mut drift: f64 = (rnd.next_f64() - 0.5) * icon_size * 1.2;
            let mut phase: f64 = rnd.next_f64() * m::TAU;

            let mut b: f64 = this.back + 0.9 * m::clamp((p.y - screen.y) / m::max(1.0, screen.h), 0.0, 1.0) + rnd.next_f64() * 0.35;

            let mut g: f64 = screen.h * 1.5;

            let mut y0: f64 = p.y - lift * (b - 0.3) - lift * GRAVITYRAID_COAST;

            let mut fall_to: f64 = screen.bottom() + icon_size * 1.2;

            let mut exit: f64 = b + m::sqrt(2.0 * m::max(1.0, fall_to - y0) / g);

            this.fallers.insert(
                p,
                GravityRaidFaller {
                    start: p,
                    lift: lift,
                    drift: drift,
                    phase: phase,
                    back: b,
                    g: g,
                    exit: exit,
                },
            );
            blasts.push((p, exit));
        }
        this.blasts = blasts.clone();
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 1.0 });
        this.end = this.last_impact + 0.3;
        this
    }
}

impl Attack for GravityRaid {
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
        self.reach
    }
    fn draws_moved_icons(&self) -> bool {
        true
    }
    fn move_(&self, mut start: P, mut t: f64) -> Option<P> {
        let Some(mut f) = self.fallers.get(&start).cloned() else {
            return None;
        };
        if t < 0.3 {
            return None;
        }

        let mut up: f64 = m::min(t, f.back) - 0.3;

        let mut floating: V = m::v(
            f.drift * up / f.back + m::sin(t * 1.7 + f.phase) * self.icon_size * 0.08,
            -f.lift * up + m::cos(t * 1.3 + f.phase) * self.icon_size * 0.05,
        );

        if t <= f.back {
            return Some(start + floating);
        }
        let mut fall: f64 = t - f.back;

        let mut coast: f64 = GRAVITYRAID_COAST * (1.0 - m::exp(-fall / GRAVITYRAID_COAST));

        return Some(start + floating + m::v(f.drift * 0.2 * fall, -f.lift * coast + 0.5 * f.g * fall * fall));
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        for mut screen in self.screens.iter().cloned() {
            let mut c: P = m::p(screen.x + screen.w / 2.0, screen.y + screen.h / 2.0);

            let mut a: f64 = t - 0.25;

            if a > 0.0 && a < 1.2 {
                Soft::draw(dc, &*GRAVITYRAID_PULSE, c, screen.w * 0.6 * a, screen.h * 0.6 * a, 1.0 - a / 1.2, 64);
            }
            let mut s: f64 = t - self.back;

            if s > 0.0 && s < 0.35 {
                Soft::draw(dc, &*GRAVITYRAID_SLAM, m::p(c.x, screen.y), screen.w * 0.7, screen.h * 0.4 * (1.0 - s / 0.35), 1.0 - s / 0.35, 64);
            }
        }
        for mut f in self.fallers.values_() {
            if t <= f.back + 0.1 || t >= f.exit {
                continue;
            }
            let mut p: P = self.move_(f.start, t).unwrap();

            let mut v: f64 = f.g * (t - f.back);

            let mut len: f64 = m::min(self.icon_size * 2.5, v * 0.05);

            dc.draw_line(
                &*GRAVITYRAID_STREAK,
                p + m::v(-self.icon_size * 0.25, -self.icon_size * 0.6),
                p + m::v(-self.icon_size * 0.25, -self.icon_size * 0.6 - len),
            );
            dc.draw_line(
                &*GRAVITYRAID_STREAK,
                p + m::v(self.icon_size * 0.25, -self.icon_size * 0.6),
                p + m::v(self.icon_size * 0.25, -self.icon_size * 0.6 - len),
            );
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct GravityRaidFaller {
    pub start: P,
    pub lift: f64,
    pub drift: f64,
    pub phase: f64,
    pub back: f64,
    pub g: f64,
    pub exit: f64,
}
