use super::*;

pub static PLANES_FLANKER_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::both(
        "M50,0 L50,0.15 C49.2,0.6 48.6,0.85 47.9,0.9 C46.9,1.3 46.6,1.5 46.1,1.64 C44.8,2 44,2.15 43.2,2.23 C41.5,2.5 40.8,2.6 40.2,2.68 L36,2.98 L31.25,3.27 C28,3.8 26.5,4.1 25.3,4.32 C22,4.8 20.6,5 19.35,5.21 C16,5.7 14.6,5.95 13.4,6.25 C12,6.6 11.2,6.8 10.4,7 C9,7.5 8.2,7.75 7.4,8.04 C6,8.6 5.2,8.9 4.5,9.08 C3.2,9.5 2.2,9.9 1.5,10.1 C0.9,10.6 0.5,11.1 0,12.1 L-1.5,10.3 L-21.6,10.3 L-22.6,8.1 L-41.6,8 L-41.6,2.8 L-42.6,1.6 L-48.8,1.5 C-49.5,1.3 -49.9,0.8 -50.2,0 Z",
    )
});
pub static PLANES_FLANKER_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M0,12.1 L-19.8,33.4 L-28.4,33.3 L-22.2,10.3 L-1.5,10.3 Z"));
pub static PLANES_FLANKER_PODS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-11.5,33.6 L-14.5,33.05 L-28.6,33.05 L-28.9,33.6 L-28.6,34.15 L-14.5,34.15 Z"));
pub static PLANES_FLANKER_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-23.2,8.04 L-37.5,22.2 L-38.4,22.3 L-42.6,19.8 L-41.4,8.6 Z"));
pub static PLANES_FLANKER_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-21.5,8.7 L-24,9.9 L-39.6,9.9 L-40.6,9.3 L-39.6,8.7 Z"));
pub static PLANES_FLANKER_HEAT: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-23,3.1 L-36.6,3 L-36.6,7.9 L-23,7.9 Z"));
pub static PLANES_FLANKER_NOZZLES: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-36.6,2.9 L-41.6,3.1 L-41.6,7.8 L-36.6,8 Z"));
pub static PLANES_FLANKER_CANOPY: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M33.6,0 C33,1.2 31.5,1.8 29,1.9 L22,1.9 C20.8,1.5 20.1,0.8 19.9,0 Z"));
pub static PLANES_FLANKER_SEAMS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M37.5,2.9 L37.5,-2.9 M-1.4,12.9 L-20.9,33.2 M-1.4,-12.9 L-20.9,-33.2 M-19.8,10.4 L-25.9,33.2 M-19.8,-10.4 L-25.9,-33.2 M12,2 L-21,2 M12,-2 L-21,-2 M-10,10.3 L-10,6 M-10,-10.3 L-10,-6 M-30,3 L-30,7.9 M-30,-3 L-30,-7.9 M-38.1,3 L-38.1,7.9 M-38.1,-3 L-38.1,-7.9 M-40,3 L-40,7.9 M-40,-3 L-40,-7.9 M27,1.9 L27,-1.9 M-6,1 L-9,1 L-9,-1 L-6,-1 Z",
    )
});
pub static PLANES_FLANKER_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#4A505E"));
pub static PLANES_FLANKER_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#444A57"));
pub static PLANES_FLANKER_HEAT_PANEL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6F8B96"));
pub static PLANES_FLANKER_RADOME: LazyLock<Brush> = LazyLock::new(|| Fly::b("#393F4D"));
pub static PLANES_FLANKER_NOZZLE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6A6C70"));
pub static PLANES_FLANKER_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2A2E36"));
pub static PLANES_FLANKER_GLASS: LazyLock<Brush> = LazyLock::new(|| Fly::b("#A9B7C0"));
pub static PLANES_FLANKER_POD: LazyLock<Brush> = LazyLock::new(|| Fly::b("#555C69"));
pub static PLANES_FLANKER_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#383D48", 0.3));
pub static PLANES_FLANKER_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#5A6170", 0.2));
pub static PLANES_REAPER_BODY: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M50,0 C50,2.8 48.6,4.6 46,5.3 C44,5.6 41,5.7 38,5.7 L4,5.6 C-8,5.4 -20,4.4 -32,3 C-37,2.4 -40,2 -41.5,1.8 L-41.5,0 Z"));
pub static PLANES_REAPER_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M2.3,5.6 L0.2,90.6 C0,91.4 -0.6,91.6 -1.3,91.6 L-3.5,91.6 C-4,91.5 -4.1,91 -4.1,90.6 L-7.4,5.6 Z"));
pub static PLANES_REAPER_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-26.3,3.4 L-28,23.2 C-28.1,23.8 -28.6,24 -29.2,24 L-34.9,24 C-35.5,24 -35.8,23.6 -35.8,23.2 L-36.7,2.8 Z"));
pub static PLANES_REAPER_SEAMS: LazyLock<Geometry> =
    LazyLock::new(|| Fly::g("M-5.4,5.6 L-3.2,88 M-5.4,-5.6 L-3.2,-88 M0.4,40 L-6,40 M0.4,-40 L-6,-40 M-33.6,3 L-34.4,23 M-33.6,-3 L-34.4,-23 M28,5.6 L28,-5.6 M-10,5.4 L-10,-5.4"));
pub static PLANES_REAPER_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B9BDC1"));
pub static PLANES_REAPER_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#AAAFB4"));
pub static PLANES_REAPER_DOME: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C9CDD1"));
pub static PLANES_REAPER_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#55595E"));
pub static PLANES_HELLFIRE_BLACK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1E1F1E"));
pub static PLANES_HELLFIRE_YELLOW: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E6C21A"));
pub static PLANES_HELLFIRE_GLASS: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3B4A5A"));
pub static PLANES_REAPER_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#7C8186", 0.5));
pub static PLANES_REAPER_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#9A9FA5", 0.35));
pub static PLANES_REAPER_BLADE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3E4246", 1.1));
pub static PLANES_PROP_BLUR: LazyLock<Brush> = LazyLock::new(|| Fly::b("#38303438"));
pub static PLANES_BIRD_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::both(
        "M47.3,0 C47,0.35 46.6,0.6 46,0.8 L44.7,1.5 L43.4,2 L42.1,2.4 L40.7,2.9 L39.4,3.2 L38.1,3.6 L36.8,3.9 L35.5,4.1 L34.2,4.4 L32.9,4.6 L31.6,4.8 L30.3,5 L29,5.2 L26.4,5.4 L23.8,5.6 L21.2,5.7 L0.4,5.8 L-0.9,6.1 L-7.5,9.5 L-9,10 L-41.3,10.5 L-42.6,9.2 L-43.9,8.6 L-44.6,8.2 L-45.2,5.7 L-46.5,1.6 L-47.9,1.3 L-49.2,0.8 L-50,0 Z",
    )
});
pub static PLANES_BIRD_NACELLE: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M-7.8,9.8 C-8,9.7 -10,9.6 -12,9.6 L-39,9.7 L-41.2,10.6 L-41.9,11.8 L-41.9,13.4 L-41.2,14.6 L-39,15.6 L-12,15.8 C-10,15.8 -8,15.7 -7.8,15.6 Z"));
pub static PLANES_BIRD_WING: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::both(
        "M-7.8,15.6 L-8.8,16.1 L-10.1,16.6 L-11.4,17 L-12.7,17.4 L-14,17.7 L-16.6,18.1 L-19.2,18.5 L-21.8,18.7 L-24.4,18.9 L-25.7,19.5 L-27,20.2 L-29.6,21.7 L-32.2,23 L-34.8,24.5 L-37.4,25.8 C-38.2,26 -38.9,26 -39.4,25.7 L-40,25.2 L-41.3,22.5 L-42.6,17.2 L-42.7,17 L-41.3,16.3 L-40,15.7 L-39.4,15.5 Z",
    )
});
pub static PLANES_BIRD_SPIKE: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-1.6,12.7 L-7.8,10 L-7.8,12.7 Z"));
pub static PLANES_BIRD_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-27,12.5 L-41,12.2 L-41.5,12.7 L-27,12.9 Z"));
pub static PLANES_BIRD_SEAMS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M30,2.4 L0,2.4 M30,-2.4 L0,-2.4 M0,5.8 L-40,6.2 M0,-5.8 L-40,-6.2 M-20,18.6 L-41.8,19.5 M-20,-18.6 L-41.8,-19.5 M-28,21 L-41.4,21.6 M-28,-21 L-41.4,-21.6 M-34,24 L-40.6,24 M-34,-24 L-40.6,-24 M-12,12.7 L-39,12.7 M-12,-12.7 L-39,-12.7 M-43.9,8.6 L-43.9,-8.6",
    )
});
pub static PLANES_BIRD_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1C1F23"));
pub static PLANES_BIRD_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#23272C"));
pub static PLANES_BIRD_NACELLE_TONE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#282C32"));
pub static PLANES_BIRD_CONE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3E434A"));
pub static PLANES_BIRD_GLASS: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3A4652"));
pub static PLANES_BIRD_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#34383F", 0.3));
pub static PLANES_BIRD_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2E3238", 0.25));
pub static PLANES_BIRD_PROBE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2A2E33", 0.3));
pub static PLANES_KH29_HULL: LazyLock<Geometry> = LazyLock::new(|| Planes::solid(&Fly::both("M49,0 C49,3.1 47.2,4.9 43.5,4.9 L-48,4.9 L-50,4.2 L-50,0 Z")));
pub static PLANES_KH29_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M38,4.9 L33,10 L27.5,10 L28,4.9 Z M-14,4.9 L-36,14.1 L-46,14.1 L-46,4.9 Z"));
pub static PLANES_KH29_FLAPS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M31,5.2 L30,10 L27.5,10 L28,5.2 Z M-40,11.6 L-41.5,14.1 L-46,14.1 L-46,11.6 Z"));
pub static PLANES_KH29_SEAMS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M44.2,4.9 L44.2,-4.9 M25,4.9 L25,-4.9 M5,4.9 L5,-4.9 M-12,4.9 L-12,-4.9 M-47.5,4.9 L-47.5,-4.9"));
pub static PLANES_KH29_RACEWAY: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M24,-3.9 L-40,-3.9 L-40,-3 L24,-3 Z"));
pub static PLANES_KH29_SKIN: LazyLock<Brush> = LazyLock::new(|| Planes::round("#5B6655", "#D2DACB", "#A5B09C", 4.9));
pub static PLANES_KH29_FIN: LazyLock<Brush> = LazyLock::new(|| Fly::b("#94A08B"));
pub static PLANES_KH29_FLAP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#7E8A76"));
pub static PLANES_KH29_GLASS: LazyLock<Brush> = LazyLock::new(|| Planes::dome("#141A20", "#A8BED0"));
pub static PLANES_KH29_RACE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B4BEAA"));
pub static PLANES_KH29_NOZZLE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#33382F"));
pub static PLANES_KH29_INK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3530"));
pub static PLANES_KH29_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#56614F", 0.55));
pub static PLANES_KH29_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#76826D", 0.35));
pub static PLANES_KH29_LEAD: LazyLock<Pen> = LazyLock::new(|| Fly::p("#DDE4D6", 0.45));
pub static PLANES_HELLFIRE_HULL: LazyLock<Geometry> = LazyLock::new(|| Planes::solid(&Fly::both("M44,0 C44,4 41.5,5.45 37,5.45 L-50,5.45 L-50,0 Z")));
pub static PLANES_HELLFIRE_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M20,5.45 L17,10.1 L11,10.1 L10,5.45 Z M-36,5.45 L-46,10.1 L-53,10.1 L-50,5.45 Z"));
pub static PLANES_HELLFIRE_SEAMS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M33,5.45 L33,-5.45 M8,5.45 L8,-5.45 M6.8,5.45 L6.8,-5.45 M-20,5.45 L-20,-5.45"));
pub static PLANES_HELLFIRE_BODY: LazyLock<Brush> = LazyLock::new(|| Planes::round("#050606", "#5A5D5A", "#2A2C2A", 5.45));
pub static PLANES_HELLFIRE_BAND: LazyLock<Brush> = LazyLock::new(|| Planes::round("#7E6A08", "#FFE45A", "#E0BE1E", 5.45));
pub static PLANES_HELLFIRE_FIN: LazyLock<Brush> = LazyLock::new(|| Fly::b("#262826"));
pub static PLANES_HELLFIRE_DOME: LazyLock<Brush> = LazyLock::new(|| Planes::dome("#18222C", "#B4C8DA"));
pub static PLANES_HELLFIRE_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3A3B3A", 0.6));
pub static PLANES_HELLFIRE_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#454845", 0.35));
pub static PLANES_HELLFIRE_LEAD: LazyLock<Pen> = LazyLock::new(|| Fly::p("#6A6E6A", 0.45));
impl Planes {
    pub fn su35(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut burner: f64) {
        Fly::shadow_of(
            dc,
            at,
            heading,
            u,
            altitude,
            &[&*PLANES_FLANKER_WING, &*PLANES_FLANKER_TAIL, &*PLANES_FLANKER_BODY, &*PLANES_FLANKER_PODS],
        );
        dc.push_transform(Fly::frame(at, heading, u));
        if burner > 0.02 {
            for mut y in vec![-5.45, 5.45] {
                Soft::draw(dc, &*PLANES_BURNER, m::p(-46.0 - 4.0 * burner, y), 6.0 * burner + 2.0, 2.4, 0.8 * burner, 64);
                Soft::draw(dc, &*PLANES_BURNER_CORE, m::p(-43.0, y), 2.0 * burner + 1.0, 1.5, burner, 64);
            }
        }
        dc.draw_geometry(Some(&*PLANES_FLANKER_SHADE), Some(&*PLANES_FLANKER_EDGE), &*PLANES_FLANKER_WING);
        dc.draw_geometry(Some(&*PLANES_FLANKER_TOP), Some(&*PLANES_FLANKER_EDGE), &*PLANES_FLANKER_BODY);
        dc.draw_geometry(Some(&*PLANES_FLANKER_HEAT_PANEL), None, &*PLANES_FLANKER_HEAT);
        dc.draw_geometry(Some(&*PLANES_FLANKER_NOZZLE), Some(&*PLANES_FLANKER_EDGE), &*PLANES_FLANKER_NOZZLES);
        dc.draw_geometry(Some(&*PLANES_FLANKER_SHADE), Some(&*PLANES_FLANKER_EDGE), &*PLANES_FLANKER_TAIL);
        dc.draw_geometry(None, Some(&*PLANES_FLANKER_SEAM), &*PLANES_FLANKER_SEAMS);
        dc.draw_geometry(Some(&*PLANES_FLANKER_TOP), Some(&*PLANES_FLANKER_EDGE), &*PLANES_FLANKER_FINS);
        dc.draw_geometry(Some(&*PLANES_FLANKER_POD), Some(&*PLANES_FLANKER_EDGE), &*PLANES_FLANKER_PODS);
        dc.push_clip(&Geometry::rect(m::r(37.5, -5.0, 14.0, 10.0)));
        dc.draw_geometry(Some(&*PLANES_FLANKER_RADOME), None, &*PLANES_FLANKER_BODY);
        dc.pop();
        dc.draw_geometry(Some(&*PLANES_FLANKER_GLASS), Some(&*PLANES_FLANKER_EDGE), &*PLANES_FLANKER_CANOPY);
        for mut s in vec![-1.0, 1.0] {
            Planes::star(dc, m::p(-22.5, s * 27.5), 2.6, Some(&*PLANES_STAR_WHITE));
            Planes::star(dc, m::p(-22.5, s * 27.5), 2.1, None);
        }
        dc.pop();
    }
    pub fn mq9(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut hellfires: i32) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_REAPER_WING, &*PLANES_REAPER_BODY, &*PLANES_REAPER_TAIL]);
        dc.push_transform(Fly::frame(at, heading, u));
        let mut stations: Vec<f64> = vec![-19.0, 19.0, -27.0, 27.0];

        for i in 0..m::min(4, hellfires) {
            let mut y: f64 = stations[(i) as usize];

            dc.draw_rounded_rectangle(Some(&*PLANES_HELLFIRE_BLACK), None, m::r(0.0, y - 0.8, 7.6, 1.6), 0.8, 0.8);
            dc.draw_rectangle(Some(&*PLANES_HELLFIRE_YELLOW), None, m::r(4.4, y - 0.8, 0.7, 1.6));
            dc.draw_ellipse(Some(&*PLANES_HELLFIRE_GLASS), None, m::p(7.4, y), 0.6, 0.65);
        }
        dc.draw_geometry(Some(&*PLANES_REAPER_SHADE), Some(&*PLANES_REAPER_EDGE), &*PLANES_REAPER_TAIL);
        dc.draw_geometry(Some(&*PLANES_REAPER_SHADE), Some(&*PLANES_REAPER_EDGE), &*PLANES_REAPER_WING);
        dc.draw_geometry(Some(&*PLANES_REAPER_TOP), Some(&*PLANES_REAPER_EDGE), &*PLANES_REAPER_BODY);
        dc.draw_geometry(None, Some(&*PLANES_REAPER_SEAM), &*PLANES_REAPER_SEAMS);
        dc.draw_ellipse(Some(&*PLANES_REAPER_DOME), Some(&*PLANES_REAPER_SEAM), m::p(39.5, 0.0), 7.5, 4.2);
        dc.draw_rectangle(Some(&*PLANES_REAPER_DARK), None, m::r(14.0, -0.35, 4.0, 0.7));
        dc.draw_ellipse(Some(&*PLANES_REAPER_DARK), None, m::p(-42.3, 0.0), 1.9, 1.5);
        dc.draw_ellipse(Some(&*PLANES_PROP_BLUR), None, m::p(-43.0, 0.0), 1.1, 13.5);
        for i in 0..3 {
            let mut a: f64 = t * 40.0 + (i as f64) * m::TAU / 3.0;

            dc.draw_line(&*PLANES_REAPER_BLADE, m::p(-43.0, 1.4 * (m::sign(m::cos(a)) as f64)), m::p(-43.0, 13.5 * m::cos(a)));
        }
        dc.pop();
    }
    pub fn sr71(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut burner: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_BIRD_BODY, &*PLANES_BIRD_WING, &*PLANES_BIRD_NACELLE]);
        dc.push_transform(Fly::frame(at, heading, u));
        for mut y in vec![-12.7, 12.7] {
            Soft::draw(dc, &*PLANES_BURNER, m::p(-47.0 - 5.0 * burner, y), 8.0 * burner + 2.0, 2.2, 0.8 * burner, 64);
            for i in 0..3 {
                Soft::draw(dc, &*PLANES_BURNER_CORE, m::p(-43.5 - (i as f64) * 3.2, y), 1.1, 0.9, 0.6 * burner, 64);
            }
        }
        dc.draw_geometry(Some(&*PLANES_BIRD_SHADE), Some(&*PLANES_BIRD_EDGE), &*PLANES_BIRD_WING);
        dc.draw_geometry(Some(&*PLANES_BIRD_TOP), Some(&*PLANES_BIRD_EDGE), &*PLANES_BIRD_BODY);
        dc.draw_geometry(Some(&*PLANES_BIRD_NACELLE_TONE), Some(&*PLANES_BIRD_EDGE), &*PLANES_BIRD_NACELLE);
        dc.draw_geometry(Some(&*PLANES_BIRD_CONE), Some(&*PLANES_BIRD_EDGE), &*PLANES_BIRD_SPIKE);
        dc.draw_geometry(None, Some(&*PLANES_BIRD_SEAM), &*PLANES_BIRD_SEAMS);
        dc.draw_geometry(Some(&*PLANES_BIRD_SHADE), Some(&*PLANES_BIRD_EDGE), &*PLANES_BIRD_FINS);
        dc.draw_line(&*PLANES_BIRD_PROBE, m::p(47.3, 0.0), m::p(50.0, 0.0));
        dc.draw_ellipse(Some(&*PLANES_BIRD_GLASS), Some(&*PLANES_BIRD_EDGE), m::p(32.6, 0.0), 2.1, 1.2);
        dc.draw_ellipse(Some(&*PLANES_BIRD_GLASS), Some(&*PLANES_BIRD_EDGE), m::p(28.6, 0.0), 1.0, 0.95);
        dc.pop();
    }
    pub fn kh29(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut burning: bool) {
        dc.push_transform(Fly::frame(at, heading, u));
        if burning {
            Soft::draw(dc, &*PLANES_FLAME, m::p(-62.0, 0.0), 18.0, 6.5, 0.95, 64);
            Soft::draw(dc, &*PLANES_BURNER_CORE, m::p(-53.0, 0.0), 5.0, 3.0, 1.0, 64);
        }
        dc.draw_geometry(Some(&*PLANES_KH29_FIN), Some(&*PLANES_KH29_EDGE), &*PLANES_KH29_FINS);
        dc.draw_geometry(Some(&*PLANES_KH29_FLAP), None, &*PLANES_KH29_FLAPS);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_line(&*PLANES_KH29_LEAD, m::p(-14.5, 5.3 * s), m::p(-35.6, 13.8 * s));
        }
        dc.draw_rectangle(Some(&*PLANES_KH29_NOZZLE), Some(&*PLANES_KH29_EDGE), m::r(-52.0, -3.4, 2.4, 6.8));
        dc.draw_geometry(Some(&*PLANES_KH29_SKIN), Some(&*PLANES_KH29_EDGE), &*PLANES_KH29_HULL);
        dc.draw_geometry(Some(&*PLANES_KH29_RACE), Some(&*PLANES_KH29_SEAM), &*PLANES_KH29_RACEWAY);
        dc.draw_geometry(None, Some(&*PLANES_KH29_SEAM), &*PLANES_KH29_SEAMS);
        dc.push_clip(&Geometry::rect(m::r(44.2, -6.0, 6.0, 12.0)));
        dc.draw_geometry(Some(&*PLANES_KH29_GLASS), Some(&*PLANES_KH29_EDGE), &*PLANES_KH29_HULL);
        dc.pop();
        dc.draw_ellipse(Some(&*PLANES_GLASS_GLINT), None, m::p(46.4, -1.9), 0.8, 1.3);
        dc.pop();
    }
    pub fn hellfire(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut burning: bool) {
        dc.push_transform(Fly::frame(at, heading, u));
        if burning {
            Soft::draw(dc, &*PLANES_FLAME, m::p(-64.0, 0.0), 18.0, 6.5, 0.95, 64);
            Soft::draw(dc, &*PLANES_BURNER_CORE, m::p(-55.0, 0.0), 5.0, 3.0, 1.0, 64);
        }
        dc.draw_geometry(Some(&*PLANES_HELLFIRE_FIN), Some(&*PLANES_HELLFIRE_EDGE), &*PLANES_HELLFIRE_FINS);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_line(&*PLANES_HELLFIRE_LEAD, m::p(19.6, 5.9 * s), m::p(17.0, 10.0 * s));
            dc.draw_line(&*PLANES_HELLFIRE_LEAD, m::p(-36.5, 5.9 * s), m::p(-46.0, 10.0 * s));
        }
        dc.draw_geometry(Some(&*PLANES_HELLFIRE_BODY), Some(&*PLANES_HELLFIRE_EDGE), &*PLANES_HELLFIRE_HULL);
        for mut x in vec![26.0, -2.0, -36.0] {
            dc.draw_rectangle(Some(&*PLANES_HELLFIRE_BAND), None, m::r(x - 5.0, -5.45, 5.0, 10.9));
        }
        dc.draw_geometry(None, Some(&*PLANES_HELLFIRE_SEAM), &*PLANES_HELLFIRE_SEAMS);
        dc.push_clip(&Geometry::rect(m::r(37.4, -6.0, 8.0, 12.0)));
        dc.draw_geometry(Some(&*PLANES_HELLFIRE_DOME), Some(&*PLANES_HELLFIRE_EDGE), &*PLANES_HELLFIRE_HULL);
        dc.pop();
        dc.draw_ellipse(Some(&*PLANES_GLASS_GLINT), None, m::p(40.6, -2.3), 1.0, 1.6);
        dc.draw_line(&*PLANES_HELLFIRE_SEAM, m::p(37.4, 5.4), m::p(37.4, -5.4));
        dc.pop();
    }
}

pub static SONICRAID_CONE: LazyLock<f64> = LazyLock::new(|| 66.0 * m::PI / 180.0);
pub static SONICRAID_SHOCK_WIDE_FADE: LazyLock<Vec<Pen>> =
    LazyLock::new(|| m::range(0, 6).select(|i: i32| Fly::p(&format!("#{:02}E8F0FF", (((0x30 as f64) * (1.0 - (i as f64) / 6.5)) as i32)), 10.0)));
pub static SONICRAID_SHOCK_CORE_FADE: LazyLock<Vec<Pen>> = LazyLock::new(|| m::range(0, 6).select(|i: i32| Fly::p(&format!("#{:02}FFFFFF", (((0x90 as f64) * (1.0 - (i as f64) / 6.5)) as i32)), 1.6)));
pub static SONICRAID_VAPOR: LazyLock<Brush> = LazyLock::new(|| Art::glow("#80F4F8FF"));
#[derive(Clone, Default)]
pub struct SonicRaid {
    pub shoves: HashMap<P, SonicRaidShove>,
    pub span: f64,
    pub u: f64,
    pub speed: f64,
    pub enter: f64,
    pub lane: f64,
    pub x0: f64,
    pub area: R,
    pub dir: i32,
    pub blasts: Vec<(P, f64)>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
}

impl SonicRaid {
    pub fn new(mut area: R, mut targets: &[P], mut icon_size: f64, mut screens: Option<&[R]>) -> Self {
        let mut this = Self::default();
        this.area = area;
        this.span = Scale::per_meter(icon_size) * 32.74;
        this.u = this.span / 100.0;
        this.reach = icon_size * 0.3;
        this.enter = 0.5;
        let mut wide: f64 = (if screens.is_some_and(|l_| !l_.is_empty()) { screens.unwrap().max_by(|r: R| r.w) } else { area.w });

        this.speed = wide / 1.4;
        let mut cy: f64 = (if (targets.len() as i32) > 0 { targets.average_by(|p: P| p.y) } else { area.y + area.h / 2.0 });

        let mut cx: f64 = (if (targets.len() as i32) > 0 { targets.average_by(|p: P| p.x) } else { area.x + area.w / 2.0 });

        this.lane = m::clamp(cy, area.y + this.span * 0.4, area.bottom() - this.span * 0.4);
        this.dir = (if cx < area.x + area.w / 2.0 { -1 } else { 1 });
        this.x0 = (if this.dir > 0 { area.x - this.span * 1.5 } else { area.right() + this.span * 1.5 });
        let mut blasts: Vec<(P, f64)> = Vec::new();

        let mut rnd: Random = Random::new(71);

        let mut tan_cone: f64 = m::tan((*SONICRAID_CONE));

        for mut p in targets.iter().cloned() {
            let mut d: f64 = m::abs(p.y - this.lane);

            let mut hit: f64 = this.passes(p) + d / tan_cone / this.speed;

            let mut away: V = m::v((this.dir as f64) * 0.55, (if p.y >= this.lane { 1.0 } else { -1.0 }));

            away = away.norm();
            let mut screen: R = screens.map(|v1| v1.first_orby(|r: R| r.contains(p))).unwrap_or(area);

            if screen.is_empty() {
                screen = area;
            }
            let mut grown: R = screen;

            grown = grown.grow(icon_size, icon_size);
            let mut s: SonicRaidShove = SonicRaidShove {
                start: p,
                hit: hit,
                away: away,
                spin: (rnd.next_f64() - 0.5) * 2.0,
                exit: 0.0,
            };

            let mut exit: f64 = hit;

            while exit < hit + 6.0 && grown.contains(SonicRaid::fling(s, exit)) {
                exit += 0.02;
            }
            this.shoves.insert(p, {
                let mut w_ = s.clone();
                w_.exit = exit;
                w_
            });
            blasts.push((p, exit));
        }
        this.blasts = blasts.clone();
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { this.enter + 2.0 });
        this.end = m::max(this.last_impact + 0.3, this.enter + (area.w + this.span * 3.0) / this.speed);
        this
    }
    pub fn plane(&self, mut t: f64) -> P {
        m::p(self.x0 + (self.dir as f64) * self.speed * (t - self.enter), self.lane)
    }
    pub fn passes(&self, mut p: P) -> f64 {
        self.enter + ((self.dir as f64) * (p.x - self.x0) - self.span * 0.5) / self.speed
    }
    pub fn hit_at(&self, mut p: P) -> f64 {
        (if let Some(mut s) = self.shoves.get(&p).cloned() { s.hit } else { f64::NAN })
    }
    pub fn targets(&self) -> Vec<P> {
        self.shoves.keys_()
    }
    pub fn fling(mut s: SonicRaidShove, mut t: f64) -> P {
        let mut q: f64 = t - s.hit;

        if q <= 0.0 {
            return s.start;
        }
        let mut jolt: f64 = m::sin(m::min(q, 0.18) / 0.18 * m::PI) * 6.0;

        return s.start + s.away * (q * 260.0 + q * q * 1400.0) + m::v(jolt, -jolt * 0.5);
    }
}

impl Attack for SonicRaid {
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
    fn move_(&self, mut start: P, mut t: f64) -> Option<P> {
        (if let Some(mut s) = self.shoves.get(&start).cloned()
            && t > s.hit
        {
            Some(SonicRaid::fling(s, t))
        } else {
            None
        })
    }
    fn draws_moved_icons(&self) -> bool {
        true
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        if t < self.enter || t > self.end {
            return;
        }
        let mut nose: P = self.plane(t) + m::v((self.dir as f64) * self.span * 0.5, 0.0);

        let mut reach: f64 = self.area.w + self.area.h;

        for mut s in vec![-1.0, 1.0] {
            let mut step: V = m::v((-self.dir as f64) * m::cos((*SONICRAID_CONE)), s * m::sin((*SONICRAID_CONE))) * (reach / 6.0);

            for i in 0..6 {
                dc.draw_line(&SONICRAID_SHOCK_WIDE_FADE[(i) as usize], nose + step * (i as f64), nose + step * ((i + 1) as f64));
                dc.draw_line(&SONICRAID_SHOCK_CORE_FADE[(i) as usize], nose + step * (i as f64), nose + step * ((i + 1) as f64));
            }
        }
        Soft::draw(
            dc,
            &*SONICRAID_VAPOR,
            nose - m::v((self.dir as f64) * self.span * 0.15, 0.0),
            self.span * 0.35,
            self.span * 0.22,
            0.6,
            64,
        );
        Planes::sr71(dc, self.plane(t), (if self.dir > 0 { 0.0 } else { m::PI }), self.u, 1.6, t, 1.0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SonicRaidShove {
    pub start: P,
    pub hit: f64,
    pub away: V,
    pub spin: f64,
    pub exit: f64,
}

pub const REAPERRAID_ALTITUDE: f64 = 1.2;
pub static REAPERRAID_LASER_DOT: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FF3020"));
pub static REAPERRAID_LASER_CORE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FFE0D0"));
#[derive(Clone, Default, PartialEq)]
pub struct ReaperRaid {
    pub launches: Vec<ReaperRaidLaunch>,
    pub track: FlightTrack,
    pub span: f64,
    pub u: f64,
    pub hu: f64,
    pub enter: f64,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
    pub orbits: i32,
}

impl ReaperRaid {
    pub fn new(mut area: R, mut targets: &[P], mut icon_size: f64, mut screens: Option<&[R]>) -> Self {
        let mut this = Self::default();
        this.span = Scale::per_meter(icon_size) * 20.1;
        this.u = this.span / 183.0;
        this.hu = Scale::per_meter(icon_size) * 1.63 / 100.0 * 2.6;
        let (mut aims, mut radius) = (if (targets.len() as i32) > 0 { Attacks::groups(targets, icon_size, 4) } else { (Vec::new(), 0.0) });
        this.reach = radius + icon_size * 0.6;
        let mut speed: f64 = this.span * 1.8;

        let mut max_turn: f64 = 55.0 * m::PI / 180.0;

        let mut r_u: f64 = m::max(m::max(this.span * 0.9, icon_size * 3.2), speed / (max_turn * 0.85));

        let mut dt: f64 = 1.0 / 120.0;

        let mut pts: Vec<P> = Vec::new();

        this.enter = 0.3;
        let mut pos: P = m::p(area.right() + this.span * 0.8, area.y + area.h * 0.3);

        let mut hd: f64 = m::PI * 0.97;
        let mut t: f64 = this.enter;

        pts.push(pos);
        fn step_f(mut want: V, speed: f64, max_turn: f64, dt: f64, pts: &mut Vec<P>, pos: &mut P, hd: &mut f64, t: &mut f64) {
            let mut delta: f64 = m::remainder(m::atan2(want.y, want.x) - (*hd), m::TAU);

            (*hd) += m::clamp(delta * 1.8, -max_turn, max_turn) * dt;
            (*pos) += m::v(m::cos((*hd)), m::sin((*hd))) * speed * dt;
            (*pts).push((*pos));
            (*t) += dt;
        }
        let mut open: Vec<P> = aims.to_vec();

        let mut blasts: Vec<(P, f64)> = Vec::new();

        let mut sizes: Vec<f64> = Vec::new();

        let mut station: i32 = 0;
        let mut orbits: i32 = 0;

        while (open.len() as i32) > 0 {
            let mut here: P = pos;

            let mut aim: P = open.order_by(|a: P| (a - here).len2()).first_();

            open.remove_item(&aim);
            let mut scr: R = screens.map(|v2| v2.first_orby(|r: R| r.contains(aim))).unwrap_or(area);

            if scr.is_empty() {
                scr = area;
            }
            let mut c: P = m::p(
                (if scr.w > 2.6 * r_u {
                    m::clamp(aim.x, scr.x + r_u * 1.3, scr.right() - r_u * 1.3)
                } else {
                    scr.x + scr.w / 2.0
                }),
                (if scr.h > 2.6 * r_u {
                    m::clamp(aim.y, scr.y + r_u * 1.3, scr.bottom() - r_u * 1.3)
                } else {
                    scr.y + scr.h / 2.0
                }),
            );

            let mut swept: f64 = 0.0;
            let mut last: f64 = f64::NAN;

            let mut fired: bool = false;

            let mut fired_at: f64 = 0.0;

            for guard in 0..120 * 30 {
                let mut r: V = pos - c;

                let mut d: f64 = m::max(1e-6, r.len());

                let mut rn: V = r / d;

                let mut tangent: V = m::v(-rn.y, rn.x);

                step_f(tangent + rn * m::clamp((r_u - d) / r_u * 1.6, -1.6, 1.6), speed, max_turn, dt, &mut pts, &mut pos, &mut hd, &mut t);
                if d < r_u * 1.35 {
                    let mut a: f64 = m::atan2(r.y, r.x);

                    if !(last).is_nan() {
                        swept += m::abs(m::remainder(a - last, m::TAU));
                    }
                    last = a;
                }
                if !fired && swept > m::PI * 0.4 {
                    fired = true;
                    fired_at = t;
                    let mut flight: f64 = 1.5 + (aim - pos).len() / (this.span * 8.0);

                    this.launches.push(ReaperRaidLaunch {
                        fire: t,
                        impact: t + flight,
                        to: aim,
                        station: station,
                        from: pos,
                    });
                    blasts.push((aim, t + flight));
                    sizes.push(1.0);
                    station += 1;
                }
                if fired && swept > m::PI * 0.9 && t - fired_at > 0.6 {
                    break;
                }
            }
            orbits += 1;
        }
        this.orbits = orbits;
        for mut icon in targets.iter().cloned() {
            if (blasts.len() as i32) == 0 {
                break;
            }
            let mut nearest: (P, f64) = blasts.order_by(|b: (P, f64)| (b.0 - icon).len2()).first_();

            let mut d: f64 = (nearest.0 - icon).len();

            if d < icon_size * 0.3 {
                continue;
            }
            blasts.push((icon, nearest.1 + 0.1 + d / (icon_size * 25.0)));
            sizes.push(0.6);
        }
        let mut outside: R = area;

        outside = outside.grow(this.span * 0.9, this.span * 0.9);
        let mut exit: P = m::p(area.x - this.span * 3.0, area.y - this.span * 2.0);

        {
            let mut guard: i32 = 0;
            while guard < 120 * 30 && outside.contains(pos) {
                step_f(exit - pos, speed, max_turn, dt, &mut pts, &mut pos, &mut hd, &mut t);
                guard += 1;
            }
        }
        this.blasts = blasts.clone();
        this.blast_sizes = Some(sizes.clone());
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { this.enter + 2.0 });
        this.end = m::max(t, this.last_impact + 0.3);
        let mut list: Vec<P> = pts.to_vec();

        let mut t0: f64 = this.enter;

        fn plan_f(mut q: f64, dt: f64, list: &[P], t0: f64) -> P {
            let mut f: f64 = m::clamp((q - t0) / dt, 0.0, ((list.len() as i32) as f64) - 1.001);

            let mut i: i32 = ((f) as i32);

            return list[(i) as usize] + (list[(i + 1) as usize] - list[(i) as usize]) * (f - (i as f64));
        }
        this.track = FlightTrack::new(&|a_: f64| plan_f(a_, dt, &list, t0), this.enter, this.end, 60.0, 60.0, 0.4);
        for i in 0..(this.launches.len() as i32) {
            let mut l: ReaperRaidLaunch = this.launches[(i) as usize];

            let mut y: f64 = vec![-19.0, 19.0, -27.0, 27.0][(l.station % 4) as usize];

            this.launches[(i) as usize] = {
                let mut w_ = l.clone();
                w_.from = this.track.at(l.fire) + Fly::rot(m::v(2.0, y) * this.u, this.track.heading(l.fire));
                w_
            };
        }
        this
    }
    pub fn plane_at(&self, mut t: f64) -> P {
        self.track.at(t)
    }
}

impl Attack for ReaperRaid {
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
        for mut l in self.launches.iter().cloned() {
            if t < l.fire - 1.0 || t > l.impact {
                continue;
            }
            let mut pulse: f64 = 0.65 + 0.35 * m::sin(t * 18.0);

            Soft::draw(dc, &*REAPERRAID_LASER_DOT, l.to, self.span * 0.05 * pulse + 2.0, self.span * 0.05 * pulse + 2.0, 0.9, 64);
            Soft::draw(dc, &*REAPERRAID_LASER_CORE, l.to, 1.6, 1.6, pulse, 64);
        }
        for mut l in self.launches.iter().cloned() {
            if t < l.fire || t >= l.impact {
                continue;
            }
            let mut k: f64 = (t - l.fire) / (l.impact - l.fire);

            let mut mid: P = l.from + (l.to - l.from) * 0.35 + m::v(0.0, -self.span * 0.12);

            let mut e: f64 = Fly::smooth(k);

            let mut p: P = Fly::bez(l.from, mid, l.to, e);

            let mut q: P = Fly::bez(l.from, mid, l.to, m::max(0.0, e - 0.02));

            Planes::rocket(dc, l.from, p, self.u * 0.6, t);
            Planes::hellfire(dc, p, m::atan2(p.y - q.y, p.x - q.x), self.hu * (1.25 - 0.35 * k), k > 0.06);
        }
        if t >= self.enter && t <= self.end {
            let mut left: i32 = self.launches.count_(|l: ReaperRaidLaunch| l.fire > t);

            Planes::mq9(dc, self.track.at(t), self.track.heading(t), self.u, REAPERRAID_ALTITUDE, t, 4 - ((self.launches.len() as i32) - left));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ReaperRaidLaunch {
    pub fire: f64,
    pub impact: f64,
    pub to: P,
    pub station: i32,
    pub from: P,
}
