use super::*;

pub static PLANES_SHAHED_BODY: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M50,0 C50,-3.4 48,-5.2 44,-5.2 L-38,-5.2 L-43,-4 L-46,-3.4 L-46,3.4 L-43,4 L-38,5.2 L44,5.2 C48,5.2 50,3.4 50,0 Z"));
pub static PLANES_SHAHED_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M14,4.9 L-33.5,35.2 C-34.2,35.7 -35,35.8 -36,35.8 L-41.5,35.8 L-42,34.8 L-41,4.9 Z"));
pub static PLANES_SHAHED_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-27,35 L-29,34.6 L-43.6,34.6 L-44.2,35.6 L-43.6,36.6 L-29,36.6 Z"));
pub static PLANES_SHAHED_SEAMS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M36,-5.2 L36,5.2 M22,-5.2 L22,5.2 M-30,-5.2 L-30,5.2 M-38,-31.2 L-40,-6 M-38,31.2 L-40,6"));
pub static PLANES_SHAHED_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M-37,-7.5 L-38.6,-31 M-37,7.5 L-38.6,31 M-37,-19 L-41,-19 M-37,19 L-41,19 M14,-5.2 L-28,-5.2 M14,5.2 L-28,5.2 M-40,-3 L-40,-1 M-41.2,-3 L-41.2,-1 M-42.4,-3 L-42.4,-1 M-40,3 L-40,1 M-41.2,3 L-41.2,1 M-42.4,3 L-42.4,1 M44,-5.2 L44,5.2",
    )
});
pub static PLANES_SHAHED_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3134"));
pub static PLANES_SHAHED_WING_FILL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#36393D"));
pub static PLANES_SHAHED_NOSE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3E4246"));
pub static PLANES_SHAHED_DISC: LazyLock<Brush> = LazyLock::new(|| Fly::b("#26383C40"));
pub static PLANES_SHAHED_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#1A1C1E", 0.5));
pub static PLANES_SHAHED_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#4A4E52", 0.35));
pub static PLANES_SHAHED_BLADE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#1A1C1E", 1.6));
pub static PLANES_WARTHOG_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g("M50.5,-1 L50.5,1 L47,2.3 L42,3.5 L36,4.1 L20,4.1 L0,4.1 L-12,3.9 L-30,3 L-40,2.2 L-46.5,1.2 L-46.5,-1.2 L-40,-2.2 L-30,-3 L-12,-3.9 L0,-4.1 L20,-4.1 L36,-4.1 L42,-3.5 L47,-2.3 Z")
});
pub static PLANES_WARTHOG_WING: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(&Planes::full(&vec![
        (9.0, 0.0),
        (9.0, 17.0),
        (6.2, 49.0),
        (5.0, 51.6),
        (3.4, 52.6),
        (-6.6, 52.6),
        (-7.8, 51.6),
        (-7.8, 17.0),
        (-7.8, 0.0),
    ]))
});
pub static PLANES_WARTHOG_PODS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M14,13.4 L0,13.4 L0,17.4 L14,17.4 C15.6,17.4 16.2,16.4 16.2,15.4 C16.2,14.4 15.6,13.4 14,13.4 Z"));
pub static PLANES_WARTHOG_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-34.4,0 L-34.8,18 L-43.6,18 L-43.6,0 Z"));
pub static PLANES_WARTHOG_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-30.5,17.6 C-31.5,16.6 -38,16.5 -45,16.9 L-45,18.3 C-38,18.7 -31.5,18.6 -30.5,17.6 Z"));
pub static PLANES_WARTHOG_PYLONS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-12,3.8 L-24,3.2 L-24,6.4 L-12,6.6 Z"));
pub static PLANES_WARTHOG_CANOPY: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M38,0 C37.6,-1.8 36,-2.5 33.5,-2.6 L23,-2.4 C22,-1.6 22,1.6 23,2.4 L33.5,2.6 C36,2.5 37.6,1.8 38,0 Z"));
pub static PLANES_WARTHOG_SEAMS: LazyLock<Geometry> =
    LazyLock::new(|| Fly::g("M-5,-17 L-5,-50 M-5,17 L-5,50 M-40,-1.8 L-40,-18 M-40,1.8 L-40,18 M-44,0 L-46,0 M30,-4.1 L30,4.1 M14,-4.1 L14,4.1 M-20,-3.6 L-20,3.6 M9,-4.1 L9,4.1"));
pub static PLANES_WARTHOG_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M8.2,-17.4 L6.8,-30 M8.2,17.4 L6.8,30 M-5,-38 L-7.8,-38 M-5,38 L-7.8,38 M-5.6,-44 L-7.6,-51 M-5.6,44 L-7.6,51 M7,-5 L7,-12 L-6,-12 L-6,-5 M7,5 L7,12 L-6,12 L-6,5 M-41.5,-6 L-43.6,-6 M-41.5,6 L-43.6,6 M-41.5,-12 L-43.6,-12 M-41.5,12 L-43.6,12 M44,-2 L44,2 M24,-4.1 L20,-4.1 M24,4.1 L20,4.1 M8,-1.4 L2,-1.4 L2,1.4 L8,1.4 Z M-6,-2 L-12,-2 L-12,2 L-6,2 Z",
    )
});
pub static PLANES_FORMATION: LazyLock<Brush> = LazyLock::new(|| Fly::b("#90B8F0A8"));
pub static PLANES_WARTHOG_DARK_PEN: LazyLock<Pen> = LazyLock::new(|| Fly::p("#272C31", 0.5));
pub static PLANES_WARTHOG_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6F787F"));
pub static PLANES_WARTHOG_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#626A71"));
pub static PLANES_WARTHOG_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#272C31"));
pub static PLANES_WARTHOG_ENGINE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#7A838A"));
pub static PLANES_WARTHOG_STORE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5E6A52"));
pub static PLANES_ORDNANCE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E6E8E4"));
pub static PLANES_WARTHOG_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3E454B", 0.35));
pub static PLANES_WARTHOG_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#586067", 0.25));
pub static PLANES_HOG_RED: LazyLock<Brush> = LazyLock::new(|| Art::glow("#C0FF3030"));
pub static PLANES_HOG_GREEN: LazyLock<Brush> = LazyLock::new(|| Art::glow("#C040FF80"));
pub static PLANES_HOG_STROBE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FFFFFF"));
pub static PLANES_ROOK_BODY: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M50,0 L47,1.2 L42,2.1 L39,2.6 L36,3.0 L33,3.3 L-25,3.3 L-28,2.4 L-44,2.0 L-47,1.5 L-50.5,1.0 L-50.5,0 Z"));
pub static PLANES_ROOK_NACELLES: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M12.5,3.3 C12.5,6 12.7,8.3 11.6,8.7 L0,8.7 L-18,8.4 L-22,8 L-25,7.4 L-25.4,3.3 Z"));
pub static PLANES_ROOK_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M6.4,8.5 L-8.3,45.8 L-16.8,45.8 L-16.6,8.5 Z"));
pub static PLANES_ROOK_PODS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-3.6,47.2 C-3.6,46.2 -4.4,45.7 -5.4,45.7 L-19,45.7 L-19.6,47.2 L-19,48.7 L-5.4,48.7 C-4.4,48.7 -3.6,48.2 -3.6,47.2 Z"));
pub static PLANES_ROOK_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-30,2.2 L-37.6,15.8 L-42,15.8 L-43.6,2.1 Z"));
pub static PLANES_ROOK_FIN: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-26,0 C-31,-0.8 -40,-1.1 -46,-0.9 L-50,-0.45 L-50,0.45 L-46,0.9 C-40,1.1 -31,0.8 -26,0 Z"));
pub static PLANES_ROOK_CANOPY: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M32.4,0 C32.1,-1.8 30.6,-2.6 28.4,-2.7 L21.4,-2.6 C20.8,-1.6 20.8,1.6 21.4,2.6 L28.4,2.7 C30.6,2.6 32.1,1.8 32.4,0 Z"));
pub static PLANES_ROOK_CAMO: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M3,-12 C0,-18 -6,-17 -9,-22 L-10,-30 L-4,-24 Z M3,12 C0,18 -6,17 -9,22 L-10,30 L-4,24 Z M-6,-34 L-11,-42 L-15,-42 L-13,-34 Z M-6,34 L-11,42 L-15,42 L-13,34 Z M18,-3.3 C10,-2 4,1.5 -6,3.3 L-6,-1 C2,-2.6 10,-3.2 18,-3.3 Z M-12,-8.6 C-16,-6 -20,-5.6 -24,-7.4 L-22,-8.3 Z M-12,8.6 C-16,6 -20,5.6 -24,7.4 L-22,8.3 Z",
    )
});
pub static PLANES_ROOK_SEAMS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M-14.6,-10 L-14.8,-43 M-14.6,10 L-14.8,43 M4.2,-11 L-7.8,-42 M4.2,11 L-7.8,42 M-14.6,-28 L-16.6,-28 M-14.6,28 L-16.6,28 M-40.4,-2.2 L-41,-15 M-40.4,2.2 L-41,15 M-42,-0.3 L-50,-0.3 M-14,-47.2 L-19.6,-47.2 M-14,47.2 L-19.6,47.2 M27,-2.7 L27,2.7 M14,-3.3 L14,3.3 M-8,-3.3 L-8,3.3 M-28,-2.4 L-28,2.4 M2,-8.7 L2,-3.3 M2,8.7 L2,3.3 M-14,-8.5 L-14,-3.3 M-14,8.5 L-14,3.3",
    )
});
pub static PLANES_ROOK_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(&"M-0.4,-24.6 L-1.8,-24.2 M-0.4,24.6 L-1.8,24.2 M-4.7,-36 L-6.1,-35.6 M-4.7,36 L-6.1,35.6 M38,-2.4 C34,-2.4 26,-2.6 22,-3.3 M38,2.4 C34,2.4 26,2.6 22,3.3 M8,-0.4 L8,0.4 M-18,-0.4 L-18,0.4")
});
pub static PLANES_ROOK_BOOM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2A2F31", 0.35));
pub static PLANES_ROOK_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#7D8468"));
pub static PLANES_ROOK_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#717860"));
pub static PLANES_ROOK_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#252A2C"));
pub static PLANES_ROOK_PATCH: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5A6550"));
pub static PLANES_ROOK_POD: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B4B8AE"));
pub static PLANES_ROOK_BOMB: LazyLock<Brush> = LazyLock::new(|| Fly::b("#4F5A44"));
pub static PLANES_ROOK_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3C4234", 0.35));
pub static PLANES_ROOK_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#5E6552", 0.25));
pub static PLANES_FLARE_GLOW: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F8FFF2C8"));
pub static PLANES_FLARE_SMOKE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#90E6E6E6", 2.2));
impl Planes {
    pub fn shahed(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut pitch: f64) {
        let mut shorten: f64 = 1.0 - 0.45 * m::clamp(pitch, 0.0, 1.0);

        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_SHAHED_WING, &*PLANES_SHAHED_BODY]);
        dc.push_transform(Fly::frame(at, heading, u));
        dc.push_transform(Mat::scale(shorten, 1.0));
        dc.draw_geometry(Some(&*PLANES_SHAHED_WING_FILL), Some(&*PLANES_SHAHED_EDGE), &*PLANES_SHAHED_WING);
        dc.draw_geometry(Some(&*PLANES_SHAHED_TOP), Some(&*PLANES_SHAHED_EDGE), &*PLANES_SHAHED_FINS);
        dc.draw_geometry(Some(&*PLANES_SHAHED_TOP), Some(&*PLANES_SHAHED_EDGE), &*PLANES_SHAHED_BODY);
        dc.draw_geometry(
            Some(&*PLANES_SHAHED_NOSE),
            None,
            &Fly::g("M50,0 C50,-3.4 48,-5.2 44,-5.2 L36,-5.2 L36,5.2 L44,5.2 C48,5.2 50,3.4 50,0 Z"),
        );
        dc.draw_geometry(None, Some(&*PLANES_SHAHED_SEAM), &*PLANES_SHAHED_SEAMS);
        dc.draw_ellipse(Some(&*PLANES_SHAHED_NOSE), Some(&*PLANES_SHAHED_EDGE), m::p(10.0, 0.0), 2.2, 2.2);
        dc.draw_rectangle(Some(&*PLANES_SHAHED_DISC), None, m::r(-48.6, -11.0, 1.6, 22.0));
        let mut a: f64 = t * 55.0;

        dc.draw_line(&*PLANES_SHAHED_BLADE, m::p(-47.8, -10.8 * m::sin(a)), m::p(-47.8, 10.8 * m::sin(a)));
        dc.draw_geometry(None, Some(&*PLANES_SHAHED_SEAM), &*PLANES_SHAHED_DETAIL);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(Some(&*PLANES_SHAHED_NOSE), Some(&*PLANES_SHAHED_EDGE), m::r(-37.4, 19.0 * s - 1.0, 3.6, 2.0), 0.6, 0.6);
        }
        dc.draw_rounded_rectangle(None, Some(&*PLANES_SHAHED_SEAM), m::r(24.0, -3.0, 6.0, 6.0), 0.8, 0.8);
        dc.draw_rounded_rectangle(None, Some(&*PLANES_SHAHED_SEAM), m::r(-22.0, -3.4, 8.0, 6.8), 0.8, 0.8);
        dc.draw_ellipse(Some(&*PLANES_SHAHED_NOSE), None, m::p(-6.0, 0.0), 1.2, 1.2);
        dc.draw_ellipse(Some(&*PLANES_SHAHED_TOP), Some(&*PLANES_SHAHED_EDGE), m::p(-47.8, 0.0), 1.4, 1.4);
        dc.pop();
        dc.pop();
    }
    pub fn a10(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut mavericks: i32) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_WARTHOG_WING, &*PLANES_WARTHOG_TAIL, &*PLANES_WARTHOG_BODY]);
        dc.push_transform(Fly::frame(at, heading, u));
        for mut s in vec![-1.0, 1.0] {
            for mut y in vec![23.0, 28.0] {
                dc.draw_rounded_rectangle(Some(&*PLANES_WARTHOG_STORE), Some(&*PLANES_WARTHOG_EDGE), m::r(-5.0, y * s - 0.9, 13.5, 1.8), 0.9, 0.9);
            }
            let mut hung: bool = (if s < 0.0 { mavericks >= 2 } else { mavericks >= 1 });

            if hung {
                dc.draw_rounded_rectangle(Some(&*PLANES_ORDNANCE), Some(&*PLANES_WARTHOG_EDGE), m::r(-3.0, 35.0 * s - 0.95, 15.4, 1.9), 0.95, 0.95);
                dc.draw_rectangle(Some(&*PLANES_ORDNANCE), None, m::r(4.0, 35.0 * s - 2.2, 2.2, 4.4));
            }
            if s < 0.0 {
                dc.draw_rounded_rectangle(Some(&*PLANES_WARTHOG_STORE), Some(&*PLANES_WARTHOG_EDGE), m::r(-6.0, -44.8, 17.0, 1.6), 0.8, 0.8);
            } else {
                dc.draw_rounded_rectangle(Some(&*PLANES_ORDNANCE), Some(&*PLANES_WARTHOG_EDGE), m::r(-2.0, 43.4, 11.0, 0.7), 0.35, 0.35);
                dc.draw_rounded_rectangle(Some(&*PLANES_ORDNANCE), Some(&*PLANES_WARTHOG_EDGE), m::r(-2.0, 45.0, 11.0, 0.7), 0.35, 0.35);
            }
        }
        dc.draw_geometry(Some(&*PLANES_WARTHOG_SHADE), Some(&*PLANES_WARTHOG_EDGE), &*PLANES_WARTHOG_WING);
        dc.draw_geometry(Some(&*PLANES_WARTHOG_SHADE), Some(&*PLANES_WARTHOG_EDGE), &*PLANES_WARTHOG_PODS);
        dc.draw_geometry(None, Some(&*PLANES_WARTHOG_SEAM), &*PLANES_WARTHOG_SEAMS);
        dc.draw_geometry(Some(&*PLANES_WARTHOG_SHADE), Some(&*PLANES_WARTHOG_EDGE), &*PLANES_WARTHOG_TAIL);
        dc.draw_geometry(Some(&*PLANES_WARTHOG_TOP), Some(&*PLANES_WARTHOG_EDGE), &*PLANES_WARTHOG_BODY);
        dc.draw_geometry(Some(&*PLANES_WARTHOG_SHADE), Some(&*PLANES_WARTHOG_EDGE), &*PLANES_WARTHOG_PYLONS);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(Some(&*PLANES_WARTHOG_ENGINE), Some(&*PLANES_WARTHOG_EDGE), m::r(-27.0, 9.4 * s - 3.9, 19.0, 7.8), 3.9, 3.9);
            dc.draw_ellipse(Some(&*PLANES_WARTHOG_DARK), None, m::p(-8.6, 9.4 * s), 0.9, 3.2);
            dc.draw_rectangle(Some(&*PLANES_WARTHOG_DARK), None, m::r(-27.4, 9.4 * s - 2.6, 1.2, 5.2));
            dc.draw_line(&*PLANES_WARTHOG_SEAM, m::p(-12.0, 9.4 * s - 3.9), m::p(-12.0, 9.4 * s + 3.9));
        }
        dc.draw_geometry(Some(&*PLANES_WARTHOG_SHADE), Some(&*PLANES_WARTHOG_EDGE), &*PLANES_WARTHOG_FINS);
        dc.draw_geometry(Some(&*PLANES_WARTHOG_DARK), Some(&*PLANES_WARTHOG_EDGE), &*PLANES_WARTHOG_CANOPY);
        dc.draw_line(&*PLANES_WARTHOG_SEAM, m::p(30.0, -2.5), m::p(30.0, 2.5));
        dc.draw_ellipse(Some(&*PLANES_WARTHOG_DARK), None, m::p(50.6, -0.6), 0.9, 0.9);
        dc.draw_line(&*PLANES_WARTHOG_SEAM, m::p(26.0, 0.0), m::p(-28.0, 0.0));
        Soft::draw(dc, &*PLANES_HOG_RED, m::p(1.8, -53.6), 1.3, 1.3, 1.0, 64);
        Soft::draw(dc, &*PLANES_HOG_GREEN, m::p(1.8, 53.6), 1.3, 1.3, 1.0, 64);
        dc.draw_geometry(None, Some(&*PLANES_WARTHOG_SEAM), &*PLANES_WARTHOG_DETAIL);
        dc.draw_rounded_rectangle(Some(&*PLANES_WARTHOG_DARK), Some(&*PLANES_WARTHOG_SEAM), m::r(40.6, -0.7, 4.4, 1.4), 0.5, 0.5);
        dc.draw_rounded_rectangle(None, Some(&*PLANES_WARTHOG_SEAM), m::r(40.0, -1.2, 5.6, 2.4), 0.8, 0.8);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_ellipse(Some(&*PLANES_WARTHOG_ENGINE), None, m::p(-8.2, 9.4 * s), 0.5, 1.6);
            dc.draw_rectangle(Some(&*PLANES_FORMATION), None, m::r(28.0, 4.0 * s - 0.2, 4.0, 0.4));
            dc.draw_rectangle(Some(&*PLANES_FORMATION), None, m::r(-1.0, 50.6 * s - 0.2, 4.0, 0.4));
            dc.draw_rectangle(Some(&*PLANES_FORMATION), None, m::r(-38.0, 17.6 * s - 0.2, 4.0, 0.4));
            dc.draw_line(&*PLANES_WARTHOG_DARK_PEN, m::p(12.0, 4.4 * s), m::p(9.0, 4.4 * s));
            dc.draw_line(&*PLANES_WARTHOG_DARK_PEN, m::p(-34.0, 3.0 * s), m::p(-36.0, 3.0 * s));
        }
        for b in 0..7 {
            dc.draw_ellipse(
                Some(&*PLANES_WARTHOG_ENGINE),
                None,
                m::p(50.6, -0.6) + m::v(0.0, 0.55) * m::cos((b as f64) * m::TAU / 7.0) + m::v(0.2, 0.0) * m::sin((b as f64) * m::TAU / 7.0),
                0.14,
                0.14,
            );
        }
        dc.draw_line(&*PLANES_WARTHOG_DARK_PEN, m::p(14.0, -0.8), m::p(14.0, 0.8));
        dc.draw_line(&*PLANES_WARTHOG_DARK_PEN, m::p(-4.0, -0.8), m::p(-4.0, 0.8));
        dc.draw_line(&*PLANES_WARTHOG_DARK_PEN, m::p(-24.0, -0.6), m::p(-24.0, 0.6));
        if (t % 1.2) < 0.1 {
            Soft::draw(dc, &*PLANES_HOG_STROBE, m::p(-47.6, 17.6), 1.6, 1.6, 1.0, 64);
        }
        dc.pop();
    }
    pub fn su25(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut pods: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_ROOK_WING, &*PLANES_ROOK_NACELLES, &*PLANES_ROOK_TAIL, &*PLANES_ROOK_BODY]);
        dc.push_transform(Fly::frame(at, heading, u));
        for mut s in vec![-1.0, 1.0] {
            for mut y in vec![13.5, 30.0] {
                dc.draw_rounded_rectangle(Some(&*PLANES_ROOK_BOMB), Some(&*PLANES_ROOK_EDGE), m::r(-9.5, y * s - 1.05, 14.3, 2.1), 1.05, 1.05);
            }
            for mut y in vec![19.0, 24.5] {
                dc.draw_rounded_rectangle(Some(&*PLANES_ROOK_POD), Some(&*PLANES_ROOK_EDGE), m::r(-8.0, y * s - 1.7, 17.9, 3.4), 1.2, 1.2);
                if pods > 0.02 {
                    dc.draw_ellipse(Some(&*PLANES_ROOK_DARK), None, m::p(9.8, y * s), 0.5, 1.3 * m::clamp(pods, 0.3, 1.0));
                }
            }
            dc.draw_rounded_rectangle(Some(&*PLANES_ORDNANCE), Some(&*PLANES_ROOK_EDGE), m::r(-10.0, 37.5 * s - 0.4, 13.7, 0.8), 0.4, 0.4);
        }
        dc.draw_geometry(Some(&*PLANES_ROOK_SHADE), Some(&*PLANES_ROOK_EDGE), &*PLANES_ROOK_WING);
        dc.draw_geometry(Some(&*PLANES_ROOK_SHADE), Some(&*PLANES_ROOK_EDGE), &*PLANES_ROOK_TAIL);
        dc.draw_geometry(Some(&*PLANES_ROOK_TOP), Some(&*PLANES_ROOK_EDGE), &*PLANES_ROOK_BODY);
        dc.draw_geometry(Some(&*PLANES_ROOK_TOP), Some(&*PLANES_ROOK_EDGE), &*PLANES_ROOK_NACELLES);
        dc.draw_geometry(Some(&*PLANES_ROOK_PATCH), None, &*PLANES_ROOK_CAMO);
        dc.draw_geometry(Some(&*PLANES_ROOK_SHADE), Some(&*PLANES_ROOK_EDGE), &*PLANES_ROOK_PODS);
        dc.draw_geometry(None, Some(&*PLANES_ROOK_SEAM), &*PLANES_ROOK_SEAMS);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rectangle(Some(&*PLANES_ROOK_DARK), None, m::r(11.8, (if s > 0.0 { 3.6 } else { -8.4 }), 0.9, 4.8));
            dc.draw_rectangle(Some(&*PLANES_ROOK_DARK), None, m::r(-26.0, (if s > 0.0 { 4.0 } else { -6.8 }), 0.9, 2.8));
            Art::star(dc, m::p(-9.0, 32.0 * s), 2.0, 0.0);
        }
        dc.draw_geometry(Some(&*PLANES_ROOK_SHADE), Some(&*PLANES_ROOK_EDGE), &*PLANES_ROOK_FIN);
        dc.draw_rounded_rectangle(Some(&*PLANES_ROOK_DARK), None, m::r(-36.0, -1.9, 6.0, 0.9), 0.4, 0.4);
        dc.draw_rounded_rectangle(Some(&*PLANES_ROOK_DARK), None, m::r(-36.0, 1.0, 6.0, 0.9), 0.4, 0.4);
        dc.draw_geometry(Some(&*PLANES_ROOK_DARK), Some(&*PLANES_ROOK_EDGE), &*PLANES_ROOK_CANOPY);
        dc.draw_ellipse(Some(&*PLANES_ROOK_DARK), None, m::p(49.2, 0.0), 0.8, 0.6);
        dc.draw_geometry(None, Some(&*PLANES_ROOK_SEAM), &*PLANES_ROOK_DETAIL);
        dc.draw_line(&*PLANES_ROOK_BOOM, m::p(44.0, -1.5), m::p(53.0, -1.5));
        dc.draw_line(&*PLANES_ROOK_BOOM, m::p(44.0, 1.5), m::p(53.0, 1.5));
        dc.draw_line(&*PLANES_ROOK_BOOM, m::p(49.0, -2.1), m::p(49.0, -0.9));
        dc.draw_line(&*PLANES_ROOK_BOOM, m::p(49.0, 0.9), m::p(49.0, 2.1));
        dc.draw_line(&*PLANES_ROOK_SEAM, m::p(25.0, -2.6), m::p(25.0, 2.6));
        dc.draw_ellipse(Some(&*PLANES_ROOK_DARK), None, m::p(-50.4, 0.0), 0.7, 0.7);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_ellipse(Some(&*PLANES_ROOK_POD), None, m::p(-4.6, 47.2 * s), 0.6, 0.6);
            dc.draw_line(&*PLANES_ROOK_BOOM, m::p(12.6, 3.6 * s), m::p(12.6, 8.4 * s));
        }
        Soft::draw(dc, &*PLANES_HOG_RED, m::p(-6.0, -48.6), 1.2, 1.2, 1.0, 64);
        Soft::draw(dc, &*PLANES_HOG_GREEN, m::p(-6.0, 48.6), 1.2, 1.2, 1.0, 64);
        dc.pop();
    }
    pub fn maverick(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64) {
        dc.push_transform(Fly::frame(at, heading, u));
        Soft::draw(dc, &*PLANES_FLAME, m::p(-9.5, 0.0), 4.0, 2.2, 0.95, 64);
        dc.draw_rounded_rectangle(Some(&*PLANES_ORDNANCE), Some(&*PLANES_WARTHOG_EDGE), m::r(-7.7, -0.95, 15.4, 1.9), 0.95, 0.95);
        dc.draw_rectangle(Some(&*PLANES_ORDNANCE), None, m::r(-3.0, -2.2, 2.2, 4.4));
        dc.draw_ellipse(Some(&*PLANES_SEEKER), None, m::p(7.6, 0.0), 0.8, 0.8);
        dc.pop();
    }
    pub fn flare(mut dc: &Dc, mut from: P, mut at: P, mut u: f64, mut age: f64, mut life: f64) {
        let mut k: f64 = m::clamp(age / life, 0.0, 1.0);

        dc.draw_line(&Soft::fade_pen(&PLANES_FLARE_SMOKE.brush(), PLANES_FLARE_SMOKE.thickness() * m::max(0.6, u), 0.7 * (1.0 - k)), from, at);
        Soft::draw(dc, &*PLANES_FLARE_GLOW, at, (5.0 - 2.0 * k) * u, (5.0 - 2.0 * k) * u, 1.0 - k * k, 64);
    }
}

pub const SHAHEDRAID_DIVE: f64 = 0.7;
#[derive(Clone, Default, PartialEq)]
pub struct ShahedRaid {
    pub drones: Vec<ShahedRaidDrone>,
    pub u: f64,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
}

impl ShahedRaid {
    pub fn new(mut stage: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        let mut span: f64 = Scale::per_meter(icon_size) * 2.5;

        this.u = span / 71.6;
        let mut aims: Vec<P> = Vec::new();

        let mut radius: f64 = 0.0;

        if (targets.len() as i32) <= 36 {
            aims = targets.to_vec();
            radius = 0.0;
        } else {
            (aims, radius) = Attacks::groups(targets, icon_size, 36);
        }
        this.reach = (if radius > 0.0 { radius + icon_size * 0.4 } else { icon_size * 0.8 });
        let mut random: Random = Random::new(136);

        let mut speed: f64 = m::max(stage.w * 0.16, icon_size * 5.5);

        let mut order: Vec<P> = aims.order_by_desc(|a: P| a.x + (random.next_f64() - 0.5) * stage.w * 0.25);

        let mut blasts: Vec<(P, f64)> = Vec::new();

        let mut first: f64 = 2.6;

        for i in 0..(order.len() as i32) {
            let mut to: P = order[(i) as usize];

            let mut impact: f64 = first + (i as f64) * 0.26 + random.next_f64() * 0.14;

            let mut from: P = m::p(
                stage.right() + span * (1.5 + random.next_f64() * 2.0),
                m::clamp(to.y + (random.next_f64() - 0.5) * stage.h * 0.5, stage.y - span, stage.bottom() + span),
            );

            let mut line: V = to - from;

            let mut length: f64 = line.len();

            let mut normal: V = m::v(-line.y, line.x);

            normal = normal.norm();
            let mut bend: P = from + line * 0.55 + normal * (random.next_f64() - 0.5) * length * 0.3;

            let mut flight: f64 = length * 1.08 / speed;

            this.drones.push(ShahedRaidDrone {
                from: from,
                bend: bend,
                to: to,
                start: impact - flight,
                impact: impact,
            });
            blasts.push((to, impact));
        }
        let mut shift: f64 = (if (this.drones.len() as i32) > 0 {
            m::max(0.0, 0.2 - this.drones.min_by(|d: ShahedRaidDrone| d.start))
        } else {
            0.0
        });

        if shift > 0.0 {
            for i in 0..(this.drones.len() as i32) {
                this.drones[(i) as usize] = {
                    let mut w_ = this.drones[(i) as usize].clone();
                    w_.start = this.drones[(i) as usize].start + shift;
                    w_.impact = this.drones[(i) as usize].impact + shift;
                    w_
                };
            }
            blasts = blasts.select(|b: (P, f64)| (b.0, b.1 + shift));
        }
        this.blasts = blasts.clone();
        this.blast_sizes = Some(blasts.select(|_| 1.1));
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 2.0 });
        this.end = this.last_impact + 0.3;
        this
    }
    pub fn path_at(mut d: ShahedRaidDrone, mut t: f64) -> P {
        let mut k: f64 = m::clamp((t - d.start) / m::max(1e-6, d.impact - d.start), 0.0, 1.0);

        return Fly::bez(d.from, d.bend, d.to, k);
    }
}

impl Attack for ShahedRaid {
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
        for mut d in self.drones.iter().cloned() {
            if t < d.start || t >= d.impact {
                continue;
            }
            let mut p: P = ShahedRaid::path_at(d, t);

            let mut a: P = ShahedRaid::path_at(d, t - 0.03);

            let mut b: P = ShahedRaid::path_at(d, t + 0.03);

            let mut heading: f64 = m::atan2(b.y - a.y, b.x - a.x);

            let mut left: f64 = d.impact - t;

            let mut dive: f64 = (if left < SHAHEDRAID_DIVE { 1.0 - left / SHAHEDRAID_DIVE } else { 0.0 });

            let mut altitude: f64 = 0.55 * (1.0 - Fly::smooth(dive));

            Planes::shahed(dc, p, heading, self.u, altitude, t + d.start * 7.0, Fly::smooth(dive));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ShahedRaidDrone {
    pub from: P,
    pub bend: P,
    pub to: P,
    pub start: f64,
    pub impact: f64,
}

pub const STRAFERAID_DT: f64 = 1.0 / 120.0;
pub static STRAFERAID_FLASH: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F8FFE6A8"));
#[derive(Clone, Default)]
pub struct StrafeRaid {
    pub kind: StrafeRaidKind,
    pub path: Vec<StrafeRaidSegment>,
    pub shots: Vec<StrafeRaidShot>,
    pub flares: Vec<(f64, V)>,
    pub span: f64,
    pub u: f64,
    pub per_meter: f64,
    pub passes: i32,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
    pub turn_rate: f64,
    pub roll_rate: f64,
    pub rate: f64,
    pub track: Option<FlightTrack>,
}

impl StrafeRaid {
    pub fn new(mut kind: StrafeRaidKind, mut stage: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.turn_rate = 85.0 * m::PI / 180.0;
        this.roll_rate = 90.0 * m::PI / 180.0;
        this.kind = kind;
        let (mut meters, mut model, mut pace) = (match kind {
            StrafeRaidKind::A10 => (17.53, 107.8, 3.2),
            StrafeRaidKind::Su25 => (14.36, 93.4, 3.7),
            StrafeRaidKind::Su35 => (15.3, 69.9, 3.6),
            _ => (14.36, 93.4, 3.7),
        });
        this.span = Scale::per_meter(icon_size) * meters;
        this.per_meter = Scale::per_meter(icon_size);
        this.turn_rate = (if kind == StrafeRaidKind::Su35 { 112.0 } else { 85.0 }) * m::PI / 180.0;
        this.roll_rate = (if kind == StrafeRaidKind::Su35 { 110.0 } else { 90.0 }) * m::PI / 180.0;
        let mut run_alt: f64 = (if kind == StrafeRaidKind::Su35 { 0.72 } else { 0.32 });

        this.u = this.span / model;
        this.reach = icon_size * 0.5;
        let mut speed: f64 = this.span * pace;

        let mut lead: f64 = this.span * 1.15;

        let mut random: Random = Random::new(10 + ((kind) as i32) * 15);

        let mut near: f64 = icon_size * 2.4;

        let mut groups: Vec<Vec<P>> = Vec::new();

        loop {
            groups = StrafeRaid::gather(targets, near);
            if (groups.len() as i32) <= 6 || near > icon_size * 20.0 {
                break;
            }
            near *= 1.3;
        }
        let mut pos: P = m::p(stage.right() + this.span * 2.0, stage.y + stage.h * 0.3);

        let mut dir: V = m::v(-1.0, 0.2);

        dir = dir.norm();
        let mut t: f64 = 0.3;
        let mut alt: f64 = 0.9;

        let mut blasts: Vec<(P, f64)> = Vec::new();

        let mut sizes: Vec<f64> = Vec::new();

        let mut pending: Vec<Vec<P>> = groups.to_vec();

        let mut pass: i32 = 0;

        while (pending.len() as i32) > 0 {
            let mut here: P = pos;

            let mut g: Vec<P> = pending.order_by(|m: Vec<P>| (StrafeRaid::mid(&m) - here).len2()).first_();

            pending.remove_item(&g);
            let mut c: P = StrafeRaid::mid(&g);

            let mut axis0: V = StrafeRaid::axis(&g, c - pos);

            let mut axis: V = axis0;

            let mut quickest: f64 = f64::MAX;

            for mut candidate in vec![axis0, -axis0] {
                let mut sorted: Vec<P> = g.order_by(|m: P| (m - c).dot(candidate));

                let mut probe_start: P = c + candidate * ((sorted[0] - c).dot(candidate) - lead - this.span * 1.6);

                let mut tt: f64 = t;

                let mut pp: P = pos;

                let mut dd: V = dir;

                let mut keep: f64 = this.rate;

                this.approach(&mut tt, &mut pp, &mut dd, probe_start, candidate, speed, alt, 0.32, true);
                this.rate = keep;
                if tt - t < quickest - 0.3 {
                    quickest = tt - t;
                    axis = candidate;
                }
            }
            let mut members: Vec<P> = g.order_by(|m: P| (m - c).dot(axis));

            let mut s0: f64 = (members[0] - c).dot(axis);
            let mut s1: f64 = (members[members.len() - 1] - c).dot(axis);

            let mut run_start: P = c + axis * (s0 - lead - this.span * 1.6);

            let mut fire_start: P = c + axis * (s0 - lead - icon_size * 0.8);

            let mut run_end: P = c + axis * (s1 - lead + this.span * 2.2);

            this.approach(&mut t, &mut pos, &mut dir, run_start, axis, speed, alt, run_alt, false);
            let mut run: f64 = (run_end - run_start).len() / speed;

            let mut t0: f64 = t - (pos - run_start).dot(axis) / speed;

            let mut start: P = run_start;

            this.path.push(StrafeRaidSegment {
                from: t,
                to: t0 + run,
                at: Fun(std::rc::Rc::new({ move |q: f64| start + axis * ((q - t0) * speed) })),
                altitude0: run_alt,
                altitude1: run_alt,
            });
            fn time_at_f(mut on_track: P, speed: f64, axis: V, t0: f64, start: P) -> f64 {
                t0 + (on_track - start).dot(axis) / speed
            }
            let mut rockets: bool = kind == StrafeRaidKind::Su25 && pass % 2 == 0 && (members.len() as i32) >= 2;

            let mut k0: i32 = 0;

            if kind == StrafeRaidKind::Su35 {
                let mut first: P = members[0];

                let mut fire: f64 = time_at_f(c + axis * (s0 - lead * 3.4), speed, axis, t0, start);

                this.shots.push(StrafeRaidShot {
                    weapon: StrafeRaidWeapon::Missile,
                    fire: fire,
                    impact: fire + 1.2,
                    to: first,
                    kill: true,
                });
                blasts.push((first, fire + 1.2));
                sizes.push(1.3);
                for k in 1..(members.len() as i32) {
                    let mut target: P = members[(k) as usize];

                    let mut drop: f64 = time_at_f(c + axis * ((target - c).dot(axis) - lead * 1.9), speed, axis, t0, start);

                    this.shots.push(StrafeRaidShot {
                        weapon: StrafeRaidWeapon::Bomb,
                        fire: drop,
                        impact: drop + 1.25,
                        to: target,
                        kill: true,
                    });
                    blasts.push((target, drop + 1.25));
                    sizes.push(1.15);
                }
                k0 = (members.len() as i32);
            } else if kind == StrafeRaidKind::A10 && pass < 2 && (members.len() as i32) >= 3 {
                let mut target: P = members[0];

                let mut fire: f64 = time_at_f(c + axis * (s0 - lead * 2.6), speed, axis, t0, start);

                this.shots.push(StrafeRaidShot {
                    weapon: StrafeRaidWeapon::Missile,
                    fire: fire,
                    impact: fire + 1.0,
                    to: target,
                    kill: true,
                });
                blasts.push((target, fire + 1.0));
                sizes.push(1.25);
                k0 = 1;
            }
            let mut flight: f64 = (if rockets { 0.5 } else { 0.22 });

            let mut fire_from: f64 = time_at_f(fire_start, speed, axis, t0, start);

            for k in k0..(members.len() as i32) {
                let mut target: P = members[(k) as usize];

                let mut hit: f64 = time_at_f(c + axis * ((target - c).dot(axis) - lead), speed, axis, t0, start) + flight;

                if rockets {
                    for i in 0..4 {
                        let mut fire: f64 = hit - flight - ((3 - i) as f64) * 0.05;

                        let mut to: P = (if i == 3 {
                            target
                        } else {
                            target + Fly::rot(m::v(icon_size * (0.55 + 0.35 * random.next_f64()), 0.0), random.next_f64() * m::TAU)
                        });

                        this.shots.push(StrafeRaidShot {
                            weapon: StrafeRaidWeapon::Rocket,
                            fire: fire,
                            impact: fire + flight,
                            to: to,
                            kill: i == 3,
                        });
                    }
                    blasts.push((target, hit));
                    sizes.push(0.9);
                } else {
                    blasts.push((target, hit));
                    sizes.push((if kind == StrafeRaidKind::A10 { 0.8 } else { 0.7 }));
                }
            }
            if !rockets && k0 < (members.len() as i32) {
                let mut walk: Vec<P> = vec![members[(k0) as usize] - axis * icon_size * 0.9];

                {
                    let v_ = members.skip_(k0);
                    walk.extend(v_)
                };
                walk.push(members[members.len() - 1] + axis * icon_size * 0.7);
                let mut fire_end: f64 = time_at_f(c + axis * (s1 - lead + icon_size * 0.7), speed, axis, t0, start) + 0.02;

                fire_from = time_at_f(c + axis * ((walk[0] - c).dot(axis) - lead), speed, axis, t0, start);
                let mut step: f64 = (if kind == StrafeRaidKind::A10 { 0.045 } else { 0.06 });

                {
                    let mut f: f64 = fire_from;
                    while f <= fire_end {
                        let mut on_track: P = start + axis * ((f - t0) * speed) + axis * lead;

                        let mut aim: P = StrafeRaid::walk(&walk, axis, (on_track - c).dot(axis), c);

                        let mut to: P = aim + m::v((random.next_f64() - 0.5) * icon_size * 0.5, (random.next_f64() - 0.5) * icon_size * 0.5);

                        this.shots.push(StrafeRaidShot {
                            weapon: StrafeRaidWeapon::Gun,
                            fire: f,
                            impact: f + flight,
                            to: to,
                            kill: false,
                        });
                        f += step;
                    }
                }
            }
            t = t0 + run;
            pos = run_end;
            dir = axis;
            alt = run_alt;
            for i in 0..3 {
                this.flares.push((t - 0.3 + (i as f64) * 0.22, m::v(-axis.y, axis.x)));
            }
            let mut climb_end: P = pos + axis * this.span * 2.4;

            let mut p0: P = pos;

            let mut tc: f64 = t;

            let mut climb_alt: f64 = (if kind == StrafeRaidKind::Su35 { 1.0 } else { 0.85 });

            this.path.push(StrafeRaidSegment {
                from: tc,
                to: tc + this.span * 2.4 / speed,
                at: Fun(std::rc::Rc::new({ move |q: f64| p0 + axis * ((q - tc) * speed) })),
                altitude0: run_alt,
                altitude1: climb_alt,
            });
            t += this.span * 2.4 / speed;
            pos = climb_end;
            alt = climb_alt;
            pass += 1;
        }
        this.passes = pass;
        let mut exit: P = m::p(stage.x - this.span * 6.0, stage.y - this.span * 3.0);

        let mut outside: R = stage;

        outside = outside.grow(this.span * 1.5, this.span * 1.5);
        this.steer(&mut t, &mut pos, &mut dir, speed, alt, 1.0, &|p: P, _| (exit, !outside.contains(p)), None, false);
        this.end = t;
        this.blasts = blasts.clone();
        this.blast_sizes = Some(sizes.clone());
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 2.0 });
        this.track = (if kind == StrafeRaidKind::Su35 {
            Some(FlightTrack::new(&|q: f64| this.planned(q).0, 0.3, this.end, 115.0, 112.0, 0.45))
        } else {
            Some(FlightTrack::new(&|q: f64| this.planned(q).0, 0.3, this.end, 85.0, 90.0, 0.5))
        });
        this
    }
    pub fn steer(
        &mut self,
        t: &mut f64,
        pos: &mut P,
        dir: &mut V,
        mut speed: f64,
        mut alt0: f64,
        mut alt1: f64,
        mut steer: &dyn Fn(P, V) -> (P, bool),
        mut land: Option<&dyn Fn(P) -> P>,
        mut dry: bool,
    ) {
        let mut points: Vec<P> = vec![(*pos)];

        let mut hd: f64 = m::atan2((*dir).y, (*dir).x);
        let mut t0: f64 = (*t);

        for guard in 0..120 * 40 {
            let (mut aim, mut done) = steer((*pos), m::v(m::cos(hd), m::sin(hd)));
            if done && guard > 0 {
                break;
            }
            let mut delta: f64 = m::remainder(m::atan2(aim.y - (*pos).y, aim.x - (*pos).x) - hd, 2.0 * m::PI);

            let mut want: f64 = m::clamp(delta * 1.6, -self.turn_rate, self.turn_rate);

            let mut stop: f64 = m::sqrt(2.0 * self.roll_rate * m::abs(delta));

            want = m::clamp(want, -stop, stop);
            self.rate += m::clamp(want - self.rate, -self.roll_rate * STRAFERAID_DT, self.roll_rate * STRAFERAID_DT);
            hd += self.rate * STRAFERAID_DT;
            (*pos) += m::v(m::cos(hd), m::sin(hd)) * speed * STRAFERAID_DT;
            points.push((*pos));
        }
        let mut t1: f64 = t0 + (((points.len() as i32) - 1) as f64) * STRAFERAID_DT;

        let mut list: Vec<P> = points.to_vec();

        if dry {
            (*t) = t1;
            return;
        }
        if land.is_some() {
            let mut n: i32 = m::min((list.len() as i32) - 1, 120);

            for i in 0..=n {
                let mut j: i32 = (list.len() as i32) - 1 - i;

                {
                    let i_ = ((j) as usize) as usize;
                    let v_ = (land.unwrap()(list[(j) as usize]) - list[(j) as usize]) * Fly::smooth(1.0 - (i as f64) / ((n) as f64));
                    list[i_] += v_
                };
            }
            (*pos) = list[list.len() - 1];
        }
        self.path.push(StrafeRaidSegment {
            from: t0,
            to: t1,
            at: Fun(std::rc::Rc::new({
                let list = list.clone();
                move |q: f64| {
                    let mut f: f64 = m::clamp((q - t0) / STRAFERAID_DT, 0.0, ((list.len() as i32) as f64) - 1.001);

                    let mut i: i32 = ((f) as i32);

                    return list[(i) as usize] + (list[(i + 1) as usize] - list[(i) as usize]) * (f - (i as f64));
                }
            })),
            altitude0: alt0,
            altitude1: alt1,
        });
        (*t) = t1;
        (*dir) = m::v(m::cos(hd), m::sin(hd));
    }
    pub fn approach(&mut self, t: &mut f64, pos: &mut P, dir: &mut V, mut start: P, mut axis: V, mut speed: f64, mut alt0: f64, mut alt1: f64, mut dry: bool) {
        let mut radius: f64 = speed / self.turn_rate * 1.35;

        let (mut kinds, mut lengths) = StrafeRaid::dubins((*pos), m::atan2((*dir).y, (*dir).x), start, m::atan2(axis.y, axis.x), radius);
        let mut total: f64 = lengths.sum_();

        if dry {
            (*t) += total / speed;
            return;
        }
        let mut points: Vec<P> = vec![(*pos)];

        let mut h: f64 = m::atan2((*dir).y, (*dir).x);
        let mut step: f64 = speed * STRAFERAID_DT;

        let mut p: P = (*pos);

        for seg in 0..3 {
            let mut left: f64 = lengths[(seg) as usize];

            while left > 1e-9 {
                let mut ds: f64 = m::min(step, left);

                left -= ds;
                if kinds[(seg) as usize] == 0 {
                    p += m::v(m::cos(h), m::sin(h)) * ds;
                } else {
                    let mut k: f64 = (kinds[(seg) as usize] as f64);
                    let mut h1: f64 = h + k * ds / radius;

                    p += m::v(m::sin(h1) - m::sin(h), m::cos(h) - m::cos(h1)) * (radius * k);
                    h = h1;
                }
                if left <= 1e-9 && seg < 2 {
                    continue;
                }
                points.push(p);
            }
        }
        let mut list: Vec<P> = points.to_vec();

        let mut shift: V = start - list[list.len() - 1];

        let mut n: i32 = m::min((list.len() as i32) - 1, 60);

        for i in 0..=n {
            {
                let i_ = (((list.len() as i32) - 1 - i) as usize) as usize;
                let v_ = shift * Fly::smooth(1.0 - (i as f64) / ((n) as f64));
                list[i_] += v_
            };
        }
        let mut t0: f64 = (*t);
        let mut t1: f64 = (*t) + (((list.len() as i32) - 1) as f64) * STRAFERAID_DT;

        self.path.push(StrafeRaidSegment {
            from: t0,
            to: t1,
            at: Fun(std::rc::Rc::new({
                let list = list.clone();
                move |q: f64| {
                    let mut f: f64 = m::clamp((q - t0) / STRAFERAID_DT, 0.0, ((list.len() as i32) as f64) - 1.001);

                    let mut i: i32 = ((f) as i32);

                    return list[(i) as usize] + (list[(i + 1) as usize] - list[(i) as usize]) * (f - (i as f64));
                }
            })),
            altitude0: alt0,
            altitude1: alt1,
        });
        (*t) = t1;
        (*pos) = start;
        (*dir) = axis;
        self.rate = 0.0;
    }
    pub fn dubins(mut a: P, mut ha: f64, mut b: P, mut hb: f64, mut r: f64) -> (Vec<i32>, Vec<f64>) {
        fn mod_f(mut x: f64) -> f64 {
            x %= 2.0 * m::PI;
            return (if x < 0.0 { x + 2.0 * m::PI } else { x });
        }
        let mut dv: V = b - a;

        let mut d: f64 = dv.len() / r;
        let mut th: f64 = m::atan2(dv.y, dv.x);

        let mut al: f64 = mod_f(ha - th);
        let mut be: f64 = mod_f(hb - th);
        let mut sa: f64 = m::sin(al);
        let mut sb: f64 = m::sin(be);
        let mut ca: f64 = m::cos(al);
        let mut cb: f64 = m::cos(be);
        let mut cab: f64 = m::cos(al - be);

        let mut best: (Vec<i32>, f64, Vec<f64>) = (vec![1, 0, 1], f64::MAX, vec![0.0; (3) as usize]);

        fn try_f(mut k1: i32, mut k3: i32, mut tt: f64, mut pp: f64, mut qq: f64, r: f64, best: &mut (Vec<i32>, f64, Vec<f64>)) {
            if (pp).is_nan() || pp < 0.0 {
                return;
            }
            let mut len: f64 = tt + pp + qq;

            if len < (*best).1 {
                (*best) = (vec![k1, 0, k3], len, vec![tt * r, pp * r, qq * r]);
            }
        }
        {
            let mut p2: f64 = 2.0 + d * d - 2.0 * cab + 2.0 * d * (sa - sb);

            if p2 >= 0.0 {
                let mut tmp: f64 = m::atan2(cb - ca, d + sa - sb);

                try_f(1, 1, mod_f(-al + tmp), m::sqrt(p2), mod_f(be - tmp), r, &mut best);
            }
        }
        {
            let mut p2: f64 = 2.0 + d * d - 2.0 * cab + 2.0 * d * (sb - sa);

            if p2 >= 0.0 {
                let mut tmp: f64 = m::atan2(ca - cb, d - sa + sb);

                try_f(-1, -1, mod_f(al - tmp), m::sqrt(p2), mod_f(-be + tmp), r, &mut best);
            }
        }
        {
            let mut p2: f64 = -2.0 + d * d + 2.0 * cab + 2.0 * d * (sa + sb);

            if p2 >= 0.0 {
                let mut pp: f64 = m::sqrt(p2);
                let mut tmp: f64 = m::atan2(-ca - cb, d + sa + sb) - m::atan2(-2.0, pp);

                try_f(1, -1, mod_f(-al + tmp), pp, mod_f(-mod_f(be) + tmp), r, &mut best);
            }
        }
        {
            let mut p2: f64 = d * d - 2.0 + 2.0 * cab - 2.0 * d * (sa + sb);

            if p2 >= 0.0 {
                let mut pp: f64 = m::sqrt(p2);
                let mut tmp: f64 = m::atan2(ca + cb, d - sa - sb) - m::atan2(2.0, pp);

                try_f(-1, 1, mod_f(al - tmp), pp, mod_f(be - tmp), r, &mut best);
            }
        }
        return (best.0.clone(), best.2.clone());
    }
    pub fn run_miss(&self) -> f64 {
        (if (self.shots.len() as i32) == 0 || self.track.is_none() {
            0.0
        } else {
            self.shots.max_by(|s: StrafeRaidShot| (self.track.as_ref().unwrap().at(s.fire) - self.planned(s.fire).0).len()) / self.span
        })
    }
    pub fn mid(mut g: &[P]) -> P {
        m::p(g.average_by(|p: P| p.x), g.average_by(|p: P| p.y))
    }
    pub fn axis(mut g: &[P], mut from: V) -> V {
        let mut c: P = StrafeRaid::mid(g);

        let mut xx: f64 = g.sum_by(|p: P| (p.x - c.x) * (p.x - c.x));
        let mut yy: f64 = g.sum_by(|p: P| (p.y - c.y) * (p.y - c.y));
        let mut xy: f64 = g.sum_by(|p: P| (p.x - c.x) * (p.y - c.y));

        let mut axis: V = Default::default();

        if (g.len() as i32) < 2 || xx + yy < 1.0 {
            axis = (if from.len2() > 1.0 { from } else { m::v(-1.0, 0.0) });
        } else {
            let mut angle: f64 = 0.5 * m::atan2(2.0 * xy, xx - yy);

            axis = m::v(m::cos(angle), m::sin(angle));
        }
        axis = axis.norm();
        if (axis).dot(from) < 0.0 {
            axis = -axis;
        }
        return axis;
    }
    pub fn walk(mut walk: &[P], mut axis: V, mut s: f64, mut c: P) -> P {
        fn s_f(mut p: P, axis: V, c: P) -> f64 {
            (p - c).dot(axis)
        }
        if s <= s_f(walk[0], axis, c) {
            return walk[0];
        }
        for i in 1..(walk.len() as i32) {
            let mut a: f64 = s_f(walk[(i - 1) as usize], axis, c);
            let mut b: f64 = s_f(walk[(i) as usize], axis, c);

            if s <= b {
                return walk[(i - 1) as usize] + (walk[(i) as usize] - walk[(i - 1) as usize]) * (if b - a > 1e-6 { (s - a) / (b - a) } else { 1.0 });
            }
        }
        return walk[walk.len() - 1];
    }
    pub fn gather(mut icons: &[P], mut r: f64) -> Vec<Vec<P>> {
        let mut open: Vec<P> = icons.to_vec();

        let mut result: Vec<Vec<P>> = Vec::new();

        while (open.len() as i32) > 0 {
            let mut seed: P = open.order_by_desc(|c: P| open.count_(|o: P| (o - c).len() <= r)).first_();

            let mut members: Vec<P> = open.where_(|o: P| (o - seed).len() <= r);

            result.push(members.clone());
            open.remove_all_(|a_: P| members.contains(&a_));
        }
        return result.clone();
    }
    pub fn hermite(mut from: f64, mut to: f64, mut a: P, mut da: V, mut b: P, mut db: V, mut alt0: f64, mut alt1: f64) -> StrafeRaidSegment {
        StrafeRaidSegment {
            from: from,
            to: to,
            at: Fun(std::rc::Rc::new({
                move |q: f64| {
                    let mut k: f64 = m::clamp((q - from) / m::max(1e-6, to - from), 0.0, 1.0);
                    let mut k2: f64 = k * k;
                    let mut k3: f64 = k2 * k;

                    return ((a).v() * (2.0 * k3 - 3.0 * k2 + 1.0) + da * (k3 - 2.0 * k2 + k) + (b).v() * (-2.0 * k3 + 3.0 * k2) + db * (k3 - k2)).p();
                }
            })),
            altitude0: alt0,
            altitude1: alt1,
        }
    }
    pub fn state(&self, mut t: f64) -> (P, f64) {
        let (mut p, mut alt) = self.planned(t);
        return (self.track.as_ref().map(|v1| v1.at(t)).unwrap_or(p), alt);
    }
    pub fn planned(&self, mut t: f64) -> (P, f64) {
        for mut s in self.path.iter().cloned() {
            if t <= s.to {
                let mut k: f64 = Fly::smooth((m::max(t, s.from) - s.from) / m::max(1e-6, s.to - s.from));

                return ((s.at)(m::max(t, s.from)), s.altitude0 + (s.altitude1 - s.altitude0) * k);
            }
        }
        return ((self.path[self.path.len() - 1].at)(self.path[self.path.len() - 1].to), self.path[self.path.len() - 1].altitude1);
    }
    pub fn plane_at(&self, mut t: f64) -> P {
        self.state(t).0
    }
    pub fn heading_at(&self, mut t: f64) -> f64 {
        if self.track.is_some() {
            return self.track.as_ref().unwrap().heading(t);
        }
        let mut a: P = self.state(t - 0.02).0;

        let mut b: P = self.state(t + 0.02).0;

        return m::atan2(b.y - a.y, b.x - a.x);
    }
    pub fn muzzle(&self, mut w: StrafeRaidWeapon, mut t: f64, mut index: i32) -> P {
        let mut at: P = self.state(t).0;

        let mut h: f64 = self.heading_at(t);

        let mut offset: V = (match w {
            StrafeRaidWeapon::Gun => {
                (if self.kind == StrafeRaidKind::A10 {
                    m::v(51.0, -0.6)
                } else {
                    (if self.kind == StrafeRaidKind::Su35 { m::v(20.0, -9.0) } else { m::v(36.0, -3.2) })
                })
            }
            StrafeRaidWeapon::Missile => {
                (match self.kind {
                    StrafeRaidKind::A10 => m::v(12.0, -35.0),
                    StrafeRaidKind::Su35 => m::v(-6.0, (if index % 2 == 0 { -16.0 } else { 16.0 })),
                    _ => m::v(-4.0, (if index % 2 == 0 { -4.0 } else { 4.0 })),
                })
            }
            StrafeRaidWeapon::Bomb => m::v(-8.0, (if index % 2 == 0 { -1.5 } else { 1.5 })),
            _ => m::v(10.0, (if index % 2 == 0 { 19.0 } else { 24.5 }) * (if index % 4 < 2 { -1.0 } else { 1.0 })),
        });

        return at + Fly::rot(offset * self.u, h);
    }
}

impl Attack for StrafeRaid {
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
        for mut s in self.shots.iter().cloned() {
            if t < s.fire {
                continue;
            }
            if t >= s.impact {
                if s.weapon == StrafeRaidWeapon::Gun && t - s.impact < 0.5 {
                    Planes::gun_hit(dc, s.to, t - s.impact, self.u * 1.6);
                } else if s.weapon == StrafeRaidWeapon::Rocket && !s.kill && t - s.impact < 0.5 {
                    Planes::gun_hit(dc, s.to, t - s.impact, self.u * 2.6);
                }
            }
        }
        let mut n: i32 = 0;

        for mut s in self.shots.iter().cloned() {
            n += 1;
            if t < s.fire || t >= s.impact {
                continue;
            }
            let mut k: f64 = (t - s.fire) / (s.impact - s.fire);

            let mut from: P = self.muzzle(s.weapon, s.fire, n);

            let mut head: P = from + (s.to - from) * k;

            match s.weapon {
                StrafeRaidWeapon::Gun => {
                    Planes::tracer(dc, from + (s.to - from) * m::max(0.0, k - 0.4), head, self.u * 1.3);
                }
                StrafeRaidWeapon::Rocket => {
                    Planes::rocket(dc, from, head, self.u * 1.4, t);
                }
                StrafeRaidWeapon::Missile => {
                    let mut d: V = s.to - from;

                    Planes::rocket(dc, from, head, self.u * 1.2, t);
                    if self.kind == StrafeRaidKind::Su35 {
                        Planes::kh29(dc, head, m::atan2(d.y, d.x), self.per_meter * 3.9 / 100.0 * 1.9, true);
                    } else {
                        Planes::maverick(dc, head, m::atan2(d.y, d.x), self.u);
                    }
                }
                StrafeRaidWeapon::Bomb => {
                    let mut db: V = s.to - from;

                    let mut glide: P = from + db * (k * k * 0.35 + k * 0.65);

                    Planes::kab500(dc, glide, m::atan2(db.y, db.x), self.per_meter * 3.05 / 100.0 * (2.0 - 0.7 * k));
                }
                _ => {}
            }
        }
        let (mut p, mut alt) = self.state(t);
        if t >= 0.3 && t <= self.end {
            let mut heading: f64 = self.heading_at(t);

            if self.kind == StrafeRaidKind::A10 {
                let mut fired: i32 = self.shots.count_(|s: StrafeRaidShot| s.weapon == StrafeRaidWeapon::Missile && s.fire <= t);

                Planes::a10(dc, p, heading, self.u, alt, t, 2 - fired);
            } else if self.kind == StrafeRaidKind::Su35 {
                Planes::su35(dc, p, heading, self.u, alt, t, (if alt > 0.8 { 0.7 } else { 0.3 }));
            } else {
                let mut total: i32 = m::max(1, self.shots.count_(|s: StrafeRaidShot| s.weapon == StrafeRaidWeapon::Rocket));

                Planes::su25(
                    dc,
                    p,
                    heading,
                    self.u,
                    alt,
                    t,
                    1.0 - (self.shots.count_(|s: StrafeRaidShot| s.weapon == StrafeRaidWeapon::Rocket && s.fire <= t) as f64) / ((total) as f64),
                );
            }
            if self.shots.any_(|s: StrafeRaidShot| s.weapon == StrafeRaidWeapon::Gun && t >= s.fire && t - s.fire < 0.04) {
                Soft::draw(
                    dc,
                    &*STRAFERAID_FLASH,
                    self.muzzle(StrafeRaidWeapon::Gun, t, 0) + Fly::rot(m::v(2.5, 0.0) * self.u, heading),
                    7.0 * self.u,
                    5.0 * self.u,
                    0.95,
                    64,
                );
            }
        }
        for (mut when, mut side) in self.flares.iter().cloned() {
            let mut age: f64 = t - when;
            let mut life: f64 = 1.5;

            if age < 0.0 || age > life {
                continue;
            }
            let mut origin: P = self.state(when).0;

            let mut back: V = origin - self.state(when - 0.05).0;

            back = back.norm();
            for mut s in vec![-1.0, 1.0] {
                let mut at: P = origin + side * s * (self.span * 0.5 * Fly::ease_out(age / 0.8)) + back * (self.span * 0.6 * age);

                Planes::flare(dc, origin, at, self.u * 1.2, age, life);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum StrafeRaidKind {
    #[default]
    A10,
    Su25,
    Su35,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum StrafeRaidWeapon {
    #[default]
    Gun,
    Rocket,
    Missile,
    Bomb,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StrafeRaidShot {
    pub weapon: StrafeRaidWeapon,
    pub fire: f64,
    pub impact: f64,
    pub to: P,
    pub kill: bool,
}

#[derive(Clone)]
pub struct StrafeRaidSegment {
    pub from: f64,
    pub to: f64,
    pub at: Fun<dyn Fn(f64) -> P>,
    pub altitude0: f64,
    pub altitude1: f64,
}
