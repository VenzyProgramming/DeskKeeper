use super::*;

pub static PLANES_FOXHOUND_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::both(
        "M45.8,0 C45.6,0.2 45.4,0.3 45.1,0.35 C44.6,0.6 44.2,0.78 43.7,0.84 C43.1,1.0 42.7,1.1 42.3,1.19 L40.9,1.54 L39.5,1.89 L38.1,2.1 L36.7,2.38 L35.3,2.52 L33.2,2.81 L31.8,2.95 L30.4,3.09 L20.2,3.09 L20.2,7.2 C20.1,7.6 19.6,7.78 19,7.78 L17.7,7.78 L17,7.55 L1.6,7.36 L-1.9,8.63 L-5.4,9.89 L-6.8,10.6 L-7.6,7.2 L-32.9,7.29 L-44.9,6.6 L-50,6.2 L-50,0 Z",
    )
});
pub static PLANES_FOXHOUND_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-6.8,10.6 L-23.1,29.73 L-32.9,29.73 L-33.2,29.5 L-29.7,7.08 L-7.6,7.2 Z"));
pub static PLANES_FOXHOUND_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-32.9,7.29 L-47.5,19.07 L-50.3,16.9 L-44.9,6.6 Z"));
pub static PLANES_FOXHOUND_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-19.4,4.5 L-36,3.9 L-46.8,3.9 L-48.2,4.6 L-46.8,5.6 L-36,5.6 Z"));
pub static PLANES_FOXHOUND_GAP: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M20.2,3.09 L17.4,3.09 L17.4,3.5 L20.2,3.5 Z M20.2,3.5 L19.9,3.5 L19.9,7.3 L20.2,7.2 Z"));
pub static PLANES_FOXHOUND_NOZZLES: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-46.1,0.5 L-50,0.5 L-50,6.2 L-46.1,6.5 Z"));
pub static PLANES_FOXHOUND_CANOPY: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M29.7,0 C29.2,1.2 28.4,1.75 27,1.8 L11,1.8 C10,1.6 9.4,1 9.3,0 Z"));
pub static PLANES_FOXHOUND_PANES: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M29.3,0 C28.9,1 28.3,1.45 27.4,1.5 L27.4,0 Z M26.8,0 L26.8,1.55 L20.6,1.55 L20.6,0 Z M18.4,0 L18.4,1.5 L12,1.5 C11.6,1.2 11.4,0.7 11.3,0 Z"));
pub static PLANES_FOXHOUND_SEAMS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M32,3 L32,-3 M17,5.4 L1.6,5.4 M17,-5.4 L1.6,-5.4 M9,1.2 L-44,1.2 M9,-1.2 L-44,-1.2 M-8,10.9 L-24.2,29.6 M-8,-10.9 L-24.2,-29.6 M-26.6,7.4 L-30.4,29.4 M-26.6,-7.4 L-30.4,-29.4 M-18,7.2 L-18,3.4 M-18,-7.2 L-18,-3.4 M-36,9.6 L-46.4,17.8 M-36,-9.6 L-46.4,-17.8 M-46.1,3.5 L-50,3.4 M-46.1,-3.5 L-50,-3.4 M22,1.8 L22,-1.8 M15,1.8 L15,-1.8",
    )
});
pub static PLANES_FOXHOUND_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#9AAAB6"));
pub static PLANES_FOXHOUND_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8D9DA9"));
pub static PLANES_FOXHOUND_RADOME: LazyLock<Brush> = LazyLock::new(|| Fly::b("#4D565C"));
pub static PLANES_FOXHOUND_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2F3438"));
pub static PLANES_FOXHOUND_GLASS: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5E7889"));
pub static PLANES_FOXHOUND_GLARE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#15181A"));
pub static PLANES_FOXHOUND_FIN: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8494A0"));
pub static PLANES_FOXHOUND_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#5C6A75", 0.3));
pub static PLANES_FOXHOUND_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#7C8B97", 0.2));
pub static PLANES_FOXHOUND_PROBE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3A4046", 0.35));
pub static PLANES_FOXHOUND_SHINE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#9FB8C8", 0.35));
pub static PLANES_STAR_RED: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C8302C"));
pub static PLANES_STAR_WHITE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#F4F4F2"));
pub static PLANES_KINZHAL_HULL: LazyLock<Geometry> = LazyLock::new(|| Planes::solid(&Fly::both("M50,0 C49.2,0.9 47,2.9 43,4.7 C39,6.1 36,6.75 33,6.9 L-24,6.9 L-24,0 Z")));
pub static PLANES_KINZHAL_CONE: LazyLock<Geometry> = LazyLock::new(|| Planes::solid(&Fly::both("M50,0 C49.2,0.9 47,2.9 43,4.7 C39,6.1 36,6.75 33,6.9 L33,0 Z")));
pub static PLANES_KINZHAL_TIP: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M50,0 C49.6,0.5 48.9,1.2 47.6,1.9 L47.6,0 Z"));
pub static PLANES_KINZHAL_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-5,6.9 L-17,17 L-21.5,17 L-24,6.9 Z"));
pub static PLANES_KINZHAL_FLAPS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-19.6,9.2 L-20.8,16.9 L-21.5,17 L-22.4,10.6 Z"));
pub static PLANES_KINZHAL_FAIRING: LazyLock<Geometry> = LazyLock::new(|| Planes::solid(&Fly::both("M-24,6.9 L-45,6.7 C-47.5,6.3 -49.3,5.2 -50,3.6 L-50,0 L-24,0 Z")));
pub static PLANES_KINZHAL_NOZZLE: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-24,4.6 L-26.6,4 L-26.6,0 L-24,0 Z"));
pub static PLANES_KINZHAL_RINGS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M33,6.9 L33,-6.9 M18,6.9 L18,-6.9 M17.2,6.9 L17.2,-6.9 M3,6.9 L3,-6.9 M-11,6.9 L-11,-6.9 M-23.4,6.9 L-23.4,-6.9"));
pub static PLANES_KINZHAL_RACEWAY: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M31,-5.1 L-21,-5.1 L-21,-4.2 L31,-4.2 Z"));
pub static PLANES_KINZHAL_STENCIL: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M12,1.6 L8,1.6 L8,2.3 L12,2.3 Z M12,3 L9.5,3 L9.5,3.6 L12,3.6 Z M-2,-1.8 L-7,-1.8 L-7,-1.2 L-2,-1.2 Z"));
pub static PLANES_KINZHAL_BODY: LazyLock<Brush> = LazyLock::new(|| Planes::round("#7C8388", "#E2E6E8", "#B9BFC3", 6.9));
pub static PLANES_KINZHAL_NOSE: LazyLock<Brush> = LazyLock::new(|| Planes::round("#5D6469", "#B4BBBF", "#8E959A", 6.9));
pub static PLANES_KINZHAL_TAIL: LazyLock<Brush> = LazyLock::new(|| Planes::round("#5F666B", "#A7AEB2", "#858C91", 6.9));
pub static PLANES_KINZHAL_FIN: LazyLock<Brush> = LazyLock::new(|| Fly::b("#9AA1A6"));
pub static PLANES_KINZHAL_FLAP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#868D92"));
pub static PLANES_KINZHAL_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3A3F43"));
pub static PLANES_KINZHAL_RACE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#A3AAAE"));
pub static PLANES_KINZHAL_INK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3236"));
pub static PLANES_KINZHAL_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#5F6669", 0.5));
pub static PLANES_KINZHAL_RING: LazyLock<Pen> = LazyLock::new(|| Fly::p("#6E757A", 0.35));
pub static PLANES_KINZHAL_LEAD: LazyLock<Pen> = LazyLock::new(|| Fly::p("#E4E8EA", 0.45));
pub static PLANES_PLASMA: LazyLock<Brush> = LazyLock::new(|| Art::glow("#C0FF9EE8"));
pub static PLANES_PLASMA_CORE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FFF2FA"));
pub static PLANES_BURNER: LazyLock<Brush> = LazyLock::new(|| Art::glow("#B0FF8A2A"));
pub static PLANES_BURNER_CORE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FFE7B0"));
pub static PLANES_GLASS_GLINT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#70E8F2FF"));
impl Planes {
    pub fn mi_g31(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut kinzhal: bool, mut burner: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_FOXHOUND_WING, &*PLANES_FOXHOUND_TAIL, &*PLANES_FOXHOUND_BODY]);
        dc.push_transform(Fly::frame(at, heading, u));
        if burner > 0.02 {
            for mut y in vec![-3.4, 3.4] {
                Soft::draw(dc, &*PLANES_BURNER, m::p(-54.0 - 4.0 * burner, y), 7.0 * burner + 2.0, 2.6, 0.85 * burner, 64);
                Soft::draw(dc, &*PLANES_BURNER_CORE, m::p(-51.5, y), 3.0 * burner + 1.0, 1.6, burner, 64);
            }
        }
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_SHADE), Some(&*PLANES_FOXHOUND_EDGE), &*PLANES_FOXHOUND_TAIL);
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_SHADE), Some(&*PLANES_FOXHOUND_EDGE), &*PLANES_FOXHOUND_WING);
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_TOP), Some(&*PLANES_FOXHOUND_EDGE), &*PLANES_FOXHOUND_BODY);
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_DARK), Some(&*PLANES_FOXHOUND_EDGE), &*PLANES_FOXHOUND_NOZZLES);
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_DARK), None, &*PLANES_FOXHOUND_GAP);
        dc.draw_geometry(None, Some(&*PLANES_FOXHOUND_SEAM), &*PLANES_FOXHOUND_SEAMS);
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_FIN), Some(&*PLANES_FOXHOUND_EDGE), &*PLANES_FOXHOUND_FINS);
        dc.push_clip(&Geometry::rect(m::r(32.0, -5.0, 15.0, 10.0)));
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_RADOME), None, &*PLANES_FOXHOUND_BODY);
        dc.pop();
        dc.draw_line(&*PLANES_FOXHOUND_PROBE, m::p(45.8, 0.0), m::p(50.0, 0.0));
        dc.draw_rectangle(Some(&*PLANES_FOXHOUND_DARK), None, m::r(46.3, -0.6, 0.4, 1.2));
        dc.draw_rectangle(Some(&*PLANES_FOXHOUND_GLARE), None, m::r(29.4, -2.9, 2.6, 5.8));
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_TOP), Some(&*PLANES_FOXHOUND_EDGE), &*PLANES_FOXHOUND_CANOPY);
        dc.draw_geometry(Some(&*PLANES_FOXHOUND_GLASS), None, &*PLANES_FOXHOUND_PANES);
        dc.draw_line(&*PLANES_FOXHOUND_SHINE, m::p(26.0, -0.9), m::p(21.5, -0.9));
        dc.draw_line(&*PLANES_FOXHOUND_SHINE, m::p(17.6, -0.9), m::p(13.0, -0.9));
        for mut s in vec![-1.0, 1.0] {
            Planes::star(dc, m::p(-21.0, s * 21.0), 3.2, Some(&*PLANES_STAR_WHITE));
            Planes::star(dc, m::p(-21.0, s * 21.0), 2.6, None);
        }
        dc.pop();
    }
    pub fn star(mut dc: &Dc, mut c: P, mut r: f64, mut fill: Option<&Brush>) {
        let mut g: Geometry = Geometry::open_new();

        {
            let mut o: Geometry = g.open();
            for i in 0..10 {
                let mut a: f64 = -m::PI / 2.0 + (i as f64) * m::PI / 5.0;
                let mut rr: f64 = (if i % 2 == 0 { r } else { r * 0.42 });

                let mut p: P = m::p(c.x + m::cos(a) * rr, c.y + m::sin(a) * rr);

                if i == 0 {
                    o.begin_figure(p, true, true);
                } else {
                    o.line_to(p, true, false);
                }
            }
        }

        dc.draw_geometry(Some(&fill.cloned().unwrap_or_else(|| PLANES_STAR_RED.clone())), None, &g);
    }
    pub fn kinzhal(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut burning: bool, mut plasma: f64, mut t: f64, mut fairing: bool) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_KINZHAL_HULL, &*PLANES_KINZHAL_FINS]);
        dc.push_transform(Fly::frame(at, heading, u));
        if burning {
            let mut flicker: f64 = 0.85 + 0.15 * m::sin(t * 47.0);

            Soft::draw(dc, &*PLANES_BURNER, m::p(-46.0, 0.0), 24.0 * flicker, 9.0, 0.9, 64);
            Soft::draw(dc, &*PLANES_BURNER_CORE, m::p(-31.0, 0.0), 8.0, 4.6, 1.0, 64);
        }
        if plasma > 0.02 {
            Soft::draw(dc, &*PLANES_PLASMA, m::p(18.0, 0.0), 70.0, 22.0, 0.7 * plasma, 64);
            Soft::draw(dc, &*PLANES_PLASMA_CORE, m::p(48.0, 0.0), 16.0, 11.0, plasma, 64);
        }
        dc.draw_geometry(Some(&*PLANES_KINZHAL_FIN), Some(&*PLANES_KINZHAL_EDGE), &*PLANES_KINZHAL_FINS);
        dc.draw_geometry(Some(&*PLANES_KINZHAL_FLAP), None, &*PLANES_KINZHAL_FLAPS);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_line(&*PLANES_KINZHAL_LEAD, m::p(-5.4, 7.3 * s), m::p(-16.8, 16.6 * s));
        }
        if fairing {
            dc.draw_geometry(Some(&*PLANES_KINZHAL_TAIL), Some(&*PLANES_KINZHAL_EDGE), &*PLANES_KINZHAL_FAIRING);
        } else {
            dc.draw_geometry(Some(&*PLANES_KINZHAL_DARK), Some(&*PLANES_KINZHAL_EDGE), &*PLANES_KINZHAL_NOZZLE);
        }
        dc.draw_geometry(Some(&*PLANES_KINZHAL_BODY), Some(&*PLANES_KINZHAL_EDGE), &*PLANES_KINZHAL_HULL);
        dc.draw_geometry(Some(&*PLANES_KINZHAL_NOSE), None, &*PLANES_KINZHAL_CONE);
        dc.draw_geometry(Some(&*PLANES_KINZHAL_DARK), None, &*PLANES_KINZHAL_TIP);
        dc.draw_geometry(Some(&*PLANES_KINZHAL_RACE), Some(&*PLANES_KINZHAL_RING), &*PLANES_KINZHAL_RACEWAY);
        dc.draw_geometry(None, Some(&*PLANES_KINZHAL_RING), &*PLANES_KINZHAL_RINGS);
        if fairing {
            dc.draw_line(&*PLANES_KINZHAL_RING, m::p(-38.0, 6.8), m::p(-38.0, -6.8));
        }
        dc.pop();
    }
    pub fn kinzhal_fairing_part(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_KINZHAL_FAIRING]);
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_KINZHAL_TAIL), Some(&*PLANES_KINZHAL_EDGE), &*PLANES_KINZHAL_FAIRING);
        dc.pop();
    }
}

pub static KINZHALRAID_TRAIL_WIDE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#30F2F2F5", 7.0));
pub static KINZHALRAID_TRAIL_CORE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#90FFFFFF", 1.8));
pub static KINZHALRAID_IMPACT_FLASH: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F8FFFFF4"));
pub static KINZHALRAID_IMPACT_FIRE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FFB050"));
pub static KINZHALRAID_SHOCK_RING: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E8FFFFFF"));
pub static KINZHALRAID_DUST_RING: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B08A7A66"));
pub static KINZHALRAID_DIVE_SHADOW: LazyLock<Brush> = LazyLock::new(|| Art::glow("#58000000"));
#[derive(Clone, Default, PartialEq)]
pub struct KinzhalRaid {
    pub sorties: Vec<KinzhalRaidSortie>,
    pub span: f64,
    pub u: f64,
    pub mu: f64,
    pub speed: f64,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
}

impl KinzhalRaid {
    pub fn new(mut stage: R, mut targets: &[P], mut icon_size: f64, mut screens: Option<&[R]>) -> Self {
        let mut this = Self::default();
        this.span = Scale::per_meter(icon_size) * 22.69;
        this.u = this.span / 100.0;
        this.mu = Scale::per_meter(icon_size) * 7.2 / 100.0;
        let mut wide: f64 = (if screens.is_some_and(|l_| !l_.is_empty()) { screens.unwrap().max_by(|r: R| r.w) } else { stage.w });

        this.speed = m::max(wide * 0.3, this.span * 4.0);
        let (mut aims, mut radius) = (if (targets.len() as i32) > 0 { Attacks::groups(targets, icon_size, 4) } else { (Vec::new(), 0.0) });
        this.reach = radius + icon_size * 0.6;
        let mut rnd: Random = Random::new(31);

        let mut t: f64 = 0.3;

        let mut blasts: Vec<(P, f64)> = Vec::new();

        for mut target in aims.order_by(|a: P| a.x) {
            let mut screen: R = screens.map(|v1| v1.first_orby(|r: R| r.contains(target))).unwrap_or(stage);

            if screen.is_empty() {
                screen = stage;
            }
            let mut from_right: bool = target.x < screen.x + screen.w * 0.5;

            let mut lane: f64 = m::clamp(
                target.y + (if rnd.next_f64() < 0.5 { -1.0 } else { 1.0 }) * icon_size * (2.0 + rnd.next_f64() * 2.0),
                screen.y + this.span * 0.6,
                screen.bottom() - this.span * 0.6,
            );

            let mut from: P = m::p((if from_right { screen.right() + this.span * 2.0 } else { screen.x - this.span * 2.0 }), lane);

            let mut dir: V = m::v((if from_right { -1.0 } else { 1.0 }), 0.0);

            let mut lead: f64 = m::min(screen.w * 0.62, m::abs(target.x - from.x) - this.span * 2.5);

            let mut release_x: f64 = target.x - dir.x * lead;

            let mut enter: f64 = t;
            let mut release: f64 = enter + m::abs(release_x - from.x) / this.speed;

            let mut turn_sign: f64 = (if lane < stage.y + stage.h / 2.0 { -1.0 } else { 1.0 });

            fn plan_f(mut q: f64, this: &KinzhalRaid, from: P, dir: V, enter: f64, release: f64, turn_sign: f64) -> P {
                let mut d: f64 = (q - enter) * this.speed;
                let mut straight: f64 = (release + 0.6 - enter) * this.speed;

                if d <= straight {
                    return from + dir * d;
                }
                let mut r: f64 = this.speed / (22.0 * m::PI / 180.0);
                let mut a0: f64 = m::atan2(dir.y, dir.x);
                let mut arc: f64 = m::min(d - straight, r * 1.2);

                let mut start: P = from + dir * straight;

                let mut center: P = start + Fly::rot(dir, turn_sign * m::PI / 2.0) * r;

                let mut a: f64 = a0 - turn_sign * m::PI / 2.0 + turn_sign * arc / r;

                let mut on_arc: P = center + m::v(m::cos(a), m::sin(a)) * r;

                if d - straight <= r * 1.2 {
                    return on_arc;
                }
                let mut h: f64 = a0 + turn_sign * 1.2;

                return on_arc + m::v(m::cos(h), m::sin(h)) * (d - straight - r * 1.2);
            }
            let mut gone: f64 = release + 0.6 + (stage.w + stage.h) / this.speed;

            let mut track: FlightTrack = FlightTrack::new(&|a_: f64| plan_f(a_, &this, from, dir, enter, release, turn_sign), enter, gone, 60.0, 45.0, 0.4);

            let mut drop: P = track.at(release);

            let mut ignite: f64 = release + 0.4;

            let mut flight: f64 = 2.4 + (target - drop).len() / m::max(1.0, stage.w * 1.4);

            this.sorties.push(KinzhalRaidSortie {
                track: track.clone(),
                enter: enter,
                release: release,
                ignite: ignite,
                impact: ignite + flight,
                drop: drop,
                dir: dir,
                target: target,
                seed: rnd.next_f64(),
            });
            blasts.push((target, ignite + flight));
            t += 2.2;
        }
        let mut sizes: Vec<f64> = blasts.select(|_| 1.9);

        for mut icon in targets.iter().cloned() {
            let mut nearest: (P, f64) = blasts.order_by(|b: (P, f64)| (b.0 - icon).len2()).first_or();

            let mut d: f64 = (nearest.0 - icon).len();

            if (blasts.len() as i32) == 0 || d < icon_size * 0.3 {
                continue;
            }
            blasts.push((icon, nearest.1 + 0.08 + d / (icon_size * 30.0)));
            sizes.push(0.55);
        }
        this.blasts = blasts.clone();
        this.blast_sizes = Some(sizes.clone());
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 2.0 });
        this.end = m::max(
            this.last_impact + 0.5,
            (if (this.sorties.len() as i32) > 0 {
                this.sorties.max_by(|s: KinzhalRaidSortie| s.release + 0.6 + 4.5)
            } else {
                2.0
            }),
        );
        this
    }
    pub fn missile_at(&self, mut s: &KinzhalRaidSortie, mut t: f64) -> (P, f64, f64, bool, f64, f64) {
        let mut v: V = s.dir * self.speed;

        if t < s.ignite {
            let mut k: f64 = t - s.release;

            return (s.drop + v * k * 0.95, m::atan2(s.dir.y, s.dir.x), 0.9 - 0.25 * k, false, 0.0, 1.0);
        }
        let mut start: P = s.drop + v * (s.ignite - s.release) * 0.95;

        let mut q: f64 = m::clamp((t - s.ignite) / (s.impact - s.ignite), 0.0, 1.0);

        let mut over: f64 = 0.62;

        let mut horizontal: f64 = Fly::smooth(m::min(1.0, q / 0.93));

        let mut c1: P = start + s.dir * m::min((s.target - start).len() * 0.45, self.speed * 0.6);

        let mut p: P = Fly::bez(start, c1, s.target, horizontal);

        let mut pb: P = Fly::bez(start, c1, s.target, m::max(0.0, m::min(horizontal, 0.995) - 0.01));

        let mut heading: f64 = (if (p - pb).len2() > 1e-6 {
            m::atan2(p.y - pb.y, p.x - pb.x)
        } else {
            m::atan2(s.target.y - start.y, s.target.x - start.x)
        });

        let mut alt: f64 = (if q < 0.4 {
            0.65 + 0.95 * Fly::smooth(q / 0.4)
        } else {
            (if q < over {
                1.6 - 0.15 * Fly::smooth((q - 0.4) / (over - 0.4))
            } else {
                1.45 * (1.0 - Fly::ease_in((q - over) / (1.0 - over)))
            })
        });

        let mut plasma: f64 = Fly::smooth((q - 0.3) / 0.25);

        let mut pitch: f64 = 1.0 - 0.7 * Fly::smooth((q - over) / 0.25);

        return (p, heading, alt, q < 0.62, plasma, pitch);
    }
}

impl Attack for KinzhalRaid {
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
        for mut s in self.sorties.iter().cloned() {
            if t >= s.ignite && t < s.impact {
                let mut trail: Geometry = Geometry::open_new();

                {
                    let mut g: Geometry = trail.open();
                    let mut first: bool = true;

                    {
                        let mut q: f64 = m::max(s.ignite, t - 1.1);
                        while q <= t {
                            let mut p: P = self.missile_at(&s, q).0;

                            if first {
                                g.begin_figure(p, false, false);
                                first = false;
                            } else {
                                g.line_to(p, true, true);
                            }
                            q += 0.03;
                        }
                    }
                }

                dc.draw_geometry(None, Some(&*KINZHALRAID_TRAIL_WIDE), &trail);
                dc.draw_geometry(None, Some(&*KINZHALRAID_TRAIL_CORE), &trail);
            }
            if t >= s.ignite && t < s.ignite + 1.4 {
                let mut k: f64 = t - s.ignite;

                let mut at: P = s.drop + s.dir * self.speed * ((s.ignite - s.release) * 0.95 + k * 0.45) - s.dir * self.mu * 30.0;

                Planes::kinzhal_fairing_part(dc, at, m::atan2(s.dir.y, s.dir.x) + k * 3.2, self.mu * (1.0 - 0.3 * k), 0.55 - 0.35 * k);
            }
            if t >= s.release && t < s.impact {
                let (mut pos, mut heading, mut alt, mut burning, mut plasma, mut pitch) = self.missile_at(&s, t);
                let mut size: f64 = self.mu * 1.55 * (0.8 + 0.35 * alt);

                if pitch < 0.98 {
                    let mut lift: f64 = alt * 100.0 * size;

                    Soft::draw(
                        dc,
                        &*KINZHALRAID_DIVE_SHADOW,
                        pos + m::v(lift * 0.16, lift * 0.26),
                        size * 40.0 * pitch + size * 8.0,
                        size * 9.0,
                        0.9,
                        64,
                    );
                    dc.push_transform(Mat::shift(pos.x, pos.y));
                    dc.push_transform(Mat::turn(heading * 180.0 / m::PI));
                    dc.push_transform(Mat::scale(pitch, 1.0));
                    Planes::kinzhal(dc, m::p(0.0, 0.0), 0.0, size, 0.0, burning, plasma, t + s.seed, false);
                    dc.pop();
                    dc.pop();
                    dc.pop();
                } else {
                    Planes::kinzhal(dc, pos, heading, size, alt, burning, plasma, t + s.seed, t < s.ignite);
                }
            }
            if t >= s.impact && t < s.impact + 0.9 {
                let mut k: f64 = (t - s.impact) / 0.9;

                Soft::draw(
                    dc,
                    &*KINZHALRAID_IMPACT_FLASH,
                    s.target,
                    self.reach * (0.5 + 0.6 * k),
                    self.reach * (0.5 + 0.6 * k),
                    m::max(0.0, 1.0 - k * 3.0),
                    64,
                );
                Soft::draw(dc, &*KINZHALRAID_IMPACT_FIRE, s.target, self.reach * 0.45, self.reach * 0.45, m::max(0.0, 0.9 - k * 1.4), 64);
                let mut ring: f64 = self.reach * (0.3 + 1.1 * Fly::ease_out(k));

                dc.draw_ellipse(None, Some(&Soft::fade_pen(&*KINZHALRAID_SHOCK_RING, 2.4 + 3.0 * (1.0 - k), 0.9 * (1.0 - k))), s.target, ring, ring);
                let mut dust: f64 = self.reach * (0.2 + 0.8 * Fly::ease_out(k));

                dc.draw_ellipse(
                    None,
                    Some(&Soft::fade_pen(&*KINZHALRAID_DUST_RING, self.reach * 0.25 * (1.0 - k * 0.5), 0.6 * (1.0 - k))),
                    s.target,
                    dust,
                    dust,
                );
            }
            if t >= s.enter && t <= s.release + 6.0 {
                let mut at: P = s.track.at(t);

                let mut h: f64 = s.track.heading(t);

                let mut burner: f64 = (if t > s.release + 0.3 { Fly::smooth((t - s.release - 0.3) / 0.4) } else { 0.35 });

                Planes::mi_g31(dc, at, h, self.u, 1.1, t, t < s.release, burner);
            }
        }
    }
}

#[derive(Clone, PartialEq, Default)]
pub struct KinzhalRaidSortie {
    pub track: FlightTrack,
    pub enter: f64,
    pub release: f64,
    pub ignite: f64,
    pub impact: f64,
    pub drop: P,
    pub dir: V,
    pub target: P,
    pub seed: f64,
}

pub static PLANES_HUNTER_BODY: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M50,0 L-41.8,68.6 L-55.8,68.6 L-61.8,64.0 L-30.4,25.3 L-49.8,5.7 L-34.5,5.5 L-34.5,0 Z"));
pub static PLANES_HUNTER_MID: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M39.2,8 L20.4,22 L14,17 L28,6 Z M-12,36 L-38,60 L-50,66 L-60,63 L-44,44 L-30,32 Z"));
pub static PLANES_HUNTER_DARK_BANDS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-2.7,0 L16.5,40 L8,40 L-11.3,0 Z"));
pub static PLANES_HUNTER_PALE_BANDS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-12,6 L-24,14 L-34.5,9 L-34.5,3 L-18,3 Z M2,24 L-8,32 L-14,30 L-4,22 Z"));
pub static PLANES_HUNTER_RUDDERS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-34,29.7 L-58.6,60 L-56.4,61.6 L-31.6,31.3 Z M-37,9.5 L-45.6,7.1 L-44.6,6.0 L-36,8.3 Z"));
pub static PLANES_HUNTER_SPINE: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M30,0 L28,2.6 L-34.5,2.6 L-34.5,0 Z"));
pub static PLANES_HUNTER_INTAKE_DARK: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M26.8,0 L33.4,-5.1 C34.4,-3 35.2,-1.4 35.5,0 C35.2,1.4 34.4,3 33.4,5.1 Z"));
pub static PLANES_HUNTER_CHEVRON: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M21.1,0 L33.4,7.9 L32.7,8.8 L20.3,0.9 Z"));
pub static PLANES_HUNTER_RED_BANDS: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M-49.2,68.6 L-41.8,68.6 L-35.7,64.0 L-35.7,61.6 L-41.8,66.1 L-49.2,66.1 Z M-28,24.7 L-18.4,24.7 L-18.4,27 L-28,27 Z M29.3,17.4 L21.1,11.7 L21.8,10.8 L30,16.5 Z"));
pub static PLANES_HUNTER_LINES: LazyLock<Geometry> = LazyLock::new(|| Fly::g(&"M29.3,10.4 L-18.4,10.4 M29.3,-10.4 L-18.4,-10.4 M-30.4,25.3 L-30.4,-25.3 M-10,30 L-44,58 M-10,-30 L-44,-58"));
pub static PLANES_HUNTER_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#D3D9DF"));
pub static PLANES_HUNTER_PALE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E2E6EA"));
pub static PLANES_HUNTER_DEEP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#95A3AF"));
pub static PLANES_HUNTER_MID_TONE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B4C4CA"));
pub static PLANES_HUNTER_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#36474E"));
pub static PLANES_HUNTER_RED: LazyLock<Brush> = LazyLock::new(|| Fly::b("#7A2E3A"));
pub static PLANES_HUNTER_RUDDER: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C9CDD4"));
pub static PLANES_HUNTER_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#7D8A96", 0.35));
pub static PLANES_HUNTER_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#A3AEB8", 0.22));
pub static PLANES_HUNTER_PROBE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#8C99A6", 0.5));
pub static PLANES_HUNTER_GRILL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#293146"));
pub static PLANES_HUNTER_WAVE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#6F7E98", 0.25));
pub static PLANES_NOZZLE_CONE: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-34.5,4.4 L-47.7,2.55 L-47.7,0 L-34.5,0 Z"));
pub static PLANES_NOZZLE_BANDS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-39.1,3.77 L-41.9,3.38 L-41.9,0 L-39.1,0 Z"));
pub static PLANES_NOZZLE_REAR: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-41.9,3.38 L-47.7,2.55 L-47.7,0 L-41.9,0 Z"));
pub static PLANES_NOZZLE_RIM: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-46.9,2.66 L-47.7,2.55 L-47.7,0 L-46.9,0 Z"));
pub static PLANES_NOZZLE_BRONZE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8C7255"));
pub static PLANES_NOZZLE_SHINE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#A08868"));
pub static PLANES_NOZZLE_BAND: LazyLock<Brush> = LazyLock::new(|| Fly::b("#221C18"));
pub static PLANES_NOZZLE_BACK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#4A3424"));
pub static PLANES_NOZZLE_LIP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C9CED6"));
pub static PLANES_NOZZLE_EXIT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1A1716"));
pub static PLANES_HORN_VENT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1F2A3C"));
pub static PLANES_NOZZLE_PETAL: LazyLock<Pen> = LazyLock::new(|| Fly::p("#5A4230", 0.22));
pub static PLANES_NOZZLE_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3B342E", 0.3));
pub static PLANES_HUNTER_EXHAUST: LazyLock<Brush> = LazyLock::new(|| Art::glow("#60C8D2E0"));
pub static PLANES_KAB_HULL: LazyLock<Geometry> = LazyLock::new(|| Planes::solid(&Fly::both("M47,0 C47,3.6 44.6,6.6 40,6.6 L-44,6.6 L-48,5.2 L-50,5.2 L-50,0 Z")));
pub static PLANES_KAB_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M30,6.6 L27,10.5 L20,10.5 L19,6.6 Z M-22,6.6 L-36,12.3 L-46,12.3 L-46,6.6 Z"));
pub static PLANES_KAB_FLAPS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M23,7 L22.2,10.5 L20,10.5 L19.2,7 Z M-40,10 L-41,12.3 L-46,12.3 L-46,10 Z"));
pub static PLANES_KAB_SEAMS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M40.8,6.6 L40.8,-6.6 M38.6,6.6 L38.6,-6.6 M14,6.6 L14,-6.6 M-12,6.6 L-12,-6.6 M-44,6.6 L-44,-6.6"));
pub static PLANES_KAB_SKIN: LazyLock<Brush> = LazyLock::new(|| Planes::round("#434C37", "#9AA788", "#76825F", 6.6));
pub static PLANES_KAB_FIN: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6A7556"));
pub static PLANES_KAB_FLAP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5A6449"));
pub static PLANES_KAB_COLLAR: LazyLock<Brush> = LazyLock::new(|| Planes::round("#4A4F52", "#B6BCC0", "#868C90", 6.6));
pub static PLANES_KAB_NOSE: LazyLock<Brush> = LazyLock::new(|| Planes::dome("#1C2228", "#9DB2C6"));
pub static PLANES_KAB_TAIL_END: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3428"));
pub static PLANES_KAB_INK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E8E2C8"));
pub static PLANES_KAB_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3D4632", 0.6));
pub static PLANES_KAB_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#56604A", 0.35));
impl Planes {
    pub fn s70(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut bay: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_HUNTER_BODY, &*PLANES_NOZZLE_CONE]);
        dc.push_transform(Fly::frame(at, heading, u));
        Soft::draw(dc, &*PLANES_HUNTER_EXHAUST, m::p(-50.5, 0.0), 6.0, 2.6, 0.5, 64);
        for mut y in vec![-14.6, 14.6] {
            dc.draw_line(&*PLANES_HUNTER_PROBE, m::p(30.9, y), m::p(55.6, y));
            let mut side: f64 = (if y > 0.0 { 1.6 } else { -1.6 });

            dc.draw_line(&*PLANES_HUNTER_PROBE, m::p(44.0, y), m::p(44.0, y + side));
            dc.draw_line(&*PLANES_HUNTER_PROBE, m::p(44.0, y + side), m::p(49.5, y + side));
        }
        dc.draw_geometry(Some(&*PLANES_HUNTER_TOP), None, &*PLANES_HUNTER_BODY);
        dc.push_clip(&*PLANES_HUNTER_BODY);
        if let Some(camo) = Planes::hunter_camo().clone() {
            dc.draw_image(&camo, m::r(-65.0, -71.0, 115.0, 142.0));
        }
        dc.pop();
        dc.draw_geometry(None, Some(&*PLANES_HUNTER_EDGE), &*PLANES_HUNTER_BODY);
        dc.draw_geometry(None, Some(&*PLANES_HUNTER_SEAM), &*PLANES_HUNTER_LINES);
        dc.draw_geometry(Some(&*PLANES_HUNTER_DARK), None, &*PLANES_HUNTER_INTAKE_DARK);
        dc.draw_geometry(Some(&*PLANES_HUNTER_RED), None, &*PLANES_HUNTER_CHEVRON);
        for mut s in vec![-1.0, 1.0] {
            let mut y0: f64 = (if s > 0.0 { 10.9 } else { -16.9 });

            dc.draw_rectangle(Some(&*PLANES_HUNTER_GRILL), None, m::r(-18.4, y0, 6.6, 6.0));
            for i in 0..4 {
                let mut g: Geometry = Geometry::open_new();

                {
                    let mut o: Geometry = g.open();
                    o.begin_figure(m::p(-17.9, y0 + 0.8 + (i as f64) * 1.4), false, false);
                    for k in 1..=6 {
                        o.line_to(m::p(-17.9 + (k as f64) * 0.94, y0 + 0.8 + (i as f64) * 1.4 + (if k % 2 == 0 { 0.0 } else { 0.6 })), true, false);
                    }
                }

                dc.draw_geometry(None, Some(&*PLANES_HUNTER_WAVE), &g);
            }
        }
        dc.draw_geometry(Some(&*PLANES_NOZZLE_BRONZE), Some(&*PLANES_NOZZLE_EDGE), &*PLANES_NOZZLE_CONE);
        dc.draw_geometry(Some(&*PLANES_NOZZLE_SHINE), None, &Fly::g("M-34.5,1.6 L-47,1.0 L-47,-0.4 L-34.5,-0.6 Z"));
        for i in -4..=4 {
            dc.draw_line(&*PLANES_NOZZLE_PETAL, m::p(-34.5, (i as f64) * 1.0), m::p(-47.7, (i as f64) * 0.58));
        }
        dc.draw_geometry(Some(&*PLANES_NOZZLE_BACK), None, &*PLANES_NOZZLE_REAR);
        for i in -3..=3 {
            dc.draw_line(&*PLANES_NOZZLE_PETAL, m::p(-41.9, (i as f64) * 0.9), m::p(-47.7, (i as f64) * 0.7));
        }
        dc.draw_geometry(Some(&*PLANES_NOZZLE_BAND), None, &*PLANES_NOZZLE_BANDS);
        dc.draw_geometry(Some(&*PLANES_NOZZLE_EXIT), None, &*PLANES_NOZZLE_RIM);
        for mut y in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(Some(&*PLANES_HORN_VENT), None, m::r(-42.5, y * 7.4 - 1.1, 5.0, 2.2), 1.1, 1.1);
        }
        for mut y in vec![-1.0, 1.0] {
            Planes::star(dc, m::p(-42.8, y * 56.9), 4.4, Some(&*PLANES_STAR_WHITE));
            Planes::star(dc, m::p(-42.8, y * 56.9), 3.5, None);
        }
        dc.pop();
    }
    pub fn kab500(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64) {
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_KAB_FIN), Some(&*PLANES_KAB_EDGE), &*PLANES_KAB_FINS);
        dc.draw_geometry(Some(&*PLANES_KAB_FLAP), None, &*PLANES_KAB_FLAPS);
        dc.draw_geometry(Some(&*PLANES_KAB_SKIN), Some(&*PLANES_KAB_EDGE), &*PLANES_KAB_HULL);
        dc.draw_geometry(None, Some(&*PLANES_KAB_SEAM), &*PLANES_KAB_SEAMS);
        dc.draw_rectangle(Some(&*PLANES_KAB_TAIL_END), None, m::r(-50.0, -5.2, 3.0, 10.4));
        dc.push_clip(&Geometry::rect(m::r(38.6, -7.0, 2.2, 14.0)));
        dc.draw_geometry(Some(&*PLANES_KAB_COLLAR), None, &*PLANES_KAB_HULL);
        dc.pop();
        dc.push_clip(&Geometry::rect(m::r(40.8, -7.0, 8.0, 14.0)));
        dc.draw_geometry(Some(&*PLANES_KAB_NOSE), Some(&*PLANES_KAB_EDGE), &*PLANES_KAB_HULL);
        dc.pop();
        dc.draw_ellipse(Some(&*PLANES_GLASS_GLINT), None, m::p(43.4, -2.6), 1.1, 1.7);
        dc.pop();
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct HunterRaid {
    pub passes: Vec<HunterRaidPass>,
    pub weapons: Vec<HunterRaidWeapon>,
    pub span_s: f64,
    pub u_s: f64,
    pub span_h: f64,
    pub u_h: f64,
    pub speed: f64,
    pub kab_u: f64,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
}

impl HunterRaid {
    pub fn new(mut area: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.span_s = Scale::per_meter(icon_size) * 14.1;
        this.u_s = this.span_s / 70.0;
        this.span_h = Scale::per_meter(icon_size) * 14.0;
        this.u_h = this.span_h / 100.0;
        this.kab_u = Scale::per_meter(icon_size) * 3.05 / 100.0;
        this.speed = m::max(this.span_s * 6.0, area.w / 2.8);
        this.reach = icon_size * 0.5;
        let mut open: Vec<P> = targets.order_by(|p: P| p.x);

        let mut groups: Vec<Vec<P>> = Vec::new();

        while (open.len() as i32) > 0 {
            let mut seed: P = open[0];

            let mut g: Vec<P> = open.order_by(|p: P| (p - seed).len2()).take_(8).where_(|p: P| (p - seed).len() < icon_size * 6.0);

            groups.push(g.clone());
            open.remove_all_(|a_: P| g.contains(&a_));
        }
        let mut diag: f64 = m::sqrt(area.w * area.w + area.h * area.h);

        let mut t: f64 = 0.4;

        let mut blasts: Vec<(P, f64)> = Vec::new();

        let mut sizes: Vec<f64> = Vec::new();

        for i in 0..(groups.len() as i32) {
            let mut g: Vec<P> = groups[(i) as usize].clone();

            let mut c: P = m::p(g.average_by(|p: P| p.x), g.average_by(|p: P| p.y));

            let mut angle: f64 = (if c.x < area.x + area.w / 2.0 { m::PI } else { 0.0 }) + ((i % 3 - 1) as f64) * 0.3;

            let mut dir: V = m::v(m::cos(angle), m::sin(angle));

            let mut half: f64 = diag * 0.6 + this.span_h * 3.0;

            let mut from: P = c - dir * half;

            let mut release: f64 = t + (half - this.span_s * 3.0) / this.speed;

            let mut pass: HunterRaidPass = HunterRaidPass {
                start: t,
                end: t + 2.0 * half / this.speed,
                from: from,
                dir: dir,
                release: release,
            };

            this.passes.push(pass);
            for k in 0..(g.len() as i32) {
                let mut drone: bool = k % 2 == 0;

                let mut fire: f64 = release + (k as f64) * 0.12;

                let mut at: P = this.drone(pass, fire, drone);

                let mut flight: f64 = (if drone { 1.35 } else { 0.95 });

                this.weapons.push(HunterRaidWeapon {
                    by_drone: drone,
                    from: at,
                    to: g[(k) as usize],
                    fire: fire,
                    impact: fire + flight,
                });
                blasts.push((g[(k) as usize], fire + flight));
                sizes.push((if drone { 1.15 } else { 0.9 }));
            }
            t += m::max((pass.end - pass.start) * 0.45, 1.4);
        }
        this.blasts = blasts.clone();
        this.blast_sizes = Some(sizes.clone());
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 2.0 });
        this.end = m::max(
            this.last_impact + 0.3,
            (if (this.passes.len() as i32) > 0 { this.passes.max_by(|p: HunterRaidPass| p.end) } else { 2.0 }),
        );
        this
    }
    pub fn drone(&self, mut p: HunterRaidPass, mut t: f64, mut drone: bool) -> P {
        let mut lead: P = p.from + p.dir * ((t - p.start) * self.speed);

        return (if drone {
            lead - p.dir * self.span_h * 1.5 + m::v(-p.dir.y, p.dir.x) * self.span_h * 1.6
        } else {
            lead
        });
    }
}

impl Attack for HunterRaid {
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
            let mut k: f64 = (t - w.fire) / (w.impact - w.fire);

            if w.by_drone {
                let mut e: f64 = k * k * 0.35 + k * 0.65;

                let mut p: P = w.from + (w.to - w.from) * e;

                let mut d: V = w.to - w.from;

                Planes::kab500(dc, p, m::atan2(d.y, d.x), self.kab_u * (1.8 - 0.7 * k));
            } else {
                let mut s: f64 = Fly::smooth(k);

                let mut mid: P = w.from + (w.to - w.from) * 0.5 + m::v(0.0, -self.span_s * 0.2);

                let mut p: P = Fly::bez(w.from, mid, w.to, s);

                let mut q: P = Fly::bez(w.from, mid, w.to, m::max(0.0, s - 0.02));

                Planes::rocket(dc, q, p, self.u_s * 1.4, t);
                Planes::maverick(dc, p, m::atan2(p.y - q.y, p.x - q.x), self.u_s * 0.9);
            }
        }
        for mut pass in self.passes.iter().cloned() {
            if t < pass.start || t > pass.end {
                continue;
            }
            let mut heading: f64 = m::atan2(pass.dir.y, pass.dir.x);

            let mut bay: f64 = Fly::smooth((t - (pass.release - 0.6)) / 0.3) * (1.0 - Fly::smooth((t - (pass.release + 1.1)) / 0.3));

            Planes::s70(dc, self.drone(pass, t, true), heading, self.u_h, 0.5, t, bay);
            Planes::su57(dc, self.drone(pass, t, false), heading, self.u_s, 0.55, t, bay);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct HunterRaidPass {
    pub start: f64,
    pub end: f64,
    pub from: P,
    pub dir: V,
    pub release: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct HunterRaidWeapon {
    pub by_drone: bool,
    pub from: P,
    pub to: P,
    pub fire: f64,
    pub impact: f64,
}
