use super::*;

#[derive(Clone, Default, PartialEq)]
pub struct FlightTrack {
    pub from: f64,
    pub dt: f64,
    pub p: Vec<P>,
    pub h: Vec<f64>,
}

impl FlightTrack {
    pub fn new(mut plan: &dyn Fn(f64) -> P, mut from: f64, mut to: f64, mut max_turn: f64, mut roll: f64, mut lead: f64) -> Self {
        let mut this = Self::default();
        this.from = from;
        this.dt = 1.0 / 120.0;
        let mut n: i32 = ((m::ceil((to - from) / this.dt)) as i32) + 2;

        this.p = vec![Default::default(); (n) as usize];
        this.h = vec![0.0; (n) as usize];
        fn plan_f(mut t: f64, plan: &dyn Fn(f64) -> P, from: f64, to: f64) -> P {
            if t < from {
                let mut a: P = plan(from);

                let mut v: V = (plan(from + 0.05) - a) / 0.05;

                return a + v * (t - from);
            }
            if t > to {
                let mut b: P = plan(to);

                let mut v: V = (b - plan(to - 0.05)) / 0.05;

                return b + v * (t - to);
            }
            return plan(t);
        }
        fn plan_speed_f(mut t: f64, plan: &dyn Fn(f64) -> P, from: f64, to: f64) -> f64 {
            (plan_f(t + 0.05, plan, from, to) - plan_f(t - 0.05, plan, from, to)).len() / 0.1
        }
        let mut top: f64 = 1.0;

        {
            let mut t: f64 = from;
            while t <= to {
                top = m::max(top, plan_speed_f(t, plan, from, to));
                t += 0.05;
            }
        }
        let mut turn_max: f64 = max_turn * m::PI / 180.0;
        let mut roll_max: f64 = roll * m::PI / 180.0;
        let mut accel: f64 = top * 0.9;

        let mut pos: P = plan_f(from, plan, from, to);

        let mut d0: V = plan_f(from + 0.05, plan, from, to) - pos;

        let mut hd: f64 = m::atan2(d0.y, d0.x);
        let mut rate: f64 = 0.0;
        let mut v: f64 = plan_speed_f(from, plan, from, to);

        for i in 0..n {
            let mut t: f64 = from + (i as f64) * this.dt;

            this.p[(i) as usize] = pos;
            this.h[(i) as usize] = hd;
            let mut aim: V = plan_f(t + lead, plan, from, to) - pos;

            let mut reach: f64 = m::max(aim.len(), v * lead * 0.5 + 1.0);

            let mut alpha: f64 = m::remainder(m::atan2(aim.y, aim.x) - hd, 2.0 * m::PI);

            let mut want: f64 = (if m::abs(alpha) > m::PI / 2.0 {
                (m::sign(alpha) as f64) * turn_max
            } else {
                m::clamp(2.0 * v * m::sin(alpha) / reach, -turn_max, turn_max)
            });

            let mut stop: f64 = m::sqrt(2.0 * roll_max * m::abs(alpha));

            want = m::clamp(want, -stop, stop);
            rate += m::clamp(want - rate, -roll_max * this.dt, roll_max * this.dt);
            hd += rate * this.dt;
            let mut dir: V = m::v(m::cos(hd), m::sin(hd));

            let mut behind: f64 = (plan_f(t, plan, from, to) - pos).dot(dir);

            let mut goal: f64 = m::clamp(
                plan_speed_f(t, plan, from, to) + behind / 0.8,
                plan_speed_f(t, plan, from, to) * 0.55,
                plan_speed_f(t, plan, from, to) * 1.6 + 1.0,
            );

            v += m::clamp(goal - v, -accel * this.dt, accel * this.dt);
            pos += dir * v * this.dt;
        }
        this
    }
    pub fn at(&self, mut t: f64) -> P {
        let mut f: f64 = m::clamp((t - self.from) / self.dt, 0.0, ((self.p.len() as i32) as f64) - 1.001);

        let mut i: i32 = ((f) as i32);

        let mut k: f64 = f - (i as f64);

        return self.p[(i) as usize] + (self.p[(i + 1) as usize] - self.p[(i) as usize]) * k;
    }
    pub fn heading(&self, mut t: f64) -> f64 {
        let mut f: f64 = m::clamp((t - self.from) / self.dt, 0.0, ((self.h.len() as i32) as f64) - 1.001);

        let mut i: i32 = ((f) as i32);

        return Fly::turn(self.h[(i) as usize], self.h[(i + 1) as usize], f - (i as f64));
    }
}

pub const ATTACKS_TU160: &str = "tu160";
pub const ATTACKS_TU22: &str = "tu22m3";
pub const ATTACKS_SU34: &str = "su34";
pub const ATTACKS_KA52: &str = "ka52";
pub const ATTACKS_TU95: &str = "tu95";
pub const ATTACKS_IL76: &str = "il76";
pub const ATTACKS_AC130: &str = "ac130";
pub const ATTACKS_SHAHED: &str = "shahed";
pub const ATTACKS_A10: &str = "a10";
pub const ATTACKS_SU25: &str = "su25";
pub const ATTACKS_F35: &str = "f35";
pub const ATTACKS_SU57: &str = "su57";
pub const ATTACKS_B2: &str = "b2";
pub const ATTACKS_VACUUM: &str = "vacuum";
pub const ATTACKS_GRAVITY: &str = "gravity";
pub const ATTACKS_DUEL: &str = "duel";
pub const ATTACKS_MI_G31: &str = "mig31";
pub const ATTACKS_HUNTER: &str = "s70";
pub const ATTACKS_SU35: &str = "su35";
pub const ATTACKS_MQ9: &str = "mq9";
pub const ATTACKS_SR71: &str = "sr71";
pub const ATTACKS_CAT: &str = "cat";
pub const ATTACKS_PUG: &str = "pug";
pub const ATTACKS_SHEPHERD: &str = "shepherd";
pub static ATTACKS_ALL: LazyLock<Vec<String>> = LazyLock::new(|| {
    vec![
        ATTACKS_TU160.to_string(),
        ATTACKS_TU22.to_string(),
        ATTACKS_SU34.to_string(),
        ATTACKS_KA52.to_string(),
        ATTACKS_TU95.to_string(),
        ATTACKS_IL76.to_string(),
        ATTACKS_AC130.to_string(),
        ATTACKS_SHAHED.to_string(),
        ATTACKS_A10.to_string(),
        ATTACKS_SU25.to_string(),
        ATTACKS_F35.to_string(),
        ATTACKS_SU57.to_string(),
        ATTACKS_DUEL.to_string(),
        ATTACKS_B2.to_string(),
        ATTACKS_MI_G31.to_string(),
        ATTACKS_HUNTER.to_string(),
        ATTACKS_SU35.to_string(),
        ATTACKS_MQ9.to_string(),
        ATTACKS_SR71.to_string(),
        ATTACKS_VACUUM.to_string(),
        ATTACKS_GRAVITY.to_string(),
        ATTACKS_CAT.to_string(),
        ATTACKS_PUG.to_string(),
        ATTACKS_SHEPHERD.to_string(),
    ]
});
#[derive(Clone, Default)]
pub struct Attacks;

impl Attacks {
    pub fn create(mut kind: Option<&str>, mut stage: R, mut clusters: &[P], mut icons: &[P], mut icon_size: f64, mut screens: Option<&[R]>, mut everywhere: Option<&[P]>) -> Option<Rc<dyn Attack>> {
        let mut each: Vec<P> = (if (icons.len() as i32) > 0 { icons.to_vec() } else { clusters.take_(12) });

        let mut all: Vec<P> = (if everywhere.is_some_and(|l_| !l_.is_empty()) {
            everywhere.unwrap().to_vec()
        } else {
            icons.to_vec()
        });

        let mut area: R = (if screens.is_some_and(|l_| !l_.is_empty()) {
            screens.unwrap().aggregate_(|a_: R, b_: R| a_.union(b_))
        } else {
            stage
        });

        let (mut aims14, mut radius14) = (if (all.len() as i32) > 0 {
            Attacks::groups(&all, icon_size, 14)
        } else {
            (clusters.take_(14), f64::INFINITY)
        });
        let (mut aims12, mut radius12) = (if (all.len() as i32) > 0 {
            Attacks::groups(&all, icon_size, 12)
        } else {
            (clusters.take_(12), f64::INFINITY)
        });
        return (match kind.unwrap_or("") {
            ATTACKS_TU160 => Some(
                (Rc::new({
                    let mut o_ = Bomber::new(stage, &aims14, icon_size);
                    o_.reach = radius14 + icon_size * 0.4;
                    o_
                }) as Rc<dyn Attack>),
            ),
            ATTACKS_TU22 => Some(
                (Rc::new({
                    let mut o_ = RowRaid::new(RowRaidKind::Carpet, area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size);
                    o_.reach = icon_size * 1.3;
                    o_
                }) as Rc<dyn Attack>),
            ),
            ATTACKS_SU34 => Some(
                (Rc::new({
                    let mut o_ = RowRaid::new(RowRaidKind::Strike, area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size);
                    o_.reach = icon_size * 1.3;
                    o_
                }) as Rc<dyn Attack>),
            ),
            ATTACKS_KA52 => Some(
                (Rc::new(HelicopterRaid::new(
                    stage,
                    (if everywhere.is_some_and(|l_| !l_.is_empty()) { everywhere.unwrap() } else { &each }),
                    icon_size,
                    screens,
                )) as Rc<dyn Attack>),
            ),
            ATTACKS_TU95 => Some(
                (Rc::new({
                    let mut o_ = BearRaid::new(stage, &aims12, icon_size);
                    o_.reach = radius12 + icon_size * 0.4;
                    o_
                }) as Rc<dyn Attack>),
            ),
            ATTACKS_IL76 => Some((Rc::new(AirborneRaid::new(stage, &each, icon_size)) as Rc<dyn Attack>)),
            ATTACKS_AC130 => Some((Rc::new(GunshipRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size, screens)) as Rc<dyn Attack>)),
            ATTACKS_SHAHED => Some((Rc::new(ShahedRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_A10 => Some((Rc::new(StrafeRaid::new(StrafeRaidKind::A10, area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_SU25 => Some((Rc::new(StrafeRaid::new(StrafeRaidKind::Su25, area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_F35 => Some((Rc::new(StealthRaid::new(StealthRaidKind::F35, area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_SU57 => Some((Rc::new(StealthRaid::new(StealthRaidKind::Su57, area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_B2 => Some((Rc::new(SpiritRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_VACUUM => Some((Rc::new(VacuumRaid::new(stage, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_DUEL => Some((Rc::new(DuelRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_MI_G31 => Some((Rc::new(KinzhalRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size, screens)) as Rc<dyn Attack>)),
            ATTACKS_HUNTER => Some((Rc::new(HunterRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_SU35 => Some((Rc::new(StrafeRaid::new(StrafeRaidKind::Su35, area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size)) as Rc<dyn Attack>)),
            ATTACKS_MQ9 => Some((Rc::new(ReaperRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size, screens)) as Rc<dyn Attack>)),
            ATTACKS_SR71 => Some((Rc::new(SonicRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size, screens)) as Rc<dyn Attack>)),
            ATTACKS_GRAVITY => Some((Rc::new(GravityRaid::new(area, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size, screens)) as Rc<dyn Attack>)),
            ATTACKS_CAT => Some((Rc::new(PetRaid::new(PetRaidKind::Cat, stage, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size, screens)) as Rc<dyn Attack>)),
            ATTACKS_PUG => Some((Rc::new(PetRaid::new(PetRaidKind::Pug, stage, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size, screens)) as Rc<dyn Attack>)),
            ATTACKS_SHEPHERD => Some((Rc::new(PetRaid::new(PetRaidKind::Shepherd, stage, (if (all.len() as i32) > 0 { &all } else { &each }), icon_size, screens)) as Rc<dyn Attack>)),
            _ => None,
        });
    }
    pub fn groups(mut icons: &[P], mut icon_size: f64, mut max: i32) -> (Vec<P>, f64) {
        let mut r: f64 = icon_size * 1.6;

        loop {
            let mut open: Vec<P> = icons.to_vec();

            let mut aims: Vec<P> = Vec::new();

            while (open.len() as i32) > 0 {
                let mut seed: P = open.order_by_desc(|c: P| open.count_(|o: P| (o - c).len() <= r)).first_();

                let mut group: Vec<P> = open.where_(|o: P| (o - seed).len() <= r);

                let mut mid: P = m::p(group.average_by(|c: P| c.x), group.average_by(|c: P| c.y));

                aims.push(group.order_by(|c: P| (c - mid).len2()).first_());
                open.remove_all_(|a_: P| group.contains(&a_));
            }
            if (aims.len() as i32) <= max || r > icon_size * 14.0 {
                return (aims.clone(), r);
            }
            r *= 1.25;
        }
    }
}

pub const SCALE_ICON_METERS: f64 = 6.0;
#[derive(Clone, Default)]
pub struct Scale;

impl Scale {
    pub fn per_meter(mut icon_size: f64) -> f64 {
        icon_size / SCALE_ICON_METERS
    }
}

pub static FLY_SHADOW: LazyLock<Brush> = LazyLock::new(|| Fly::b("#48000000"));
#[derive(Clone, Default)]
pub struct Fly;

impl Fly {
    pub fn smooth(mut v: f64) -> f64 {
        v = m::clamp(v, 0.0, 1.0);
        return v * v * (3.0 - 2.0 * v);
    }
    pub fn ease_out(mut v: f64) -> f64 {
        v = m::clamp(v, 0.0, 1.0);
        return 1.0 - m::pow(1.0 - v, 3.0);
    }
    pub fn ease_in(mut v: f64) -> f64 {
        v = m::clamp(v, 0.0, 1.0);
        return v * v * v;
    }
    pub fn turn(mut from: f64, mut to: f64, mut k: f64) -> f64 {
        let mut d: f64 = to - from;

        while d > m::PI {
            d -= m::TAU;
        }
        while d < -m::PI {
            d += m::TAU;
        }
        return from + d * k;
    }
    pub fn bez(mut a: P, mut c: P, mut b: P, mut k: f64) -> P {
        m::p(
            (1.0 - k) * (1.0 - k) * a.x + 2.0 * (1.0 - k) * k * c.x + k * k * b.x,
            (1.0 - k) * (1.0 - k) * a.y + 2.0 * (1.0 - k) * k * c.y + k * k * b.y,
        )
    }
    pub fn rot(mut v: V, mut a: f64) -> V {
        m::v(v.x * m::cos(a) - v.y * m::sin(a), v.x * m::sin(a) + v.y * m::cos(a))
    }
    pub fn shadow_of(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut parts: &[&Geometry]) {
        let mut lift: f64 = m::max(0.0, altitude) * 100.0 * u;

        dc.push_transform(Mat::shift(lift * 0.16, lift * 0.26));
        dc.push_transform(Fly::frame(at, heading, u));
        for mut g in parts.iter().cloned() {
            dc.draw_geometry(Some(&*FLY_SHADOW), None, &g);
        }
        dc.pop();
        dc.pop();
    }
}

pub static PLANES_TU22_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g("M50,0 C49.2,-0.9 47,-1.7 44,-2.2 L38,-2.8 C30,-3.1 24,-3.3 18,-3.5 L-40,-3.5 L-50.6,-2.4 L-50.6,2.4 L-40,3.5 L18,3.5 C24,3.3 30,3.1 38,2.8 L44,2.2 C47,1.7 49.2,0.9 50,0 Z")
});
pub static PLANES_TU22_TRUNKS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M18.2,3.5 L17.2,7.1 L0,7.1 L-26,6.6 L-38,6.1 L-46,5.4 L-50.6,4.6 L-50.6,3 Z"));
pub static PLANES_TU22_MOUTH: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M18.2,3.7 L17.3,6.9 L16.5,6.9 L17.4,3.7 Z"));
pub static PLANES_TU22_GLOVE: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M0.5,7.1 L-15.9,17.1 L-22.4,17.1 L-26.6,6.9 Z"));
pub static PLANES_TU22_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-37.1,5.4 L-51.8,13.9 C-52.8,14.5 -55.6,14.6 -56.6,13.6 L-57.4,12 L-52.2,5.4 Z"));
pub static PLANES_TU22_FIN: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-18,0 C-26,-0.9 -38,-1.3 -48,-1.1 L-53,-0.4 L-53,0.4 L-48,1.1 C-38,1.3 -26,0.9 -18,0 Z"));
pub static PLANES_TU22_CANOPY: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M35.8,0 C35.4,-1.6 34,-2.3 31.5,-2.4 L28.2,-2.3 L28.2,2.3 L31.5,2.4 C34,2.3 35.4,1.6 35.8,0 Z"));
pub static PLANES_TU22_NOSE: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M50,0 C49.2,-0.9 47,-1.7 44,-2.2 L44,2.2 C47,1.7 49.2,0.9 50,0 Z"));
pub static PLANES_TU22_PIVOT: LazyLock<P> = LazyLock::new(|| m::p(-17.5, 13.9));
pub static PLANES_TU22_WING20: LazyLock<Vec<P>> = LazyLock::new(|| {
    vec![
        m::p(-15.0, 12.0),
        m::p(-13.75, 17.1),
        m::p(-23.8, 42.6),
        m::p(-25.8, 43.6),
        m::p(-27.6, 42.8),
        m::p(-24.3, 10.0),
        m::p(-20.0, 10.0),
    ]
});
pub static PLANES_TU22_WING65: LazyLock<Vec<P>> = LazyLock::new(|| {
    vec![
        m::p(-14.4, 14.2),
        m::p(-14.6, 17.6),
        m::p(-37.5, 29.0),
        m::p(-41.0, 30.7),
        m::p(-43.6, 28.7),
        m::p(-24.2, 10.0),
        m::p(-16.7, 9.3),
    ]
});
pub static PLANES_TU22_MARKS20: LazyLock<Vec<P>> = LazyLock::new(|| vec![m::p(-24.4, 18.0), m::p(-26.9, 41.0), m::p(-24.4, 33.0)]);
pub static PLANES_TU22_MARKS65: LazyLock<Vec<P>> = LazyLock::new(|| vec![m::p(-30.4, 18.0), m::p(-40.3, 27.0), m::p(-33.5, 24.0)]);
pub static PLANES_TU22_LIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C9CDD1"));
pub static PLANES_TU22_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B5BBC0"));
pub static PLANES_TU22_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#6C737A", 0.35));
pub static PLANES_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#8A9197", 0.22));
pub static PLANES_PITOT: LazyLock<Pen> = LazyLock::new(|| Fly::p("#5E656C", 0.5));
pub static PLANES_GLASS: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2C3846"));
pub static PLANES_NOZZLE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3A3E43"));
pub static PLANES_RADOME: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E2E4E6"));
pub static PLANES_TU22_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M26,-0.6 L-18,-0.6 M26,0.6 L-18,0.6 M38,-2.8 L38,2.8 M18,-3.5 L18,3.5 M0,-3.5 L0,3.5 M-20,-3.5 L-20,3.5 M-34,-3.5 L-34,3.5 M-44.8,-6 L-54,-12.6 M-44.8,6 L-54,12.6 M-42,-0.3 L-52,-0.3 M32,-2.4 L32,2.4 M10,-0.3 L10,0.3 M-8,-0.3 L-8,0.3 M24,-1.2 L21,-1.2 L21,1.2 L24,1.2 Z",
    )
});
pub static PLANES_NAV_RED_SOFT: LazyLock<Brush> = LazyLock::new(|| Art::glow("#D0FF3030"));
pub static PLANES_NAV_GREEN_SOFT: LazyLock<Brush> = LazyLock::new(|| Art::glow("#D040FF80"));
pub static PLANES_TU22_HALO: LazyLock<Brush> = LazyLock::new(|| Art::glow("#70FF7A2A"));
pub static PLANES_TU22_FLAME: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FFE8B0"));
pub static PLANES_SU34_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::both(
        &"M50,0 L48.3,1.7 L46.4,2.5 L43.1,3.5 L39.7,4.1 L34.9,4.4 L25,4.9 L11.3,7.7 L9,9.2 L7.8,9.7 L0,9.6 L-5,10.8 L-29.3,11.1 L-35.3,10.9 L-50.7,10.5 L-50.4,7.8 L-50.4,3.8 L-46.1,2.9 L-57.2,1.8 L-62.1,1.7 L-65.2,0.7 L-66.2,0 Z",
    )
});
pub static PLANES_SU34_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M0,9.4 L-5.3,11.9 L-24,33 L-26.7,36 L-36.5,36 L-36.5,35.2 L-31,15.6 L-29.8,11.4 L-29.3,9.4 Z"));
pub static PLANES_SU34_CANARD: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M7.8,9.3 L-0.6,15.8 L-1.9,15.9 L-2.8,15.6 L0.3,9.4 Z"));
pub static PLANES_SU34_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-34.2,10.4 L-47.4,24.1 L-51.7,21.9 L-51.8,20.7 L-50.7,10.4 Z"));
pub static PLANES_SU34_FINS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-27,11 C-30,10.5 -40,10.4 -49.6,10.6 L-49.6,11.8 C-40,12 -30,11.8 -27,11 Z"));
pub static PLANES_SU34_RADOME: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M50,0 L48.3,-1.7 L46.4,-2.5 L43.1,-3.5 L39.7,-4.1 L35.6,-4.4 L35.6,4.4 L39.7,4.1 L43.1,3.5 L46.4,2.5 L48.3,1.7 Z"));
pub static PLANES_SU34_CANOPY: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M35.4,0 C35.2,-2.2 34.2,-3.4 32.4,-3.6 L21.4,-3.7 C20.8,-2.6 20.8,2.6 21.4,3.7 L32.4,3.6 C34.2,3.4 35.2,2.2 35.4,0 Z"));
pub static PLANES_SU34_FRAMES: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M35.4,0 L21,0 M32,-3.6 L32,3.6 M27,-3.7 L27,3.7 M22.6,-3.7 L22.6,3.7"));
pub static PLANES_SU34_DARK: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M20,-1 C14,-4 8,-2 4,-6 L0,-9.4 L-6,-10.8 C-4,-5 -10,-2 -14,2 C-18,6 -24,4 -28,8 L-29,11 L-20,11 C-16,8 -12,10 -8,6 C-4,2 2,4 6,1 C10,-2 16,2 20,-1 Z M-8,13 L-14,20 C-10,22 -6,18 -4,13 Z M-8,-13 L-14,-20 C-10,-22 -6,-18 -4,-13 Z M-20,26 C-24,30 -28,28 -30,32 L-34,35 L-30,22 Z M-20,-26 C-24,-30 -28,-28 -30,-32 L-34,-35 L-30,-22 Z M-36,13 L-42,18 C-44,16 -46,18 -48,20 L-50,11 Z M-36,-13 L-42,-18 C-44,-16 -46,-18 -48,-20 L-50,-11 Z M-34,-2 C-38,2 -42,-1 -46,2 L-50,1 L-50,-3 C-44,-4 -40,-6 -34,-2 Z",
    )
});
pub static PLANES_SU34_PALE: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        "M-14,22 C-18,25 -22,24 -24,28 L-27,31 L-22,22 Z M-14,-22 C-18,-25 -22,-24 -24,-28 L-27,-31 L-22,-22 Z M12,4 C9,6 6,5 4,7 L8,7.6 C10,6 12,6 12,4 Z M12,-4 C9,-6 6,-5 4,-7 L8,-7.6 C10,-6 12,-6 12,-4 Z",
    )
});
pub static PLANES_SU34_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M-28.6,-12 L-34,-30 M-28.6,12 L-34,30 M-30.6,-21 L-27.6,-21.6 M-30.6,21 L-27.6,21.6 M-5.8,-12.6 L-22.4,-31.4 M-5.8,12.6 L-22.4,31.4 M-5,-10.8 L-29.3,-11.1 M-5,10.8 L-29.3,11.1 M18,-0.5 L-44,-0.5 M18,0.5 L-44,0.5 M-8,-4.6 C-22,-4.2 -38,-3.4 -46,-2.9 M-8,4.6 C-22,4.2 -38,3.4 -46,2.9 M-38,-11 L-48,-20 M-38,11 L-48,20 M14,-4 L14,4 M2,-9.6 L2,9.6 M-12,-11 L-12,11 M-24,-11.1 L-24,11.1 M-40,-10.8 L-40,10.8 M-14,-7 L-20,-7 L-20,-9.6 L-14,-9.6 Z M-14,7 L-20,7 L-20,9.6 L-14,9.6 Z",
    )
});
pub static PLANES_SU34_LIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5E9C94"));
pub static PLANES_SU34_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#558F88"));
pub static PLANES_SU34_CAMO: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3E7570"));
pub static PLANES_SU34_PALE_FILL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#7FB0A6"));
pub static PLANES_SU34_NOSE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8A8F90"));
pub static PLANES_SU34_STORE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#D8DCDC"));
pub static PLANES_SU34_SPOT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3436"));
pub static PLANES_SU34_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2F5652", 0.35));
pub static PLANES_HEAT: LazyLock<Brush> = LazyLock::new(|| Art::glow("#C0FFB060"));
pub static PLANES_SU34_BOMB: LazyLock<Brush> = LazyLock::new(|| Fly::b("#556052"));
pub static PLANES_KA52_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M50,0 L49.3,-0.75 L47.6,-1.85 L45.1,-2.95 L42.1,-3.85 L38.2,-4.65 L35.4,-5.1 L32.6,-5.45 L29.8,-5.95 L22,-6.05 C16,-5.95 6,-5.85 -3,-5.75 C-10,-5.5 -18,-4.6 -24,-3.9 C-32,-3.1 -38,-2.4 -42.4,-1.5 C-45,-1 -47.2,-0.6 -47.2,0 C-47.2,0.6 -45,1 -42.4,1.5 C-38,2.4 -32,3.1 -24,3.9 C-18,4.6 -10,5.5 -3,5.75 C6,5.85 16,5.95 22,6.05 L29.8,5.95 L32.6,5.45 L35.4,5.1 L38.2,4.65 L42.1,3.85 L45.1,2.95 L47.6,1.85 L49.3,0.75 Z",
    )
});
pub static PLANES_KA52_STUB: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M12.1,5.6 L11.6,24.1 L5.2,24.1 L0.3,5.6 Z"));
pub static PLANES_KA52_PODS: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M14.2,25.7 C13.6,24.4 12.2,24.1 10.5,24.1 L3.4,24.2 C2.8,24.4 2.6,25 2.6,25.7 C2.6,26.4 2.8,27 3.4,27.2 L10.5,27.3 C12.2,27.3 13.6,27 14.2,25.7 Z"));
pub static PLANES_KA52_ENGINES: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M19.6,5.4 C19.9,7.2 19.4,8.9 18,9.5 L4.6,9.9 C2.8,10 0.8,9.6 -1.2,8.7 L-2.6,5.4 Z"));
pub static PLANES_KA52_EXHAUST: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M3.4,9.1 L0.4,12.9 L-1.8,12.1 L0.2,8.4 Z"));
pub static PLANES_KA52_INTAKE: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M20.4,7.4 C20.4,6.3 19.6,5.6 18.6,5.6 C17.4,5.6 16.8,6.4 16.8,7.4 C16.8,8.4 17.4,9.2 18.6,9.2 C19.6,9.2 20.4,8.5 20.4,7.4 Z"));
pub static PLANES_KA52_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-25.4,3.4 L-25.9,10.8 L-34.4,10.8 L-35.6,3.4 Z"));
pub static PLANES_KA52_ENDPLATES: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-24.2,10.7 L-35.9,10.7 L-36.4,11.3 L-35.9,11.9 L-24.2,11.9 L-23.6,11.3 Z"));
pub static PLANES_KA52_FIN: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-33.5,0 L-38,-1 L-46.4,-0.8 L-47.6,0 L-46.4,0.8 L-38,1 Z"));
pub static PLANES_KA52_GLASS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M41.4,0.45 L41.8,3.3 C39.4,4.5 34.4,5.05 27.6,4.95 L26.2,0.45 Z"));
pub static PLANES_KA_BLADE_SHAPE: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M2.6,-1.55 L48.6,-1.7 L52.5,-0.35 L52.5,1.15 L2.6,1.65 Z"));
pub static PLANES_KA_LIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#58614F"));
pub static PLANES_KA_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#49513F"));
pub static PLANES_KA_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3C4334"));
pub static PLANES_KA_BLADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#262923"));
pub static PLANES_KA_DISC: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1E202620"));
pub static PLANES_POD: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3A3F37"));
pub static PLANES_SOOT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2B2D2A"));
pub static PLANES_KA_DUST: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6B705E"));
pub static PLANES_KA52_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M41.4,0 L26.2,0 M34,-0.45 L34,-4.9 M34,0.45 L34,4.9 M16,-5.4 L16,-9.6 M16,5.4 L16,9.6 M8,-5.6 L8,-9.8 M8,5.6 L8,9.8 M-12,-5 L-12,5 M-24,-3.9 L-24,3.9 M-40,-0.9 L-46.4,-0.5 M-32,-4 L-33.6,-10.6 M-32,4 L-33.6,10.6 M-32,-11.3 L-36.2,-11.3 M-32,11.3 L-36.2,11.3",
    )
});
pub static PLANES_KA_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2A2F25", 0.4));
pub static PLANES_KA_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#22261F", 0.3));
pub static PLANES_BARREL: LazyLock<Pen> = LazyLock::new(|| Fly::p("#202320", 0.9));
pub static PLANES_KA_TRAIL: LazyLock<Vec<Vec<Brush>>> = LazyLock::new(|| vec![Planes::trails(0.55), Planes::trails(1.0)]);
pub static PLANES_KA_HUB: LazyLock<P> = LazyLock::new(|| m::p(10.4, 0.0));
pub const PLANES_ROTOR_RADIUS: f64 = 52.5;
pub const PLANES_ROTOR_SPEED: f64 = 11.0;
pub static PLANES_KA_MUZZLE: LazyLock<V> = LazyLock::new(|| m::v(25.6, 6.4));
pub static PLANES_KA_ROCKETS: LazyLock<V> = LazyLock::new(|| m::v(15.8, 14.2));
pub static PLANES_KA_VIKHR: LazyLock<V> = LazyLock::new(|| m::v(16.4, 19.7));
pub static PLANES_KA_SENSOR: LazyLock<V> = LazyLock::new(|| m::v(49.2, 0.0));
pub static PLANES_SHIFT: LazyLock<Mat> = LazyLock::new(|| Planes::frozen(&Mat::shift((*PLANES_KA_HUB).x, (*PLANES_KA_HUB).y)));
pub static PLANES_TU95_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M50.2,0.00 C50.2,-1.29 49.2,-2.21 47.6,-2.58 C45.5,-2.99 43,-3.17 40,-3.17 L-18,-3.17 C-26,-3.04 -38,-2.21 -46,-1.56 L-51.6,-1.15 C-52.4,-1.10 -52.8,-0.64 -52.8,0.00 C-52.8,0.64 -52.4,1.10 -51.6,1.15 L-46,1.56 C-38,2.21 -26,3.04 -18,3.17 L40,3.17 C43,3.17 45.5,2.99 47.6,2.58 C49.2,2.21 50.2,1.29 50.2,0.00 Z",
    )
});
pub static PLANES_TU95_WING: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M23.6,2.6 L-9.3,53 C-10.4,55 -12.3,56.1 -14.1,56 C-15.4,55.9 -16,55 -15.9,53.2 L7.3,2.6 Z"));
pub static PLANES_TU95_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-36.4,2 L-48.6,16 C-49.4,16.7 -51.2,16.9 -52.3,16.2 L-52.9,14.6 L-46.4,2 Z"));
pub static PLANES_TU95_FIN: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-24,0 C-30,-0.9 -40,-1.2 -50,-1 L-53,-0.4 L-53,0.4 L-50,1 C-40,1.2 -30,0.9 -24,0 Z"));
pub static PLANES_TU95_GEAR: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M9.6,14.4 C9.6,13.3 6,12.55 1.5,12.55 C-3,12.55 -6,13.4 -7.4,14.4 C-6,15.4 -3,16.25 1.5,16.25 C6,16.25 9.6,15.5 9.6,14.4 Z"));
pub static PLANES_TU95_INNER: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M26,12.7 L26,16.1 C22,16.4 14,16.4 11,16.1 C9.6,15.9 9.2,15.1 9.2,14.4 C9.2,13.7 9.6,12.9 11,12.7 C14,12.4 22,12.4 26,12.7 Z"));
pub static PLANES_TU95_OUTER: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M18.2,26.2 L18.2,29.2 C15,29.4 8,29.4 5.5,29.1 C4,28.9 3.4,28.3 3.4,27.7 C3.4,27.1 4,26.5 5.5,26.3 C8,26 15,26 18.2,26.2 Z"));
pub static PLANES_TU95_GLASS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M46.6,0 C46.4,-1.5 45.6,-2.3 44.2,-2.5 L41.6,-2.6 L41.2,0 L41.6,2.6 L44.2,2.5 C45.6,2.3 46.4,1.5 46.6,0 Z"));
pub static PLANES_TU95_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M17.8,-11.4 L4.6,-11.6 M17.8,11.4 L4.6,11.6 M10.6,-22.6 L-0.4,-22.6 M10.6,22.6 L-0.4,22.6 M2.4,-35 L-5.8,-35 M2.4,35 L-5.8,35 M36,-0.6 L-30,-0.6 M36,0.6 L-30,0.6 M30,-3.4 L30,3.4 M-10,-3.4 L-10,3.4 M-30,-3.2 L-30,3.2 M-44,-4.8 L-51,-13.8 M-44,4.8 L-51,13.8 M-42,-0.3 L-52,-0.3 M40,-1.4 L37.6,-1.4 L37.6,1.4 L40,1.4 Z M-14,-1.2 L-16.4,-1.2 L-16.4,1.2 L-14,1.2 Z M20,-0.4 L20,0.4 M0,-0.4 L0,0.4 M-22,-0.4 L-22,0.4",
    )
});
pub static PLANES_BEAR_LIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C4C9CD"));
pub static PLANES_BEAR_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B1B7BC"));
pub static PLANES_BLADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3135"));
pub static PLANES_SPINNER: LazyLock<Brush> = LazyLock::new(|| Fly::b("#9AA1A8"));
pub static PLANES_PROP_DISC: LazyLock<Brush> = LazyLock::new(|| Fly::b("#24303030"));
pub static PLANES_BEAR_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#727A82", 0.35));
pub static PLANES_BLADE_PEN: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2E3135", 1.3));
pub static PLANES_PROBE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#5E656C", 0.8));
pub static PLANES_GUNS: LazyLock<Pen> = LazyLock::new(|| Fly::p("#4A5056", 0.45));
pub static PLANES_BEAR_ENGINES: LazyLock<Vec<(f64, f64, f64)>> = LazyLock::new(|| vec![(14.4, 26.6, 31.1), (27.7, 18.6, 22.9)]);
pub static PLANES_BEAR_STATIONS: LazyLock<Vec<V>> = LazyLock::new(|| vec![m::v(10.0, 8.0), m::v(4.0, 21.0)]);
pub static PLANES_TU95_SPINNERS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::both(
        &PLANES_BEAR_ENGINES
            .select(|e: (f64, f64, f64)| {
                format!(
                    "M{},{} C{},{} {},{} {},{} C{},{} {},{} {},{} Z",
                    e.1 + 1.4,
                    e.0 - 1.3,
                    e.2 - 1.2,
                    e.0 - 1.1,
                    e.2,
                    e.0 - 0.3,
                    e.2,
                    e.0,
                    e.2,
                    e.0 + 0.3,
                    e.2 - 1.2,
                    e.0 + 1.1,
                    e.1 + 1.4,
                    e.0 + 1.3
                )
            })
            .join(" "),
    )
});
pub static PLANES_SHELL_GLOW: LazyLock<Brush> = LazyLock::new(|| Art::glow("#C0FFC870"));
pub static PLANES_IL76_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M50,0 C50,-0.9 49.4,-1.6 48,-1.9 C46.6,-2.5 45,-3 43,-3.6 C41,-4.2 39,-4.7 36,-5 C35,-5.1 34,-5.2 32,-5.2 L-22,-5.2 C-28,-4.6 -34,-3.6 -40,-2.8 L-50,-1.6 C-51.4,-1.3 -52,-0.8 -52,0 C-52,0.8 -51.4,1.3 -50,1.6 L-40,2.8 C-34,3.6 -28,4.6 -22,5.2 L32,5.2 C34,5.2 35,5.1 36,5 C39,4.7 41,4.2 43,3.6 C45,3 46.6,2.5 48,1.9 C49.4,1.6 50,0.9 50,0 Z",
    )
});
pub static PLANES_IL76_WING: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        "M19,0 L19,5.2 L11.6,20 L-4.6,52 L-5.8,54 L-6.6,55.4 L-7.6,56.3 L-13.4,56.3 L-12.9,54 L-12.3,52 L-3.9,20 L-2.7,10 L-2.7,0 L-2.7,-10 L-3.9,-20 L-12.3,-52 L-12.9,-54 L-13.4,-56.3 L-7.6,-56.3 L-6.6,-55.4 L-5.8,-54 L-4.6,-52 L11.6,-20 L19,-5.2 Z",
    )
});
pub static PLANES_IL76_TAIL: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-36.2,1 L-46.9,18.2 C-47.4,18.9 -48.6,19.2 -49.6,19 L-51.2,18.4 L-46,1 Z"));
pub static PLANES_IL76_FIN: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-24.9,0 L-36,-1.2 L-46.7,-1 L-48.2,0 L-46.7,1 L-36,1.2 Z"));
pub static PLANES_IL76_GEAR: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M1,5 C-1,6.4 -4,6.8 -6,6.8 C-9,6.8 -11.5,6.2 -13,5 Z"));
pub static PLANES_IL76_FAIRING: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-2.7,-3.4 C-6,-3.4 -9.4,-2.8 -11,-1.2 L-11,1.2 C-9.4,2.8 -6,3.4 -2.7,3.4 Z"));
pub static PLANES_IL76_COCKPIT: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M45.6,0 C45.6,-1.9 45,-2.7 43.6,-2.9 L42.6,-2.9 L42.6,2.9 L43.6,2.9 C45,2.7 45.6,1.9 45.6,0 Z"));
pub static PLANES_IL76_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M16.6,-6 L-2,-50 M16.6,6 L-2,50 M-2.5,-20 L-0.6,-20 M-2.5,20 L-0.6,20 M-3.4,-34 L-1.6,-34 M-3.4,34 L-1.6,34 M1.6,-12 L-0.2,-30 M1.6,12 L-0.2,30 M-7.8,-40 L-10.4,-40 M-7.8,40 L-10.4,40 M30,-0.6 L-30,-0.6 M30,0.6 L-30,0.6 M36,-5 L36,5 M24,-5.2 L24,5.2 M-16,-5.2 L-16,5.2 M-30,-4 L-30,4 M-44,-5 L-49.6,-15.6 M-44,5 L-49.6,15.6 M-37,-0.4 L-46.6,-0.4 M40,-1.4 L37.6,-1.4 L37.6,1.4 L40,1.4 Z M10,-0.4 L10,0.4 M-8,-0.4 L-8,0.4",
    )
});
pub static PLANES_IL_LIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#CBD0D4"));
pub static PLANES_IL_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#BAC0C5"));
pub static PLANES_INTAKE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#4A4F55"));
pub static PLANES_IL_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#77808A", 0.35));
pub static PLANES_IL_ENGINES: LazyLock<Vec<(f64, f64, f64, f64)>> = LazyLock::new(|| vec![(13.6, 24.4, 10.6, 2.2), (23.2, 19.4, 5.6, 1.9)]);
pub static PLANES_BOMB_BODY: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3D4145"));
pub static PLANES_KAB_BODY: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5D636A"));
pub static PLANES_SEEKER: LazyLock<Brush> = LazyLock::new(|| Fly::b("#A9BCCD"));
pub static PLANES_ROCKET_BODY: LazyLock<Brush> = LazyLock::new(|| Fly::b("#D9DDE0"));
pub static PLANES_BOMB_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#1E2124", 0.5));
pub static PLANES_SMOKE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#66D6D6D6", 2.4));
pub static PLANES_SMOKE_CORE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#A0F2F2F2", 0.9));
pub static PLANES_FLAME: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FFC070"));
pub static PLANES_TRACER_GLOW: LazyLock<Pen> = LazyLock::new(|| Fly::p("#60FFB050", 2.6));
pub static PLANES_TRACER_CORE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#FFFFF0C0", 0.9));
pub static PLANES_VIKHR_SMOKE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#70E8E8E8", 1.6));
pub static PLANES_LASER_BEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#70FF4A3A", 0.5));
pub static PLANES_DUST: LazyLock<Brush> = LazyLock::new(|| Art::glow("#B0786A58"));
pub static PLANES_SPARK: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FFE7A0"));
pub static PLANES_VIKHR_BODY: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C8CEC2"));
pub static PLANES_CANOPY_A: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E4E0CA"));
pub static PLANES_CANOPY_B: LazyLock<Brush> = LazyLock::new(|| Fly::b("#98A06C"));
pub static PLANES_CANOPY_VENT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5D6146"));
pub static PLANES_TROOPER: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5A683D"));
pub static PLANES_SKIN: LazyLock<Brush> = LazyLock::new(|| Fly::b("#D9B48C"));
pub static PLANES_BOX: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E9ECEF"));
pub static PLANES_CANOPY_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#6C7150", 0.25));
pub static PLANES_LINES: LazyLock<Pen> = LazyLock::new(|| Fly::p("#806C7150", 0.12));
pub static PLANES_BOX_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#9AA0A6", 0.4));
#[derive(Clone, Default)]
pub struct Planes;

impl Planes {
    pub fn tu22_blend(mut a20: P, mut a65: P, mut k: f64, mut side: f64) -> P {
        let mut c: P = (*PLANES_TU22_PIVOT);

        let mut v1: V = a20 - c;

        let mut v2: V = a65 - c;

        let mut t1: f64 = m::atan2(v1.y, v1.x);
        let mut t2: f64 = m::atan2(v2.y, v2.x);

        let mut d: f64 = t2 - t1;

        while d > m::PI {
            d -= m::TAU;
        }
        while d < -m::PI {
            d += m::TAU;
        }
        let mut r: f64 = v1.len() + (v2.len() - v1.len()) * k;
        let mut t: f64 = t1 + d * k;

        return m::p(c.x + m::cos(t) * r, side * (c.y + m::sin(t) * r));
    }
    pub fn tu22(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut sweep: f64, mut afterburner: f64, mut t: f64) {
        let mut wing: Geometry = Planes::tu22_outer(sweep);

        Fly::shadow_of(
            dc,
            at,
            heading,
            u,
            altitude,
            &[&wing, &*PLANES_TU22_TAIL, &*PLANES_TU22_GLOVE, &*PLANES_TU22_TRUNKS, &*PLANES_TU22_BODY],
        );
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_TU22_SHADE), Some(&*PLANES_TU22_EDGE), &wing);
        let mut k: f64 = (m::round(m::clamp(sweep, 20.0, 65.0)) - 20.0) / 45.0;

        for mut s in vec![-1.0, 1.0] {
            dc.draw_line(
                &*PLANES_SEAM,
                Planes::tu22_blend(PLANES_TU22_MARKS20[0], PLANES_TU22_MARKS65[0], k, s),
                Planes::tu22_blend(PLANES_TU22_MARKS20[1], PLANES_TU22_MARKS65[1], k, s),
            );
            Art::star(dc, Planes::tu22_blend(PLANES_TU22_MARKS20[2], PLANES_TU22_MARKS65[2], k, s), 2.0, 0.0);
        }
        dc.draw_geometry(Some(&*PLANES_TU22_SHADE), Some(&*PLANES_TU22_EDGE), &*PLANES_TU22_TAIL);
        dc.draw_geometry(Some(&*PLANES_TU22_LIGHT), Some(&*PLANES_TU22_EDGE), &*PLANES_TU22_GLOVE);
        dc.draw_geometry(Some(&*PLANES_TU22_LIGHT), Some(&*PLANES_TU22_EDGE), &*PLANES_TU22_TRUNKS);
        dc.draw_geometry(Some(&*PLANES_TU22_LIGHT), Some(&*PLANES_TU22_EDGE), &*PLANES_TU22_BODY);
        dc.draw_geometry(Some(&*PLANES_NOZZLE), None, &*PLANES_TU22_MOUTH);
        dc.draw_geometry(Some(&*PLANES_TU22_SHADE), Some(&*PLANES_TU22_EDGE), &*PLANES_TU22_FIN);
        dc.draw_geometry(Some(&*PLANES_RADOME), Some(&*PLANES_TU22_EDGE), &*PLANES_TU22_NOSE);
        dc.draw_line(&*PLANES_PITOT, m::p(50.0, 0.0), m::p(52.2, 0.0));
        dc.draw_geometry(Some(&*PLANES_GLASS), Some(&*PLANES_TU22_EDGE), &*PLANES_TU22_CANOPY);
        dc.draw_line(&*PLANES_SEAM, m::p(28.2, 0.0), m::p(35.8, 0.0));
        for mut s in vec![-1.0, 1.0] {
            dc.draw_ellipse(Some(&*PLANES_NOZZLE), Some(&*PLANES_TU22_EDGE), m::p(-50.8, 2.6 * s), 1.0, 1.9);
            if afterburner > 0.01 {
                let mut flick: f64 = 0.85 + 0.15 * m::sin(t * 53.0 + s * 2.0);

                Soft::draw(dc, &*PLANES_TU22_HALO, m::p(-57.0, 2.6 * s), 7.5 * afterburner * flick, 2.2, afterburner, 64);
                Soft::draw(dc, &*PLANES_TU22_FLAME, m::p(-54.0, 2.6 * s), 3.6 * afterburner * flick, 1.2, 1.0, 64);
            }
            dc.draw_line(&*PLANES_SEAM, m::p(-1.0, 6.4 * s), m::p(-15.4, 15.6 * s));
            dc.draw_line(&*PLANES_SEAM, m::p(-26.6, 6.6 * s), m::p(-46.0, 5.2 * s));
        }
        Art::star(dc, m::p(-44.0, 0.0), 1.0, 0.0);
        dc.draw_geometry(None, Some(&*PLANES_SEAM), &*PLANES_TU22_DETAIL);
        for mut s in vec![-1.0, 1.0] {
            Soft::draw(
                dc,
                (if s < 0.0 { &*PLANES_NAV_RED_SOFT } else { &*PLANES_NAV_GREEN_SOFT }),
                Planes::tu22_blend(PLANES_TU22_WING20[3], PLANES_TU22_WING65[3], k, s),
                1.4,
                1.4,
                1.0,
                64,
            );
            dc.draw_rounded_rectangle(None, Some(&*PLANES_SEAM), m::r(9.0, 6.9 * s - 0.5, 3.2, 1.0), 0.3, 0.3);
            dc.draw_rounded_rectangle(None, Some(&*PLANES_SEAM), m::r(4.6, 6.9 * s - 0.5, 3.2, 1.0), 0.3, 0.3);
        }
        dc.draw_line(&*PLANES_PITOT, m::p(-53.0, -0.35), m::p(-56.4, -0.35));
        dc.draw_line(&*PLANES_PITOT, m::p(-53.0, 0.35), m::p(-56.4, 0.35));
        dc.draw_ellipse(Some(&*PLANES_NOZZLE), None, m::p(-52.6, 0.0), 0.8, 0.6);
        dc.draw_rounded_rectangle(Some(&*PLANES_NOZZLE), None, m::r(-50.4, -0.5, 2.4, 1.0), 0.4, 0.4);
        dc.pop();
    }
    pub fn su34(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_SU34_WING, &*PLANES_SU34_TAIL, &*PLANES_SU34_CANARD, &*PLANES_SU34_BODY]);
        dc.push_transform(Fly::frame(at, heading, u));
        for mut s in vec![-1.0, 1.0] {
            Planes::store(dc, -3.6, 15.6 * s, 15.0, 0.9, 2.0, &*PLANES_SU34_BOMB);
            Planes::store(dc, -8.4, 22.0 * s, 19.4, 0.95, 2.7, &*PLANES_SU34_STORE);
            Planes::store(dc, -14.6, 28.4 * s, 14.4, 0.45, 1.6, &*PLANES_SU34_STORE);
            dc.draw_rounded_rectangle(Some(&*PLANES_SU34_STORE), Some(&*PLANES_SU34_EDGE), m::r(-31.0, 36.6 * s - 0.55, 11.4, 1.1), 0.55, 0.55);
            dc.draw_rectangle(Some(&*PLANES_SU34_STORE), None, m::r(-21.6, 36.6 * s - 1.4, 0.8, 2.8));
            dc.draw_rectangle(Some(&*PLANES_SU34_STORE), None, m::r(-30.6, 36.6 * s - 1.6, 1.2, 3.2));
            dc.draw_rounded_rectangle(Some(&*PLANES_NOZZLE), Some(&*PLANES_SU34_EDGE), m::r(-56.2, 6.1 * s - 2.7, 6.0, 5.4), 0.8, 0.8);
            dc.draw_line(&*PLANES_SEAM, m::p(-53.4, 6.1 * s - 2.7), m::p(-53.4, 6.1 * s + 2.7));
            Soft::draw(dc, &*PLANES_HEAT, m::p(-58.6, 6.1 * s), 3.6 + 0.4 * m::sin(t * 47.0 + s), 1.6, 0.7, 64);
        }
        dc.draw_geometry(Some(&*PLANES_SU34_SHADE), Some(&*PLANES_SU34_EDGE), &*PLANES_SU34_WING);
        dc.draw_geometry(Some(&*PLANES_SU34_SHADE), Some(&*PLANES_SU34_EDGE), &*PLANES_SU34_TAIL);
        dc.draw_geometry(Some(&*PLANES_SU34_LIGHT), Some(&*PLANES_SU34_EDGE), &*PLANES_SU34_BODY);
        dc.draw_geometry(Some(&*PLANES_SU34_LIGHT), Some(&*PLANES_SU34_EDGE), &*PLANES_SU34_CANARD);
        dc.draw_geometry(Some(&*PLANES_SU34_CAMO), None, &*PLANES_SU34_DARK);
        dc.draw_geometry(Some(&*PLANES_SU34_PALE_FILL), None, &*PLANES_SU34_PALE);
        dc.draw_geometry(None, Some(&*PLANES_SEAM), &*PLANES_SU34_DETAIL);
        dc.draw_geometry(Some(&*PLANES_SU34_SHADE), Some(&*PLANES_SU34_EDGE), &*PLANES_SU34_FINS);
        dc.draw_geometry(Some(&*PLANES_SU34_NOSE), Some(&*PLANES_SU34_EDGE), &*PLANES_SU34_RADOME);
        dc.draw_line(&*PLANES_PITOT, m::p(50.0, 0.0), m::p(54.0, 0.0));
        dc.draw_geometry(Some(&*PLANES_GLASS), Some(&*PLANES_SU34_EDGE), &*PLANES_SU34_CANOPY);
        dc.draw_geometry(None, Some(&*PLANES_SEAM), &*PLANES_SU34_FRAMES);
        dc.draw_ellipse(Some(&*PLANES_SU34_SPOT), None, m::p(16.4, -0.2), 0.5, 0.5);
        dc.draw_ellipse(Some(&*PLANES_SU34_CAMO), None, m::p(14.2, -0.2), 0.45, 0.45);
        dc.draw_ellipse(Some(&*PLANES_SU34_CAMO), None, m::p(9.4, -0.2), 1.2, 1.2);
        dc.draw_rounded_rectangle(Some(&*PLANES_SU34_SPOT), None, m::r(5.0, 2.6, 6.6, 1.2), 0.3, 0.3);
        dc.draw_line(&*PLANES_PROBE, m::p(31.0, -4.4), m::p(34.6, -4.2));
        for mut s in vec![-1.0, 1.0] {
            Art::star(dc, m::p(-25.6, 25.8 * s), 1.8, 0.0);
            Soft::draw(dc, (if s < 0.0 { &*PLANES_NAV_RED_SOFT } else { &*PLANES_NAV_GREEN_SOFT }), m::p(-27.0, 36.0 * s), 1.1, 1.1, 1.0, 64);
        }
        dc.pop();
    }
    pub fn store(mut dc: &Dc, mut front: f64, mut y: f64, mut length: f64, mut radius: f64, mut fins: f64, mut fill: &Brush) {
        dc.draw_rounded_rectangle(Some(fill), Some(&*PLANES_SU34_EDGE), m::r(front - length, y - radius, length, radius * 2.0), radius, radius);
        dc.draw_rectangle(Some(fill), None, m::r(front - length * 0.22, y - fins * 0.6, length * 0.06, fins * 1.2));
        dc.draw_rectangle(Some(fill), None, m::r(front - length * 0.97, y - fins, length * 0.1, fins * 2.0));
        dc.draw_ellipse(Some(&*PLANES_SEEKER), None, m::p(front - radius * 0.6, y), radius * 0.6, radius * 0.6);
    }
    pub fn trails(mut strength: f64) -> Vec<Brush> {
        {
            let mut l_ = Vec::new();
            l_.extend(vec![0.9, 0.17, 0.12, 0.07].select(|a: f64| Fly::b(&format!("#{:02}262923", ((m::round(a * strength * 255.0)) as i32)))));
            l_
        }
    }
    pub fn ka52(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut rotors: bool) {
        Fly::shadow_of(
            dc,
            at,
            heading,
            u,
            altitude,
            &[&*PLANES_KA52_STUB, &*PLANES_KA52_PODS, &*PLANES_KA52_TAIL, &*PLANES_KA52_BODY, &*PLANES_KA52_ENGINES],
        );
        if rotors {
            dc.push_transform(Mat::shift(altitude * 100.0 * u * 0.16, altitude * 100.0 * u * 0.26));
            dc.push_transform(Fly::frame(at, heading, u));
            dc.draw_ellipse(Some(&*PLANES_KA_DISC), None, (*PLANES_KA_HUB), PLANES_ROTOR_RADIUS, PLANES_ROTOR_RADIUS);
            dc.pop();
            dc.pop();
        }
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_KA_SHADE), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_STUB);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(Some(&*PLANES_POD), Some(&*PLANES_KA_EDGE), m::r(-1.8, (*PLANES_KA_ROCKETS).y * s - 1.9, 17.6, 3.8), 1.9, 1.9);
            dc.draw_ellipse(Some(&*PLANES_KA_DARK), None, m::p((*PLANES_KA_ROCKETS).x - 0.4, (*PLANES_KA_ROCKETS).y * s), 0.7, 1.5);
            dc.draw_rounded_rectangle(Some(&*PLANES_POD), Some(&*PLANES_KA_EDGE), m::r(-4.4, (*PLANES_KA_VIKHR).y * s - 1.5, 20.8, 3.0), 0.8, 0.8);
            dc.draw_line(&*PLANES_KA_SEAM, m::p(-4.4, (*PLANES_KA_VIKHR).y * s - 0.5), m::p(16.4, (*PLANES_KA_VIKHR).y * s - 0.5));
            dc.draw_line(&*PLANES_KA_SEAM, m::p(-4.4, (*PLANES_KA_VIKHR).y * s + 0.5), m::p(16.4, (*PLANES_KA_VIKHR).y * s + 0.5));
        }
        dc.draw_geometry(Some(&*PLANES_KA_SHADE), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_PODS);
        dc.draw_geometry(Some(&*PLANES_KA_SHADE), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_TAIL);
        dc.draw_geometry(Some(&*PLANES_KA_DARK), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_ENDPLATES);
        dc.draw_geometry(Some(&*PLANES_KA_LIGHT), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_BODY);
        dc.draw_geometry(Some(&*PLANES_KA_SHADE), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_FIN);
        dc.draw_rectangle(Some(&*PLANES_KA_DARK), Some(&*PLANES_KA_EDGE), m::r(6.0, 5.4, 7.5, 1.8));
        dc.draw_line(&*PLANES_BARREL, m::p(12.0, (*PLANES_KA_MUZZLE).y), (*PLANES_KA_MUZZLE).p());
        dc.draw_geometry(Some(&*PLANES_SOOT), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_EXHAUST);
        dc.draw_geometry(Some(&*PLANES_KA_SHADE), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_ENGINES);
        dc.draw_geometry(Some(&*PLANES_KA_DUST), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_INTAKE);
        dc.draw_geometry(Some(&*PLANES_GLASS), Some(&*PLANES_KA_EDGE), &*PLANES_KA52_GLASS);
        dc.draw_line(&*PLANES_KA_SEAM, m::p(-3.0, -5.6), m::p(-3.0, 5.6));
        dc.draw_line(&*PLANES_KA_SEAM, m::p(-20.0, 0.0), m::p(-44.0, 0.0));
        if rotors {
            Planes::rotor(dc, -t * PLANES_ROTOR_SPEED + 0.5, -1, 0);
            Planes::rotor(dc, t * PLANES_ROTOR_SPEED, 1, 1);
        }
        dc.draw_ellipse(Some(&*PLANES_KA_SHADE), Some(&*PLANES_KA_EDGE), (*PLANES_KA_HUB), 3.6, 3.6);
        dc.draw_ellipse(Some(&*PLANES_KA_BLADE), None, (*PLANES_KA_HUB), 1.7, 1.7);
        dc.draw_geometry(None, Some(&*PLANES_KA_SEAM), &*PLANES_KA52_DETAIL);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_ellipse(Some(&*PLANES_KA_DARK), Some(&*PLANES_KA_EDGE), m::p(40.0, 3.4 * s), 0.9, 0.9);
            dc.draw_ellipse(Some(&*PLANES_KA_DARK), Some(&*PLANES_KA_EDGE), m::p(-30.0, 2.2 * s), 0.8, 0.8);
            dc.draw_rounded_rectangle(Some(&*PLANES_KA_DARK), None, m::r(-6.0, 5.8 * s - 0.6, 5.0, 1.2), 0.4, 0.4);
            Soft::draw(dc, (if s < 0.0 { &*PLANES_NAV_RED_SOFT } else { &*PLANES_NAV_GREEN_SOFT }), m::p(8.4, 27.3 * s), 1.1, 1.1, 1.0, 64);
        }
        dc.pop();
    }
    pub fn rotor(mut dc: &Dc, mut angle: f64, mut direction: i32, mut level: i32) {
        dc.draw_ellipse(Some(&*PLANES_KA_DISC), None, (*PLANES_KA_HUB), PLANES_ROTOR_RADIUS, PLANES_ROTOR_RADIUS);
        let mut trail: Vec<Brush> = PLANES_KA_TRAIL[(level) as usize].clone();

        for b in 0..3 {
            let mut a: f64 = angle + (b as f64) * m::TAU / 3.0;

            for k in (0..=3).rev() {
                let mut turn: Mat = Mat::turn_at((a - (k as f64) * 0.08 * (direction as f64)) * 180.0 / m::PI, (*PLANES_KA_HUB).x, (*PLANES_KA_HUB).y);

                dc.push_transform(turn);
                dc.push_transform((*PLANES_SHIFT));
                dc.draw_geometry(Some(&trail[(k) as usize]), None, &*PLANES_KA_BLADE_SHAPE);
                dc.pop();
                dc.pop();
            }
        }
    }
    pub fn frozen<T: Clone>(mut f: &T) -> T {
        return f.clone();
    }
    pub fn tu95(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64) {
        Fly::shadow_of(
            dc,
            at,
            heading,
            u,
            altitude,
            &[&*PLANES_TU95_WING, &*PLANES_TU95_TAIL, &*PLANES_TU95_BODY, &*PLANES_TU95_INNER, &*PLANES_TU95_OUTER, &*PLANES_TU95_GEAR],
        );
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_BEAR_SHADE), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_WING);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_line(&*PLANES_SEAM, m::p(9.6, 6.0 * s), m::p(-12.8, 50.0 * s));
            dc.draw_line(&*PLANES_SEAM, m::p(-4.6, 32.0 * s), m::p(-2.2, 32.0 * s));
            Art::star(dc, m::p(-8.5, 44.0 * s), 2.2, 0.0);
        }
        dc.draw_geometry(Some(&*PLANES_BEAR_LIGHT), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_GEAR);
        dc.draw_geometry(Some(&*PLANES_BEAR_SHADE), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_TAIL);
        dc.draw_geometry(Some(&*PLANES_BEAR_LIGHT), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_BODY);
        dc.draw_geometry(Some(&*PLANES_BEAR_SHADE), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_FIN);
        dc.draw_geometry(Some(&*PLANES_GLASS), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_GLASS);
        dc.draw_line(&*PLANES_PROBE, m::p(47.6, 0.0), m::p(54.2, 0.0));
        dc.draw_line(&*PLANES_GUNS, m::p(-52.6, -0.45), m::p(-55.0, -0.45));
        dc.draw_line(&*PLANES_GUNS, m::p(-52.6, 0.45), m::p(-55.0, 0.45));
        dc.draw_geometry(Some(&*PLANES_BEAR_LIGHT), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_INNER);
        dc.draw_geometry(Some(&*PLANES_BEAR_LIGHT), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_OUTER);
        for mut s in vec![-1.0, 1.0] {
            for (mut y, mut prop, mut tip) in PLANES_BEAR_ENGINES.iter().cloned() {
                dc.draw_rectangle(Some(&*PLANES_PROP_DISC), None, m::r(prop - 0.8, y * s - 6.2, 3.4, 12.4));
                Planes::propeller(dc, prop, y * s, t * 24.0 + y, 1);
                Planes::propeller(dc, prop + 1.6, y * s, -t * 24.0 + y * 0.5, -1);
            }
        }
        dc.draw_geometry(Some(&*PLANES_SPINNER), Some(&*PLANES_BEAR_EDGE), &*PLANES_TU95_SPINNERS);
        Art::star(dc, m::p(-46.0, 0.0), 1.0, 0.0);
        dc.draw_geometry(None, Some(&*PLANES_SEAM), &*PLANES_TU95_DETAIL);
        dc.draw_geometry(Some(&*PLANES_GLASS), Some(&*PLANES_BEAR_EDGE), &Fly::g("M-50.4,-0.9 L-52.4,-0.6 L-52.4,0.6 L-50.4,0.9 Z"));
        for mut s in vec![-1.0, 1.0] {
            Soft::draw(dc, (if s < 0.0 { &*PLANES_NAV_RED_SOFT } else { &*PLANES_NAV_GREEN_SOFT }), m::p(-13.2, 55.6 * s), 1.4, 1.4, 1.0, 64);
        }
        dc.pop();
    }
    pub fn propeller(mut dc: &Dc, mut x: f64, mut y: f64, mut angle: f64, mut dir: i32) {
        Planes::propeller_2(dc, x, y, angle, dir, 6.2);
    }
    pub fn shell(mut dc: &Dc, mut at: P, mut u: f64) {
        Soft::draw(dc, &*PLANES_SHELL_GLOW, at, 2.6 * m::max(0.6, u), 2.6 * m::max(0.6, u), 0.8, 64);
        dc.draw_ellipse(Some(&*PLANES_BOMB_BODY), None, at, 1.1 * m::max(0.6, u), 1.1 * m::max(0.6, u));
    }
    pub fn propeller_2(mut dc: &Dc, mut x: f64, mut y: f64, mut angle: f64, mut dir: i32, mut radius: f64) {
        for b in 0..4 {
            let mut a: f64 = angle + (b as f64) * m::PI / 2.0;

            let mut len: f64 = radius * m::sin(a);

            let mut lean: f64 = 0.5 * m::cos(a) * (dir as f64);

            dc.draw_line(&*PLANES_BLADE_PEN, m::p(x, y), m::p(x + lean, y + len));
        }
    }
    pub fn il76(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut ramp_open: bool) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_IL76_WING, &*PLANES_IL76_TAIL, &*PLANES_IL76_BODY, &*PLANES_IL76_GEAR]);
        dc.push_transform(Fly::frame(at, heading, u));
        dc.draw_geometry(Some(&*PLANES_IL_LIGHT), Some(&*PLANES_IL_EDGE), &*PLANES_IL76_GEAR);
        dc.draw_geometry(Some(&*PLANES_IL_LIGHT), Some(&*PLANES_IL_EDGE), &*PLANES_IL76_BODY);
        if ramp_open {
            dc.draw_geometry(Some(&*PLANES_INTAKE), Some(&*PLANES_IL_EDGE), &Fly::g("M-40,-2.6 L-49,-1.6 L-49,1.6 L-40,2.6 Z"));
        }
        for mut s in vec![-1.0, 1.0] {
            for (mut y, mut front, mut back, mut half) in PLANES_IL_ENGINES.iter().cloned() {
                dc.draw_rounded_rectangle(Some(&*PLANES_IL_LIGHT), Some(&*PLANES_IL_EDGE), m::r(back, y * s - half, front - back, half * 2.0), half, half);
                dc.draw_ellipse(Some(&*PLANES_INTAKE), None, m::p(front - 0.5, y * s), 0.7, half - 0.5);
            }
        }
        dc.draw_geometry(Some(&*PLANES_IL_SHADE), Some(&*PLANES_IL_EDGE), &*PLANES_IL76_WING);
        dc.draw_geometry(Some(&*PLANES_IL_LIGHT), Some(&*PLANES_IL_EDGE), &*PLANES_IL76_FAIRING);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_line(&*PLANES_SEAM, m::p(-1.1, 10.0 * s), m::p(-10.7, 52.0 * s));
            Art::star(dc, m::p(-3.6, 40.0 * s), 2.2, 0.0);
        }
        dc.draw_geometry(Some(&*PLANES_IL_SHADE), Some(&*PLANES_IL_EDGE), &*PLANES_IL76_FIN);
        dc.draw_geometry(Some(&*PLANES_IL_SHADE), Some(&*PLANES_IL_EDGE), &*PLANES_IL76_TAIL);
        dc.draw_geometry(Some(&*PLANES_GLASS), Some(&*PLANES_IL_EDGE), &*PLANES_IL76_COCKPIT);
        dc.draw_ellipse(Some(&*PLANES_GLASS), Some(&*PLANES_IL_EDGE), m::p(48.3, 0.0), 1.3, 1.2);
        dc.draw_geometry(None, Some(&*PLANES_SEAM), &*PLANES_IL76_DETAIL);
        dc.draw_geometry(Some(&*PLANES_GLASS), Some(&*PLANES_IL_EDGE), &Fly::g("M-50,-1.4 L-51.4,-1 L-51.4,1 L-50,1.4 Z"));
        dc.draw_line(&*PLANES_GUNS, m::p(-51.6, -0.4), m::p(-54.0, -0.4));
        dc.draw_line(&*PLANES_GUNS, m::p(-51.6, 0.4), m::p(-54.0, 0.4));
        for mut s in vec![-1.0, 1.0] {
            Soft::draw(dc, (if s < 0.0 { &*PLANES_NAV_RED_SOFT } else { &*PLANES_NAV_GREEN_SOFT }), m::p(-10.0, 56.0 * s), 1.4, 1.4, 1.0, 64);
        }
        dc.pop();
    }
    pub fn bomb(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64) {
        let mut s: f64 = u * (0.5 + 0.5 * altitude);

        dc.push_transform(Fly::frame(at, heading, s));
        dc.draw_ellipse(Some(&*PLANES_BOMB_BODY), Some(&*PLANES_BOMB_EDGE), m::p(0.0, 0.0), 4.2, 1.4);
        dc.draw_geometry(Some(&*PLANES_BOMB_BODY), Some(&*PLANES_BOMB_EDGE), &Fly::g("M-3,0 L-6,-2.2 L-6.4,-2.2 L-5.4,0 L-6.4,2.2 L-6,2.2 Z"));
        dc.pop();
    }
    pub fn guided_bomb(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64) {
        let mut s: f64 = u * (0.55 + 0.45 * altitude);

        dc.push_transform(Fly::frame(at, heading, s));
        dc.draw_geometry(Some(&*PLANES_KAB_BODY), Some(&*PLANES_BOMB_EDGE), &Fly::both("M1,1.3 L-2.5,4.2 L-4,4.2 L-3,1.3 Z"));
        dc.draw_geometry(Some(&*PLANES_KAB_BODY), Some(&*PLANES_BOMB_EDGE), &Fly::both("M-4.5,1.2 L-6.8,3.2 L-7.6,3.2 L-7,1.2 Z"));
        dc.draw_ellipse(Some(&*PLANES_KAB_BODY), Some(&*PLANES_BOMB_EDGE), m::p(0.0, 0.0), 5.2, 1.35);
        dc.draw_ellipse(Some(&*PLANES_SEEKER), None, m::p(4.6, 0.0), 0.8, 0.8);
        dc.pop();
    }
    pub fn rocket(mut dc: &Dc, mut from: P, mut at: P, mut u: f64, mut t: f64) {
        let mut dir: V = at - from;

        if dir.len2() < 1e-6 {
            return;
        }
        let mut len: f64 = dir.len();

        dir /= len;
        let mut tail: P = at - dir * m::min(len, 22.0 * u);

        dc.draw_line(&Planes::scaled(&*PLANES_SMOKE, u), tail, at);
        dc.draw_line(&Planes::scaled(&*PLANES_SMOKE_CORE, u), tail + (at - tail) * 0.5, at);
        Soft::draw(dc, &*PLANES_FLAME, at - dir * 1.6 * u, 2.6 * u, 1.6 * u, 0.9, 64);
        dc.push_transform(Fly::frame(at, m::atan2(dir.y, dir.x), u * 0.6));
        dc.draw_ellipse(Some(&*PLANES_ROCKET_BODY), Some(&*PLANES_BOMB_EDGE), m::p(0.0, 0.0), 2.6, 0.7);
        dc.pop();
    }
    pub fn tracer(mut dc: &Dc, mut from: P, mut at: P, mut u: f64) {
        let mut dir: V = at - from;

        if dir.len2() < 1e-6 {
            return;
        }
        let mut len: f64 = dir.len();

        dir /= len;
        let mut tail: P = at - dir * m::min(len, 16.0 * u);

        dc.draw_line(&Planes::scaled(&*PLANES_TRACER_GLOW, u), tail, at);
        dc.draw_line(&Planes::scaled(&*PLANES_TRACER_CORE, u), tail + (at - tail) * 0.35, at);
    }
    pub fn gun_hit(mut dc: &Dc, mut at: P, mut age: f64, mut u: f64) {
        if age < 0.07 {
            Soft::draw(dc, &*PLANES_SPARK, at, 4.5 * u, 4.5 * u, 1.0 - age / 0.07, 64);
        }
        let mut k: f64 = age / 0.5;

        Soft::draw(dc, &*PLANES_DUST, at, (3.0 + 7.0 * k) * u, (2.6 + 6.0 * k) * u, 0.85 * (1.0 - k), 64);
    }
    pub fn vikhr(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64) {
        dc.push_transform(Fly::frame(at, heading, u * 0.6));
        Soft::draw(dc, &*PLANES_FLAME, m::p(-6.4, 0.0), 3.4, 2.0, 0.95, 64);
        dc.draw_geometry(Some(&*PLANES_VIKHR_BODY), Some(&*PLANES_BOMB_EDGE), &Fly::both("M-3,0.8 L-5.2,2.6 L-6,2.6 L-5,0.8 Z"));
        dc.draw_ellipse(Some(&*PLANES_VIKHR_BODY), Some(&*PLANES_BOMB_EDGE), m::p(0.0, 0.0), 5.0, 0.85);
        dc.draw_geometry(Some(&*PLANES_VIKHR_BODY), Some(&*PLANES_BOMB_EDGE), &Fly::both("M3.4,0.7 L2.4,1.7 L1.8,1.7 L2.2,0.7 Z"));
        dc.pop();
    }
    pub fn vikhr_trail(mut dc: &Dc, mut from: P, mut at: P, mut u: f64, mut opacity: f64) {
        dc.draw_line(
            &Soft::fade_pen(&PLANES_VIKHR_SMOKE.brush(), PLANES_VIKHR_SMOKE.thickness() * m::max(0.6, u), m::clamp(opacity, 0.0, 1.0)),
            from,
            at,
        );
    }
    pub fn laser(mut dc: &Dc, mut from: P, mut to: P, mut u: f64, mut opacity: f64) {
        dc.draw_line(
            &Soft::fade_pen(&PLANES_LASER_BEAM.brush(), PLANES_LASER_BEAM.thickness() * m::max(0.6, u), m::clamp(opacity, 0.0, 1.0)),
            from,
            to,
        );
    }
    pub fn scaled(mut p: &Pen, mut u: f64) -> Pen {
        Pen::new(&p.brush(), p.thickness() * m::max(0.6, u), true, true)
    }
    pub fn parachute(mut dc: &Dc, mut at: P, mut radius: f64, mut open: f64, mut flat: f64, mut turn: f64) {
        if open <= 0.01 {
            dc.draw_ellipse(Some(&*PLANES_TROOPER), None, at, radius * 0.12, radius * 0.12);
            return;
        }
        let mut r: f64 = radius * open;

        dc.push_transform(Mat::shift(at.x, at.y));
        dc.push_transform(Mat::turn(turn * 180.0 / m::PI));
        dc.push_transform(Mat::scale(1.0, 1.0 - 0.8 * flat));
        let mut fading: bool = flat > 0.001;

        if fading {
            dc.push_opacity(1.0 - 0.85 * flat);
        }
        for i in 0..8 {
            let mut a0: f64 = (i as f64) * m::TAU / 8.0;
            let mut a1: f64 = ((i + 1) as f64) * m::TAU / 8.0;

            let mut g: Geometry = Geometry::open_new();

            {
                let mut c: Geometry = g.open();
                c.begin_figure(m::p(0.0, 0.0), true, true);
                c.line_to(m::p(m::cos(a0) * r, m::sin(a0) * r), true, false);
                c.arc_to(m::p(m::cos(a1) * r, m::sin(a1) * r), m::v(r, r), 0.0, false, true, true, false);
            }

            dc.draw_geometry((if i % 2 == 0 { Some(&*PLANES_CANOPY_A) } else { Some(&*PLANES_CANOPY_B) }), Some(&*PLANES_CANOPY_EDGE), &g);
        }
        dc.draw_ellipse(Some(&*PLANES_CANOPY_VENT), None, m::p(0.0, 0.0), r * 0.12, r * 0.12);
        if fading {
            dc.pop();
        }
        dc.pop();
        dc.pop();
        dc.pop();
    }
    pub fn carrier(mut dc: &Dc, mut at: P, mut heading: f64, mut size: f64, mut step: f64, mut opacity: f64) {
        let mut fading: bool = opacity < 0.999;

        if fading {
            dc.push_opacity(opacity);
        }
        dc.push_transform(Fly::frame(at, heading, size / 10.0));
        let mut swing: f64 = m::sin(step) * 1.2;

        dc.draw_ellipse(Some(&*PLANES_TROOPER), None, m::p(-1.0 + swing, -1.8), 1.4, 0.9);
        dc.draw_ellipse(Some(&*PLANES_TROOPER), None, m::p(-1.0 - swing, 1.8), 1.4, 0.9);
        dc.draw_ellipse(Some(&*PLANES_TROOPER), Some(&*PLANES_CANOPY_EDGE), m::p(0.0, 0.0), 2.2, 3.4);
        dc.draw_ellipse(Some(&*PLANES_SKIN), None, m::p(0.4, 0.0), 1.3, 1.3);
        dc.draw_rounded_rectangle(Some(&*PLANES_BOX), Some(&*PLANES_BOX_EDGE), m::r(1.2, -3.6, 7.2, 7.2), 1.6, 1.6);
        dc.pop();
        if fading {
            dc.pop();
        }
    }
}

pub static ROWRAID_ROCKET_TRAIL_WIDE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#28E6E6EB", 6.0));
pub static ROWRAID_ROCKET_TRAIL_CORE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#70F5F5FA", 1.6));
#[derive(Clone, Default, PartialEq)]
pub struct RowRaid {
    pub reach: f64,
    pub kind: RowRaidKind,
    pub stage: R,
    pub span: f64,
    pub speed: f64,
    pub fall: f64,
    pub gap: f64,
    pub start_x: f64,
    pub enter: f64,
    pub rows: Vec<f64>,
    pub climb_from: Vec<f64>,
    pub sweep_from: Vec<f64>,
    pub drops: Vec<RowRaidDrop>,
    pub rockets: Vec<RowRaidRocket>,
    pub rocket_u: f64,
    pub blasts: Vec<(P, f64)>,
    pub last_impact: f64,
    pub end: f64,
}

impl RowRaid {
    pub fn new(mut kind: RowRaidKind, mut stage: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.reach = f64::INFINITY;
        this.enter = 0.3;
        this.climb_from = vec![f64::MAX, f64::MAX];
        this.sweep_from = vec![f64::MAX, f64::MAX];
        this.kind = kind;
        this.stage = stage;
        let mut carpet: bool = kind == RowRaidKind::Carpet;

        this.span = Scale::per_meter(icon_size) * (if carpet { 39.5 } else { 20.1 });
        this.speed = stage.w * (if carpet { 0.2 } else { 0.4 });
        this.fall = (if carpet { 1.25 } else { 0.9 });
        this.gap = (if carpet { 0.45 } else { 0.7 });
        this.start_x = stage.x - this.span;
        let mut heights: Vec<f64> = targets.select(|p: P| p.y).order_by(|y: f64| y);

        if (heights.len() as i32) >= 2 {
            let mut upper: f64 = heights.take_((heights.len() as i32) / 2).average_();
            let mut lower: f64 = heights.skip_((heights.len() as i32) / 2).average_();

            if lower - upper < icon_size * 2.5 {
                let mut mid: f64 = (upper + lower) / 2.0;

                upper = mid - icon_size * 1.25;
                lower = mid + icon_size * 1.25;
            }
            this.rows = vec![upper - icon_size * 0.6, lower - icon_size * 0.6];
        } else {
            this.rows = (if carpet {
                vec![stage.y + stage.h * 0.3, stage.y + stage.h * 0.68]
            } else {
                vec![stage.y + stage.h * 0.24, stage.y + stage.h * 0.62]
            });
        }
        let mut random: Random = Random::new((if carpet { 2203 } else { 3400 }));

        let mut by_row: Vec<Vec<P>> = vec![Vec::new(), Vec::new()];

        for mut p in targets.iter().cloned() {
            by_row[(if m::abs(p.y - this.rows[0]) <= m::abs(p.y - this.rows[1]) { 0 } else { 1 }) as usize].push(p);
        }
        let mut last_release: Vec<f64> = vec![0.0; (2) as usize];

        this.rocket_u = Scale::per_meter(icon_size) * 11.65 / 13.7;
        let mut last_bomb: Vec<f64> = vec![0.0; (2) as usize];

        let mut finals: Vec<Vec<P>> = vec![Vec::new(); (2) as usize];

        for k in 0..2 {
            let mut list: Vec<P> = by_row[(k) as usize].order_by(|p: P| p.x);

            let mut last: i32 = (if carpet && (list.len() as i32) >= 2 {
                m::max(1, ((m::round(((list.len() as i32) as f64) * 0.3)) as i32))
            } else {
                0
            });

            finals[(k) as usize] = list.skip_((list.len() as i32) - last);
            list = list.take_((list.len() as i32) - last);
            let mut aims: Vec<P> = Vec::new();

            for i in 0..(list.len() as i32) {
                aims.push(list[(i) as usize]);
                if carpet {
                    aims.push(list[(i) as usize] + m::v((random.next_f64() - 0.5) * icon_size * 0.7, (random.next_f64() - 0.5) * icon_size * 0.7));
                }
            }
            for mut p in aims.order_by(|p: P| p.x) {
                let mut first: f64 = this.enter + (k as f64) * this.gap + 0.15;

                let mut rt: f64 = m::max(first, this.enter + (k as f64) * this.gap + (p.x - this.speed * this.fall * 0.5 - this.start_x) / this.speed);

                let mut from: P = this.plane_at(k, rt) + m::v(-this.span * 0.12, (random.next_f64() - 0.5) * this.span * 0.14);

                this.drops.push(RowRaidDrop {
                    plane: k,
                    from: from,
                    to: p,
                    release: rt,
                    impact: rt + this.fall,
                });
                last_release[(k) as usize] = m::max(last_release[(k) as usize], rt);
            }
            last_bomb[(k) as usize] = m::max(last_release[(k) as usize], this.enter + (k as f64) * this.gap + 0.3);
            {
                let mut j: i32 = 0;
                while j < (finals[(k) as usize].len() as i32) {
                    let mut rt: f64 = last_bomb[(k) as usize] + 0.1 + (j as f64) * 0.14;

                    let mut at: P = this.plane_at(k, rt);

                    let mut dir: V = this.plane_at(k, rt + 0.02) - this.plane_at(k, rt - 0.02);

                    dir = dir.norm();
                    let mut drop: P = at - dir * this.span * 0.05 + m::v(-dir.y, dir.x) * ((if j % 2 == 0 { 1.0 } else { -1.0 }) * this.span * 0.015);

                    let mut ignite: f64 = rt + 0.25;

                    let mut dist: f64 = (finals[(k) as usize][(j) as usize] - drop).len();

                    let mut flight: f64 = 0.55 + dist / m::max(1.0, stage.w * 1.2);

                    this.rockets.push(RowRaidRocket {
                        plane: k,
                        drop: drop,
                        v0: dir * this.speed,
                        target: finals[(k) as usize][(j) as usize],
                        release: rt,
                        ignite: ignite,
                        impact: ignite + flight,
                        seed: random.next_f64(),
                    });
                    last_release[(k) as usize] = m::max(last_release[(k) as usize], rt);
                    j += 1;
                }
            }
        }
        if !carpet {
            for k in 0..2 {
                this.climb_from[(k) as usize] = last_release[(k) as usize] + 0.25;
            }
        } else {
            for k in 0..2 {
                let mut middle: f64 = this.enter + (k as f64) * this.gap + (stage.x + stage.w * 0.5 - this.start_x) / this.speed;

                this.sweep_from[(k) as usize] = m::max(middle, last_release[(k) as usize] + 0.2);
            }
        }
        this.blasts = this
            .drops
            .select(|d: RowRaidDrop| (d.to, d.impact))
            .concat_(&this.rockets.select(|r: RowRaidRocket| (r.target, r.impact)));
        this.last_impact = (if (this.blasts.len() as i32) > 0 {
            this.blasts.max_by(|b: (P, f64)| b.1)
        } else {
            this.enter + 2.0
        });
        this.end = m::max(this.last_impact, this.enter + this.gap + (stage.right() + this.span * 1.5 - this.start_x) / this.speed);
        this
    }
    pub fn plane_at(&self, mut k: i32, mut t: f64) -> P {
        let mut x: f64 = self.start_x + self.speed * (t - self.enter - (k as f64) * self.gap);

        let mut a: f64 = t - self.sweep_from[(k) as usize] - 0.15;

        if a > 0.0 {
            x += self.speed * (a * a * 1.7 / (1.0 + a * 0.3));
        }
        let mut y: f64 = self.rows[(k) as usize] + m::sin(x / self.stage.w * 3.0 + (k as f64) * 1.7) * self.stage.h * 0.012;

        let mut c: f64 = t - self.climb_from[(k) as usize];

        if c > 0.0 {
            y -= c * c * c / (c + 0.7) * self.stage.h * 0.17;
        }
        return m::p(x, y);
    }
    pub fn heading_at(&self, mut k: i32, mut t: f64) -> f64 {
        let mut a: P = self.plane_at(k, t - 0.02);

        let mut b: P = self.plane_at(k, t + 0.02);

        return m::atan2(b.y - a.y, b.x - a.x);
    }
    pub fn rocket_at(&self, mut m: RowRaidRocket, mut t: f64) -> (P, V, bool, f64) {
        if t < m.ignite {
            let mut k: f64 = t - m.release;

            let mut dir: V = m.v0;

            dir = dir.norm();
            return (m.drop + m.v0 * k * 0.9, dir, false, 1.0 - 0.3 * k);
        }
        let mut d: f64 = m.impact - m.ignite;
        let mut q: f64 = m::clamp((t - m.ignite) / d, 0.0, 1.0);

        let mut start: P = m.drop + m.v0 * (m.ignite - m.release) * 0.9;

        let mut v0: V = m.v0 * 0.9 * d;

        let mut aim: V = m.target - start;

        aim = aim.norm();
        let mut v1: V = aim * (m.target - start).len() * 1.1;

        let mut q2: f64 = q * q;
        let mut q3: f64 = q2 * q;

        let mut pos: V = (start).v() * (2.0 * q3 - 3.0 * q2 + 1.0) + v0 * (q3 - 2.0 * q2 + q) + (m.target).v() * (-2.0 * q3 + 3.0 * q2) + v1 * (q3 - q2);

        let mut vel: V = (start).v() * (6.0 * q2 - 6.0 * q) + v0 * (3.0 * q2 - 4.0 * q + 1.0) + (m.target).v() * (-6.0 * q2 + 6.0 * q) + v1 * (3.0 * q2 - 2.0 * q);

        if vel.len2() < 1e-6 {
            vel = aim;
        }
        vel = vel.norm();
        return ((pos).p(), vel, true, 0.7 * (1.0 - q));
    }
}

impl Attack for RowRaid {
    fn reach(&self) -> f64 {
        self.reach
    }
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
        true
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        let mut u: f64 = self.span / 100.0;

        for mut m in self.rockets.iter().cloned() {
            if t < m.release || t >= m.impact {
                continue;
            }
            if t > m.ignite {
                let mut trail: Geometry = Geometry::open_new();

                {
                    let mut g: Geometry = trail.open();
                    let mut first: bool = true;

                    {
                        let mut q: f64 = m::max(m.ignite, t - 0.8);
                        while q <= t {
                            let mut p0: P = self.rocket_at(m, q).0;

                            if first {
                                g.begin_figure(p0, false, false);
                                first = false;
                            } else {
                                g.line_to(p0, true, true);
                            }
                            q += 0.04;
                        }
                    }
                }

                dc.draw_geometry(None, Some(&*ROWRAID_ROCKET_TRAIL_WIDE), &trail);
                dc.draw_geometry(None, Some(&*ROWRAID_ROCKET_TRAIL_CORE), &trail);
            }
            let (mut pos, mut dir, mut burning, mut alt) = self.rocket_at(m, t);
            Art::missile(dc, pos, dir, 0.25, burning, alt, self.rocket_u, t + m.seed);
        }
        for mut d in self.drops.iter().cloned() {
            if t < d.release || t >= d.impact {
                continue;
            }
            let mut k: f64 = (t - d.release) / self.fall;

            let mut pos: P = d.from + (d.to - d.from) * k;

            let mut heading: f64 = m::atan2(d.to.y - d.from.y, d.to.x - d.from.x);

            if self.kind == RowRaidKind::Carpet {
                Planes::bomb(dc, pos, heading, u * 1.4, 1.0 - k);
            } else {
                Planes::guided_bomb(dc, pos, heading, u * 1.6, 1.0 - k);
            }
        }
        for k in 0..2 {
            if t < self.enter + (k as f64) * self.gap {
                continue;
            }
            let mut p: P = self.plane_at(k, t);

            if p.x > self.stage.right() + self.span * 1.5 || p.y < self.stage.y - self.span * 2.0 {
                continue;
            }
            if self.kind == RowRaidKind::Carpet {
                Planes::tu22(
                    dc,
                    p,
                    self.heading_at(k, t),
                    u,
                    1.0,
                    30.0 + 35.0 * Fly::smooth((t - self.sweep_from[(k) as usize]) / 1.6),
                    Fly::smooth((t - self.sweep_from[(k) as usize] - 0.05) / 0.35),
                    t,
                );
            } else {
                Planes::su34(dc, p, self.heading_at(k, t), u, 0.45, t);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum RowRaidKind {
    #[default]
    Carpet,
    Strike,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RowRaidDrop {
    pub plane: i32,
    pub from: P,
    pub to: P,
    pub release: f64,
    pub impact: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RowRaidRocket {
    pub plane: i32,
    pub drop: P,
    pub v0: V,
    pub target: P,
    pub release: f64,
    pub ignite: f64,
    pub impact: f64,
    pub seed: f64,
}

pub const HELICOPTERRAID_ENTER: f64 = 0.3;
pub const HELICOPTERRAID_FLY_IN: f64 = 2.4;
pub const HELICOPTERRAID_FLY_OUT: f64 = 2.4;
pub const HELICOPTERRAID_VIKHRS: i32 = 12;
pub const HELICOPTERRAID_SALVOS: i32 = 20;
pub static HELICOPTERRAID_MUZZLE_FLASH: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F8FFE4A0"));
#[derive(Clone, Default, PartialEq)]
pub struct HelicopterRaid {
    pub stage: R,
    pub span: f64,
    pub u: f64,
    pub arrive: f64,
    pub leave: f64,
    pub gone: f64,
    pub in_heading: f64,
    pub out_heading: f64,
    pub entry: P,
    pub exit: P,
    pub legs: Vec<HelicopterRaidLeg>,
    pub engages: Vec<HelicopterRaidEngage>,
    pub rounds: Vec<HelicopterRaidRound>,
    pub keys: Vec<(f64, f64)>,
    pub blasts: Vec<(P, f64)>,
    pub sizes: Vec<f64>,
    pub reach: f64,
    pub last_impact: f64,
    pub end: f64,
}

impl HelicopterRaid {
    pub fn plan(&self) -> Vec<HelicopterRaidEngage> {
        self.engages.clone()
    }
    pub fn new(mut stage: R, mut targets: &[P], mut icon_size: f64, mut screens: Option<&[R]>) -> Self {
        let mut this = Self::default();
        this.stage = stage;
        this.span = Scale::per_meter(icon_size) * 13.8;
        this.u = this.span / 100.0;
        this.reach = icon_size * 0.45;
        let mut h: f64 = stage.h;

        let mut list: Vec<P> = (if (targets.len() as i32) > 0 {
            targets.to_vec()
        } else {
            vec![m::p(stage.x + stage.w / 2.0, stage.y + h / 2.0)]
        });

        let mut areas: Vec<R> = vec![stage];

        for mut a in screens.map(|l_| l_.to_vec()).unwrap_or_else(|| Vec::new()) {
            if a != stage && a.w > 0.0 {
                areas.push(a);
            }
        }
        fn screen_of_f(mut p: P, areas: &[R]) -> i32 {
            let mut i: i32 = areas.find_index_(|a: R| a.contains(p));

            return (if i >= 0 {
                i
            } else {
                m::range(0, (areas.len() as i32)).min_by_(|j: i32| (m::p(areas[(j) as usize].x + areas[(j) as usize].w / 2.0, areas[(j) as usize].y + areas[(j) as usize].h / 2.0) - p).len2())
            });
        }
        let mut spots: Vec<(P, i32)> = Vec::new();

        for s in 0..(areas.len() as i32) {
            let mut a: R = areas[(s) as usize];

            let mut k: i32 = m::clamp(((m::round(a.w / (a.h * 1.25))) as i32), 1, 3);

            for j in 0..k {
                spots.push((m::p(a.x + a.w * (((k - j) as f64) - 0.5) / (k as f64), a.y + a.h * 0.45), s));
            }
        }
        let mut pending: Vec<HelicopterRaidGroup> = list
            .group_by_(|p: P| {
                let mut s: i32 = screen_of_f(p, &areas);

                return m::range(0, (spots.len() as i32))
                    .where_(|i: i32| spots[(i) as usize].1 == s)
                    .min_by_(|i: i32| m::abs(spots[(i) as usize].0.x - p.x));
            })
            .select(|g: (i32, Vec<P>)| HelicopterRaidGroup {
                hover: m::p((spots[(g.0) as usize].0.x + g.1.average_by(|p: P| p.x)) / 2.0, spots[(g.0) as usize].0.y),
                screen: spots[(g.0) as usize].1,
                targets: g.1.to_vec(),
            });

        let mut route: Vec<HelicopterRaidGroup> = Vec::new();

        let mut on_main: Vec<HelicopterRaidGroup> = pending.where_(|g: HelicopterRaidGroup| g.screen == 0);

        let mut current: HelicopterRaidGroup = (if (on_main.len() as i32) > 0 { on_main.clone() } else { pending.clone() }).max_by_(|g: HelicopterRaidGroup| g.hover.x);

        loop {
            route.push(current.clone());
            pending.remove_item(&current);
            if (pending.len() as i32) == 0 {
                break;
            }
            let mut here: HelicopterRaidGroup = current.clone();

            let mut same: Vec<HelicopterRaidGroup> = pending.where_(|g: HelicopterRaidGroup| g.screen == here.screen);

            current = (if (same.len() as i32) > 0 { same.clone() } else { pending.clone() }).min_by_(|g: HelicopterRaidGroup| (g.hover - here.hover).len2());
        }
        this.entry = m::p(stage.right() + this.span * 1.2, stage.y + h * 0.16);
        let mut last_area: R = areas[(route[route.len() - 1].screen) as usize];

        let mut last_hover: P = route[route.len() - 1].hover;

        this.exit = m::p(
            (if last_hover.x - last_area.x < last_area.right() - last_hover.x {
                last_area.x - this.span * 1.8
            } else {
                last_area.right() + this.span * 1.8
            }),
            last_area.y - this.span,
        );
        this.in_heading = m::atan2(route[0].hover.y - this.entry.y, route[0].hover.x - this.entry.x);
        this.arrive = HELICOPTERRAID_ENTER + HELICOPTERRAID_FLY_IN;
        this.key(HELICOPTERRAID_ENTER, this.in_heading);
        this.key(this.arrive - 0.4, this.in_heading);
        let mut vikhr: i32 = HELICOPTERRAID_VIKHRS;
        let mut salvos: i32 = HELICOPTERRAID_SALVOS;
        let mut n: i32 = 0;

        let mut t: f64 = this.arrive;
        let mut heading: f64 = this.in_heading;

        let mut previous: Option<P> = None;

        for mut group in route.iter().cloned() {
            let mut hover: P = group.hover;

            if let Some(from) = previous {
                let mut travel: f64 = m::atan2(hover.y - from.y, hover.x - from.x);

                let mut move_: f64 = m::clamp(0.9 + (hover - from).len() / (h * 1.1), 1.2, 3.2);

                this.key(t + 0.35, travel);
                this.key(t + move_ - 0.35, travel);
                t += move_;
                heading = travel;
            }
            let mut leg_from: f64 = t;

            fn around_f(mut p: P, heading: f64, hover: P) -> f64 {
                let mut a: f64 = m::atan2(p.y - hover.y, p.x - hover.x) - heading;

                while a < 0.0 {
                    a += m::TAU;
                }
                while a >= m::TAU {
                    a -= m::TAU;
                }
                return a;
            }
            let mut ranked: Vec<P> = group.targets.order_by(|p: P| (p - hover).len2());

            for mut target in group.targets.order_by(|a_: P| around_f(a_, heading, hover)) {
                let mut d: V = target - hover;

                let mut aim: f64 = m::atan2(d.y, d.x);

                let mut rank: f64 = (if (ranked.len() as i32) == 1 {
                    0.5
                } else {
                    (ranked.index_of_(target) as f64) / (((ranked.len() as i32) - 1) as f64)
                });

                let mut turn: f64 = m::abs(Fly::turn(heading, aim, 1.0) - heading);

                let mut start: f64 = t + 0.1 + 0.2 * turn / m::PI;

                let mut weapon: HelicopterRaidWeapon = (if rank > 0.67 && vikhr > 0 {
                    HelicopterRaidWeapon::Vikhr
                } else {
                    (if rank >= 0.34 && salvos > 0 { HelicopterRaidWeapon::Rockets } else { HelicopterRaidWeapon::Gun })
                });

                let mut side: V = m::v(-m::sin(aim), m::cos(aim));

                let mut hit: f64 = 0.0;
                let mut done: f64 = 0.0;

                match weapon {
                    HelicopterRaidWeapon::Gun => {
                        let mut muzzle: P = hover + Fly::rot((*PLANES_KA_MUZZLE) * this.u, aim);

                        let mut back: V = d / d.len();

                        let mut speed: f64 = h * 3.0;

                        for i in 0..6 {
                            let mut jitter: f64 = m::sin((n as f64) * 12.9898 + (i as f64) * 78.233) * 0.18 * icon_size;

                            let mut to: P = target - back * (icon_size * (0.8 - 0.16 * (i as f64))) + side * jitter;

                            let mut fire: f64 = start + (i as f64) * 0.055;

                            this.rounds.push(HelicopterRaidRound {
                                from: muzzle,
                                to: to,
                                fire: fire,
                                impact: fire + (to - muzzle).len() / speed,
                                weapon: weapon,
                            });
                        }
                        hit = this.rounds[this.rounds.len() - 3].impact;
                        this.blasts.push((target, hit));
                        this.sizes.push(0.6);
                        done = start + 6.0 * 0.055 + 0.04;
                    }
                    HelicopterRaidWeapon::Rockets => {
                        salvos -= 1;
                        hit = f64::MAX;
                        for i in 0..2 {
                            let mut s: f64 = (if i == 0 { 1.0 } else { -1.0 });

                            let mut launch: P = hover + Fly::rot(m::v((*PLANES_KA_ROCKETS).x, (*PLANES_KA_ROCKETS).y * s) * this.u, aim);

                            let mut to: P = target + side * (if i == 0 { 0.15 * icon_size } else { 0.0 });

                            let mut fire: f64 = start + (i as f64) * 0.12;
                            let mut impact: f64 = fire + 0.22 + (to - launch).len() / (h * 1.7);

                            this.rounds.push(HelicopterRaidRound {
                                from: launch,
                                to: to,
                                fire: fire,
                                impact: impact,
                                weapon: weapon,
                            });
                            this.blasts.push((to, impact));
                            this.sizes.push((if i == 0 { 0.8 } else { 0.9 }));
                            hit = m::min(hit, impact);
                        }
                        done = start + 0.22;
                    }
                    _ => {
                        let mut s: f64 = (if vikhr % 2 == 0 { 1.0 } else { -1.0 });

                        vikhr -= 1;
                        let mut launch: P = hover + Fly::rot(m::v((*PLANES_KA_VIKHR).x, (*PLANES_KA_VIKHR).y * s) * this.u, aim);

                        let mut impact: f64 = start + 0.35 + (target - launch).len() / (h * 1.6);

                        this.rounds.push(HelicopterRaidRound {
                            from: launch,
                            to: target,
                            fire: start,
                            impact: impact,
                            weapon: weapon,
                        });
                        this.blasts.push((target, impact));
                        this.sizes.push(1.15);
                        hit = impact;
                        done = impact + 0.05;
                    }
                }
                this.engages.push(HelicopterRaidEngage {
                    target: target,
                    weapon: weapon,
                    aim: aim,
                    start: start,
                    done: done,
                    hit: hit,
                    hover: hover,
                });
                this.key(start, aim);
                this.key(done, aim);
                heading = aim;
                t = done;
                n += 1;
            }
            this.legs.push(HelicopterRaidLeg { hover: hover, from: leg_from, to: t });
            previous = Some(hover);
        }
        this.leave = t + 0.3;
        this.out_heading = m::atan2(this.exit.y - last_hover.y, this.exit.x - last_hover.x);
        this.gone = this.leave + HELICOPTERRAID_FLY_OUT;
        this.key(this.leave + 0.5, this.out_heading);
        this.key(this.gone, this.out_heading);
        this.last_impact = this.blasts.max_by(|b: (P, f64)| b.1);
        this.end = m::max(this.last_impact + 0.5, this.gone);
        this
    }
    pub fn key(&mut self, mut t: f64, mut heading: f64) {
        if (self.keys.len() as i32) > 0 && t <= self.keys[self.keys.len() - 1].0 {
            t = self.keys[self.keys.len() - 1].0 + 0.01;
        }
        self.keys.push((t, heading));
    }
    pub fn heading_at(&self, mut t: f64) -> f64 {
        if t <= self.keys[0].0 {
            return self.keys[0].1;
        }
        for i in 1..(self.keys.len() as i32) {
            if t < self.keys[(i) as usize].0 {
                return Fly::turn(
                    self.keys[(i - 1) as usize].1,
                    self.keys[(i) as usize].1,
                    Fly::smooth((t - self.keys[(i - 1) as usize].0) / (self.keys[(i) as usize].0 - self.keys[(i - 1) as usize].0)),
                );
            }
        }
        return self.keys[self.keys.len() - 1].1;
    }
    pub fn pose(&self, mut t: f64) -> (P, f64, f64) {
        let mut bob: V = m::v(0.0, m::sin(t * 2.3) * self.span * 0.012);

        let mut heading: f64 = self.heading_at(t);

        if t < self.arrive {
            let mut k: f64 = Fly::ease_out((t - HELICOPTERRAID_ENTER) / HELICOPTERRAID_FLY_IN);

            let mut first: P = self.legs[0].hover;

            let mut control: P = m::p((self.entry.x + first.x) / 2.0, m::min(self.entry.y, first.y) - self.stage.h * 0.06);

            return (Fly::bez(self.entry, control, first, k) + bob, heading, 0.5 - 0.15 * k);
        }
        if t >= self.leave {
            let mut q: f64 = Fly::ease_in((t - self.leave) / HELICOPTERRAID_FLY_OUT);

            let mut last: P = self.legs[self.legs.len() - 1].hover;

            return (last + (self.exit - last) * q + bob, heading, 0.35 + 0.3 * q);
        }
        for i in 1..(self.legs.len() as i32) {
            if t >= self.legs[(i - 1) as usize].to && t < self.legs[(i) as usize].from {
                let mut k: f64 = Fly::smooth((t - self.legs[(i - 1) as usize].to) / (self.legs[(i) as usize].from - self.legs[(i - 1) as usize].to));

                return (
                    self.legs[(i - 1) as usize].hover + (self.legs[(i) as usize].hover - self.legs[(i - 1) as usize].hover) * k + bob,
                    heading,
                    0.35 + 0.08 * m::sin(k * m::PI),
                );
            }
        }
        let mut leg: HelicopterRaidLeg = self.legs.last_optby(|l: HelicopterRaidLeg| t >= l.from).unwrap_or(self.legs[0]);

        return (leg.hover + bob, heading, 0.35);
    }
}

impl Attack for HelicopterRaid {
    fn blasts(&self) -> Vec<(P, f64)> {
        self.blasts.clone()
    }
    fn blast_sizes(&self) -> Option<Vec<f64>> {
        Some(self.sizes.clone())
    }
    fn reach(&self) -> f64 {
        self.reach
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
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        let (mut pos, mut heading, mut altitude) = self.pose(t);
        for mut r in self.rounds.iter().cloned() {
            let mut age: f64 = t - r.fire;

            if age < 0.0 {
                continue;
            }
            let mut flight: f64 = r.impact - r.fire;
            let mut k: f64 = m::clamp(age / flight, 0.0, 1.0);

            match r.weapon {
                HelicopterRaidWeapon::Gun => {
                    if k < 1.0 {
                        Planes::tracer(dc, r.from, r.from + (r.to - r.from) * k, self.u);
                    } else if t - r.impact < 0.5 {
                        Planes::gun_hit(dc, r.to, t - r.impact, self.u);
                    }
                }
                HelicopterRaidWeapon::Rockets => {
                    if k < 1.0 {
                        Planes::rocket(dc, r.from, r.from + (r.to - r.from) * k, self.u * 1.2, t);
                    }
                }
                _ => {
                    let mut eased: f64 = m::pow(k, 1.35);

                    let mut at: P = r.from + (r.to - r.from) * eased;

                    let mut fade: f64 = (if k < 1.0 { 1.0 } else { 1.0 - (t - r.impact) / 0.9 });

                    if fade > 0.0 {
                        Planes::vikhr_trail(dc, r.from, at, self.u, fade);
                    }
                    if k < 1.0 {
                        Planes::laser(dc, pos + Fly::rot((*PLANES_KA_SENSOR) * self.u, heading), r.to, self.u, 0.55 + 0.3 * m::sin(t * 41.0));
                        Planes::vikhr(dc, at, m::atan2(r.to.y - r.from.y, r.to.x - r.from.x), self.u);
                    }
                }
            }
        }
        if t < HELICOPTERRAID_ENTER || t > self.gone {
            return;
        }
        Planes::ka52(dc, pos, heading, self.u, altitude, t, true);
        for mut r in self.rounds.iter().cloned() {
            let mut age: f64 = t - r.fire;
            let mut life: f64 = (if r.weapon == HelicopterRaidWeapon::Gun {
                0.045
            } else {
                (if r.weapon == HelicopterRaidWeapon::Rockets { 0.09 } else { 0.15 })
            });

            if age < 0.0 || age >= life {
                continue;
            }
            let mut size: f64 = (if r.weapon == HelicopterRaidWeapon::Gun {
                3.2
            } else {
                (if r.weapon == HelicopterRaidWeapon::Rockets { 6.0 } else { 8.0 })
            });

            let mut dir: V = r.to - r.from;

            dir = dir.norm();
            Soft::draw(dc, &*HELICOPTERRAID_MUZZLE_FLASH, r.from + dir * 4.0 * self.u, size * self.u, size * 0.7 * self.u, 1.0 - age / life, 64);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum HelicopterRaidWeapon {
    #[default]
    Gun,
    Rockets,
    Vikhr,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct HelicopterRaidEngage {
    pub target: P,
    pub weapon: HelicopterRaidWeapon,
    pub aim: f64,
    pub start: f64,
    pub done: f64,
    pub hit: f64,
    pub hover: P,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct HelicopterRaidLeg {
    pub hover: P,
    pub from: f64,
    pub to: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct HelicopterRaidRound {
    pub from: P,
    pub to: P,
    pub fire: f64,
    pub impact: f64,
    pub weapon: HelicopterRaidWeapon,
}

#[derive(Clone, PartialEq, Default)]
pub struct HelicopterRaidGroup {
    pub hover: P,
    pub screen: i32,
    pub targets: Vec<P>,
}

pub static BEARRAID_TRAIL_WIDE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#28E6E6EB", 6.0));
pub static BEARRAID_TRAIL_CORE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#6EF5F5FA", 1.6));
#[derive(Clone, Default, PartialEq)]
pub struct BearRaid {
    pub reach: f64,
    pub stage: R,
    pub span: f64,
    pub speed: f64,
    pub start_x: f64,
    pub enter: f64,
    pub missiles: Vec<BearRaidMissile>,
    pub blasts: Vec<(P, f64)>,
    pub last_impact: f64,
    pub end: f64,
}

impl BearRaid {
    pub fn new(mut stage: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.reach = f64::INFINITY;
        this.enter = 0.3;
        this.stage = stage;
        this.span = Scale::per_meter(icon_size) * 44.7;
        this.speed = stage.w * 0.12;
        this.start_x = stage.x - this.span;
        let mut u: f64 = this.span / 100.0;

        let mut random: Random = Random::new(95);

        this.missiles = vec![Default::default(); (targets.len() as i32) as usize];
        for i in 0..(this.missiles.len() as i32) {
            let mut rt: f64 = this.enter + 0.9 + (i as f64) * 0.32;

            let mut pos: P = this.plane_at(rt);

            let mut side: f64 = (if i % 2 == 0 { 1.0 } else { -1.0 });

            let mut station: V = PLANES_BEAR_STATIONS[((i / 2) % 2) as usize];

            let mut drop: P = pos + m::v(station.x * u, side * station.y * u);

            let mut ignite: f64 = rt + 0.5;

            let mut flight: f64 = 1.3 + (targets[(i) as usize] - drop).len() / m::max(1.0, stage.w * 0.5);

            this.missiles[(i) as usize] = BearRaidMissile {
                drop: drop,
                v0: m::v(this.speed, 0.0),
                target: targets[(i) as usize],
                release: rt,
                ignite: ignite,
                impact: ignite + flight,
                seed: random.next_f64(),
            };
        }
        this.blasts = this.missiles.select(|m: BearRaidMissile| (m.target, m.impact));
        this.last_impact = (if (this.missiles.len() as i32) > 0 {
            this.missiles.max_by(|m: BearRaidMissile| m.impact)
        } else {
            this.enter + 3.0
        });
        this.end = m::max(this.last_impact, this.enter + (stage.right() + this.span * 1.3 - this.start_x) / this.speed);
        this
    }
    pub fn plane_at(&self, mut t: f64) -> P {
        let mut x: f64 = self.start_x + self.speed * (t - self.enter);

        return m::p(x, self.stage.y + self.stage.h * 0.15 + m::sin(x / self.stage.w * 2.0) * self.stage.h * 0.015);
    }
    pub fn missile_at(&self, mut m: BearRaidMissile, mut t: f64) -> (P, V, f64, bool, f64) {
        if t < m.ignite {
            let mut k: f64 = t - m.release;

            let mut dir0: V = m.v0;

            dir0 = dir0.norm();
            return (m.drop + m.v0 * k * 0.85, dir0, 0.0, false, 1.0 - 0.35 * k);
        }
        let mut d: f64 = m.impact - m.ignite;
        let mut u: f64 = m::clamp((t - m.ignite) / d, 0.0, 1.0);

        let mut start: P = m.drop + m.v0 * (m.ignite - m.release) * 0.85;

        let mut v0: V = m.v0 * 0.3 * d;

        let mut aim: V = m.target - start;

        aim = aim.norm();
        let mut v1: V = (aim * 0.7 + m::v(0.0, 0.3)) * (m.target - start).len() * 1.2;

        let mut u2: f64 = u * u;
        let mut u3: f64 = u2 * u;

        let mut pos: V = (start).v() * (2.0 * u3 - 3.0 * u2 + 1.0) + v0 * (u3 - 2.0 * u2 + u) + (m.target).v() * (-2.0 * u3 + 3.0 * u2) + v1 * (u3 - u2);

        let mut vel: V = (start).v() * (6.0 * u2 - 6.0 * u) + v0 * (3.0 * u2 - 4.0 * u + 1.0) + (m.target).v() * (-6.0 * u2 + 6.0 * u) + v1 * (3.0 * u2 - 2.0 * u);

        if vel.len2() < 1e-6 {
            vel = aim;
        }
        vel = vel.norm();
        return ((pos).p(), vel, Fly::smooth((t - m.ignite) / 0.35), true, 0.65 * (1.0 - u));
    }
}

impl Attack for BearRaid {
    fn reach(&self) -> f64 {
        self.reach
    }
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
        true
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        let mut u: f64 = self.span / 100.0;

        for mut m in self.missiles.iter().cloned() {
            if t < m.ignite || t >= m.impact {
                continue;
            }
            let mut trail: Geometry = Geometry::open_new();

            {
                let mut g: Geometry = trail.open();
                let mut first: bool = true;

                {
                    let mut q: f64 = m::max(m.ignite, t - 0.9);
                    while q <= t {
                        let mut p: P = self.missile_at(m, q).0;

                        if first {
                            g.begin_figure(p, false, false);
                            first = false;
                        } else {
                            g.line_to(p, true, true);
                        }
                        q += 0.05;
                    }
                }
            }

            dc.draw_geometry(None, Some(&*BEARRAID_TRAIL_WIDE), &trail);
            dc.draw_geometry(None, Some(&*BEARRAID_TRAIL_CORE), &trail);
        }
        for mut m in self.missiles.iter().cloned() {
            if t < m.release || t >= m.impact {
                continue;
            }
            let (mut pos, mut dir, mut fold, mut burning, mut alt) = self.missile_at(m, t);
            Art::missile(dc, pos, dir, fold, burning, alt, u * 0.9, t + m.seed);
        }
        let mut plane: P = self.plane_at(t);

        if t >= self.enter && plane.x < self.stage.right() + self.span * 1.3 {
            let mut a: P = self.plane_at(t - 0.02);

            let mut b: P = self.plane_at(t + 0.02);

            Planes::tu95(dc, plane, m::atan2(b.y - a.y, b.x - a.x), u, 1.0, t);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BearRaidMissile {
    pub drop: P,
    pub v0: V,
    pub target: P,
    pub release: f64,
    pub ignite: f64,
    pub impact: f64,
    pub seed: f64,
}

pub const AIRBORNERAID_FREEFALL: f64 = 0.35;
pub const AIRBORNERAID_DESCENT: f64 = 2.4;
pub const AIRBORNERAID_CARRY: f64 = 2.2;
#[derive(Clone, Default, PartialEq)]
pub struct AirborneRaid {
    pub stage: R,
    pub span: f64,
    pub speed: f64,
    pub start_x: f64,
    pub icon_size: f64,
    pub enter: f64,
    pub jumpers: Vec<AirborneRaidJumper>,
    pub blasts: Vec<(P, f64)>,
    pub last_impact: f64,
    pub end: f64,
}

impl AirborneRaid {
    pub fn new(mut stage: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.enter = 0.3;
        this.stage = stage;
        this.icon_size = icon_size;
        this.span = Scale::per_meter(icon_size) * 45.3;
        this.speed = stage.w * 0.14;
        this.start_x = stage.x - this.span;
        let mut random: Random = Random::new(76);

        let mut last: f64 = 0.0;

        for mut p in targets.order_by(|p: P| p.x) {
            let mut drift: f64 = this.speed * AIRBORNERAID_DESCENT * 0.3;

            let mut jump: f64 = m::max(m::max(this.enter + 0.5, last + 0.12), this.enter + (p.x - drift + this.span * 0.45 - this.start_x) / this.speed);

            last = jump;
            let mut exit: P = this.plane_at(jump) + m::v(-this.span * 0.46, (random.next_f64() - 0.5) * this.span * 0.05);

            let mut dl: f64 = p.x - stage.x;
            let mut dr: f64 = stage.right() - p.x;
            let mut db: f64 = stage.bottom() - p.y;

            let mut away: V = (if dl <= dr && dl <= db {
                m::v(-1.0, 0.0)
            } else {
                (if dr <= db { m::v(1.0, 0.0) } else { m::v(0.0, 1.0) })
            });

            this.jumpers.push(AirborneRaidJumper {
                exit: exit,
                land: p,
                jump: jump,
                touch: jump + AIRBORNERAID_FREEFALL + AIRBORNERAID_DESCENT,
                away: away * icon_size * 2.4,
                turn: random.next_f64() * m::TAU,
            });
        }
        this.blasts = this.jumpers.select(|j: AirborneRaidJumper| (j.land, j.touch));
        this.last_impact = (if (this.jumpers.len() as i32) > 0 {
            this.jumpers.max_by(|j: AirborneRaidJumper| j.touch)
        } else {
            this.enter + 3.0
        });
        this.end = m::max(this.last_impact + AIRBORNERAID_CARRY, this.enter + (stage.right() + this.span * 1.3 - this.start_x) / this.speed);
        this
    }
    pub fn plane_at(&self, mut t: f64) -> P {
        let mut x: f64 = self.start_x + self.speed * (t - self.enter);

        return m::p(x, self.stage.y + self.stage.h * 0.2 + m::sin(x / self.stage.w * 2.4) * self.stage.h * 0.012);
    }
}

impl Attack for AirborneRaid {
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
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        let mut u: f64 = self.span / 100.0;
        let mut radius: f64 = m::max(self.span * 0.06, self.icon_size * 0.45);

        for mut j in self.jumpers.iter().cloned() {
            if t < j.jump {
                continue;
            }
            if t < j.touch {
                let mut fallen: f64 = t - j.jump;

                let mut s: f64 = m::clamp((fallen - AIRBORNERAID_FREEFALL) / AIRBORNERAID_DESCENT, 0.0, 1.0);

                let mut start: P = j.exit + m::v(self.speed * 0.25 * m::min(fallen, AIRBORNERAID_FREEFALL), 0.0);

                let mut pos: P = start + (j.land - start) * Fly::ease_out(s);

                let mut open: f64 = Fly::smooth((fallen - AIRBORNERAID_FREEFALL) / 0.35);
                let mut alt: f64 = 1.0 - s;

                let mut r: f64 = radius * (0.6 + 0.4 * alt);

                dc.push_transform(Mat::shift(alt * 100.0 * u * 0.16, alt * 100.0 * u * 0.26));
                dc.draw_ellipse(Some(&*FLY_SHADOW), None, pos, r * open, r * open);
                dc.pop();
                Planes::parachute(dc, pos, r, open, 0.0, j.turn + t * 0.4);
                continue;
            }
            let mut after: f64 = t - j.touch;

            if after < 0.7 {
                Planes::parachute(dc, j.land + m::v(after * self.icon_size * 0.4, 0.0), radius * 0.6, 1.0, m::clamp(after / 0.7, 0.0, 1.0), j.turn);
            }
            if after < 0.25 || after > AIRBORNERAID_CARRY {
                continue;
            }
            let mut walk: f64 = after - 0.25;

            let mut at: P = j.land + j.away * walk;

            let mut fade: f64 = m::clamp((AIRBORNERAID_CARRY - after) / 0.4, 0.0, 1.0);

            Planes::carrier(dc, at, m::atan2(j.away.y, j.away.x), self.icon_size * 0.7, walk * 9.0, fade);
        }
        let mut plane: P = self.plane_at(t);

        if t >= self.enter && plane.x < self.stage.right() + self.span * 1.3 {
            let mut ramp: bool = self.jumpers.any_(|j: AirborneRaidJumper| t > j.jump - 0.8 && t < j.jump + 0.6);

            Planes::il76(dc, plane, 0.0, u, 1.0, ramp);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct AirborneRaidJumper {
    pub exit: P,
    pub land: P,
    pub jump: f64,
    pub touch: f64,
    pub away: V,
    pub turn: f64,
}

pub static PLANES_HERC_BODY: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M50,0 C50,-0.9 49.4,-1.7 48,-2.0 L45,-2.9 L42,-4.2 L39,-5.7 L36,-6.5 L33,-7.0 L30,-7.3 L-22,-7.4 L-25,-7.3 L-30,-6.4 L-35,-5.6 L-40,-4.4 L-45,-2.8 L-48,-1.6 L-50,-0.7 L-50,0.7 L-48,1.6 L-45,2.8 L-40,4.4 L-35,5.6 L-30,6.4 L-25,7.3 L-22,7.4 L30,7.3 L33,7.0 L36,6.5 L39,5.7 L42,4.2 L45,2.9 L48,2.0 C49.4,1.7 50,0.9 50,0 Z",
    )
});
pub static PLANES_HERC_WING: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(&Planes::full(&vec![
        (11.2, 0.0),
        (11.2, 7.5),
        (11.0, 22.0),
        (10.6, 38.0),
        (10.3, 54.0),
        (10.1, 62.0),
        (10.0, 66.0),
        (9.3, 68.2),
        (6.5, 68.7),
        (0.6, 67.8),
        (-0.6, 65.0),
        (-1.2, 62.0),
        (-2.0, 54.0),
        (-3.0, 46.0),
        (-4.0, 38.0),
        (-5.0, 30.0),
        (-6.0, 22.0),
        (-6.4, 7.5),
        (-6.4, 0.0),
    ]))
});
pub static PLANES_HERC_TAIL: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M-30,0 L-31.5,7 L-36.5,26.4 C-36.8,27.2 -37.6,27.4 -38.4,27.4 L-41.2,27.4 C-42,27.4 -42.6,27 -42.6,26.2 L-44.4,7 L-45,0 Z"));
pub static PLANES_HERC_SPONSONS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M6,7.3 C4,8.7 -9,8.9 -14,7.3 Z"));
pub static PLANES_HERC_FIN: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-18,0 C-26,-0.8 -36,-1.3 -42,-1.2 L-49,-0.6 L-49,0.6 L-42,1.2 C-36,1.3 -26,0.8 -18,0 Z"));
pub static PLANES_HERC_GLASS: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M46.9,-0.3 L46.6,-2.2 L45.6,-2.4 L45.8,-0.3 Z M46.9,0.3 L46.6,2.2 L45.6,2.4 L45.8,0.3 Z M45.4,-2.6 L44.2,-3.9 L43.2,-3.9 L44.6,-2.6 Z M45.4,2.6 L44.2,3.9 L43.2,3.9 L44.6,2.6 Z M44.8,-1.9 L43.4,-1.9 L43.4,-0.5 L44.8,-0.5 Z M44.8,1.9 L43.4,1.9 L43.4,0.5 L44.8,0.5 Z",
    )
});
pub static PLANES_HERC_RADOME: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M50,0 C50,-0.9 49.4,-1.7 48,-2.0 L46.6,-2.4 L46.6,2.4 L48,2.0 C49.4,1.7 50,0.9 50,0 Z"));
pub static PLANES_HERC_FRAMES: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M40,-6.1 L40,6.1 M30,-7.5 L30,7.5 M20,-7.5 L20,7.5 M-12,-7.5 L-12,7.5 M-22,-7.5 L-22,7.5 M-30,-6.4 L-30,6.4 M11.2,-7.4 L-6.4,-7.4 M11.2,7.4 L-6.4,7.4 M-26,-6.6 L-46,-2.4 M-26,6.6 L-46,2.4",
    )
});
pub static PLANES_HERC_HATCHES: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M38,-1.6 L35,-1.6 L35,1.6 L38,1.6 Z M16,-1.4 L13.4,-1.4 L13.4,1.4 L16,1.4 Z M-8,-1.4 L-10.6,-1.4 L-10.6,1.4 L-8,1.4 Z"));
pub static PLANES_HERC_CONTROLS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-4.2,9 L-1.4,60 M-4.2,-9 L-1.4,-60 M-38.6,6 L-40.2,26 M-38.6,-6 L-40.2,-26 M-44,0 L-49,0"));
pub static PLANES_NAV_RED: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FF3030"));
pub static PLANES_NAV_GREEN: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E040FF80"));
pub static PLANES_BEACON: LazyLock<Brush> = LazyLock::new(|| Art::glow("#D0FF3020"));
pub static PLANES_EXHAUST: LazyLock<Brush> = LazyLock::new(|| Fly::b("#24282C"));
pub static PLANES_HF_WIRE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#40262A2E", 0.2));
pub static PLANES_ANTENNA: LazyLock<Pen> = LazyLock::new(|| Fly::p("#262A2E", 0.6));
pub static PLANES_GUN_LIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#646C74"));
pub static PLANES_GUN_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#565E66"));
pub static PLANES_GUN_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3338"));
pub static PLANES_GUN_METAL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1E2226"));
pub static PLANES_GUN_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#33393F", 0.35));
pub static PLANES_GUN_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#4A5158", 0.25));
pub static PLANES_GUN_BARREL: LazyLock<Pen> = LazyLock::new(|| Fly::p("#1E2226", 0.9));
pub static PLANES_GUN_BARREL_THIN: LazyLock<Pen> = LazyLock::new(|| Fly::p("#1E2226", 0.45));
pub static PLANES_HERC_ENGINES: LazyLock<Vec<f64>> = LazyLock::new(|| vec![17.4, 35.1]);
pub static PLANES_GUN25: LazyLock<V> = LazyLock::new(|| m::v(23.0, -10.4));
pub static PLANES_GUN40: LazyLock<V> = LazyLock::new(|| m::v(-10.0, -12.8));
pub static PLANES_GUN105: LazyLock<V> = LazyLock::new(|| m::v(-17.0, -13.9));
impl Planes {
    pub fn turned(mut dc: &Dc, mut mount: P, mut aim: f64, mut draw: &dyn Fn()) {
        dc.push_transform(Mat::shift(mount.x, mount.y));
        dc.push_transform(Mat::turn(180.0 + aim * 180.0 / m::PI));
        draw();
        dc.pop();
        dc.pop();
    }
    pub fn full(mut half: &[(f64, f64)]) -> String {
        let mut pts: Vec<(f64, f64)> = half.concat_(&half.reverse_().where_(|p: (f64, f64)| p.1 != 0.0).select(|p: (f64, f64)| (p.0, -p.1)));

        return format!("{}{}", format!("{}{}", "M", pts.select(|p: (f64, f64)| format!("{},{}", p.0, p.1)).join(" L")), " Z");
    }
    pub fn ac130(mut dc: &Dc, mut at: P, mut heading: f64, mut u: f64, mut altitude: f64, mut t: f64, mut aim: (f64, f64, f64), mut recoil: f64) {
        Fly::shadow_of(dc, at, heading, u, altitude, &[&*PLANES_HERC_WING, &*PLANES_HERC_TAIL, &*PLANES_HERC_BODY]);
        dc.push_transform(Fly::frame(at, heading, u));
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(Some(&*PLANES_GUN_SHADE), Some(&*PLANES_GUN_EDGE), m::r(-6.0, 26.5 * s - 1.8, 23.0, 3.6), 1.8, 1.8);
            for mut y in PLANES_HERC_ENGINES.iter().cloned() {
                dc.draw_rounded_rectangle(Some(&*PLANES_GUN_LIGHT), Some(&*PLANES_GUN_EDGE), m::r(4.0, y * s - 2.1, 17.6, 4.2), 2.1, 2.1);
            }
        }
        dc.draw_geometry(Some(&*PLANES_GUN_SHADE), Some(&*PLANES_GUN_EDGE), &*PLANES_HERC_TAIL);
        dc.draw_geometry(Some(&*PLANES_GUN_SHADE), Some(&*PLANES_GUN_EDGE), &*PLANES_HERC_SPONSONS);
        dc.draw_geometry(Some(&*PLANES_GUN_LIGHT), Some(&*PLANES_GUN_EDGE), &*PLANES_HERC_BODY);
        dc.draw_rounded_rectangle(Some(&*PLANES_GUN_DARK), Some(&*PLANES_GUN_EDGE), m::r((*PLANES_GUN25).x - 2.0, -8.3, 4.0, 1.4), 0.5, 0.5);
        dc.draw_rounded_rectangle(Some(&*PLANES_GUN_DARK), Some(&*PLANES_GUN_EDGE), m::r((*PLANES_GUN40).x - 1.7, -8.4, 3.4, 1.6), 0.5, 0.5);
        dc.draw_rounded_rectangle(Some(&*PLANES_GUN_DARK), Some(&*PLANES_GUN_EDGE), m::r((*PLANES_GUN105).x - 2.3, -8.6, 4.6, 2.0), 0.6, 0.6);
        Planes::turned(dc, m::p((*PLANES_GUN25).x, -7.9), aim.0, &|| {
            dc.draw_rounded_rectangle(Some(&*PLANES_GUN_METAL), None, m::r(-0.75, 0.0, 1.5, 1.2), 0.4, 0.4);
            for b in -2..=2 {
                dc.draw_line(&*PLANES_GUN_BARREL_THIN, m::p((b as f64) * 0.26, 1.0), m::p((b as f64) * 0.26, 2.4));
            }
            dc.draw_rounded_rectangle(None, Some(&*PLANES_GUN_BARREL_THIN), m::r(-0.7, 2.2, 1.4, 0.35), 0.15, 0.15);
        });
        Planes::turned(dc, m::p((*PLANES_GUN40).x, -7.9), aim.1, &|| {
            dc.draw_rectangle(Some(&*PLANES_GUN_METAL), None, m::r(-0.6, 0.0, 1.2, 1.3));
            dc.draw_line(&*PLANES_GUN_BARREL, m::p(0.0, 1.2), m::p(0.0, 4.0));
            dc.draw_geometry(Some(&*PLANES_GUN_METAL), None, &Fly::g("M-0.35,4 L0.35,4 L0.6,4.9 L-0.6,4.9 Z"));
        });
        Planes::turned(dc, m::p((*PLANES_GUN105).x, -8.0), aim.2, &|| {
            let mut back: f64 = -1.6 * recoil;

            dc.draw_rectangle(Some(&*PLANES_GUN_METAL), None, m::r(-1.0, 0.0, 2.0, 1.5));
            dc.draw_line(&Fly::p("#1E2226", 1.3), m::p(0.0, 1.3 + back), m::p(0.0, 5.4 + back));
            dc.draw_rectangle(Some(&*PLANES_GUN_METAL), None, m::r(-1.0, 4.6 + back, 2.0, 0.55));
            dc.draw_rectangle(Some(&*PLANES_GUN_METAL), None, m::r(-1.0, 5.35 + back, 2.0, 0.5));
        });
        dc.draw_geometry(Some(&*PLANES_GUN_SHADE), Some(&*PLANES_GUN_EDGE), &*PLANES_HERC_WING);
        for mut s in vec![-1.0, 1.0] {
            for mut y in PLANES_HERC_ENGINES.iter().cloned() {
                dc.draw_rounded_rectangle(Some(&*PLANES_GUN_LIGHT), Some(&*PLANES_GUN_EDGE), m::r(-5.0, y * s - 1.3, 17.0, 2.6), 1.3, 1.3);
            }
            dc.draw_line(&*PLANES_GUN_SEAM, m::p(-5.0, 9.0 * s), m::p(-1.6, 60.0 * s));
        }
        dc.draw_geometry(Some(&*PLANES_GUN_SHADE), Some(&*PLANES_GUN_EDGE), &*PLANES_HERC_FIN);
        dc.draw_geometry(Some(&*PLANES_GUN_LIGHT), Some(&*PLANES_GUN_EDGE), &*PLANES_HERC_RADOME);
        dc.draw_geometry(None, Some(&*PLANES_GUN_SEAM), &*PLANES_HERC_FRAMES);
        dc.draw_geometry(None, Some(&*PLANES_GUN_SEAM), &*PLANES_HERC_HATCHES);
        dc.draw_geometry(None, Some(&*PLANES_GUN_SEAM), &*PLANES_HERC_CONTROLS);
        dc.draw_geometry(Some(&*PLANES_GUN_DARK), Some(&*PLANES_GUN_EDGE), &*PLANES_HERC_GLASS);
        dc.draw_line(&*PLANES_HF_WIRE, m::p(40.0, 0.0), m::p(-30.0, 0.0));
        dc.draw_line(&*PLANES_ANTENNA, m::p(28.0, -0.8), m::p(26.4, -0.8));
        dc.draw_line(&*PLANES_ANTENNA, m::p(6.0, 0.9), m::p(4.6, 0.9));
        dc.draw_ellipse(Some(&*PLANES_GUN_METAL), None, m::p(18.0, 0.0), 0.9, 0.9);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_ellipse(Some(&*PLANES_GUN_METAL), Some(&*PLANES_GUN_EDGE), m::p(-33.0, 6.6 * s), 0.9, 0.9);
            dc.draw_rounded_rectangle(Some(&*PLANES_GUN_DARK), None, m::r(-27.0, 7.2 * s - 0.4, 3.0, 0.8), 0.3, 0.3);
            for mut y in PLANES_HERC_ENGINES.iter().cloned() {
                dc.draw_rounded_rectangle(Some(&*PLANES_EXHAUST), None, m::r(-3.2, y * s - 0.55, 4.2, 1.1), 0.5, 0.5);
            }
        }
        dc.draw_ellipse(Some(&*PLANES_GUN_METAL), Some(&*PLANES_GUN_EDGE), m::p(40.0, -6.6), 1.5, 1.5);
        dc.draw_ellipse(Some(&*PLANES_GUN_METAL), Some(&*PLANES_GUN_EDGE), m::p(36.0, -7.2), 1.1, 1.1);
        Soft::draw(dc, &*PLANES_NAV_RED, m::p(8.2, -68.4), 1.6, 1.6, 1.0, 64);
        Soft::draw(dc, &*PLANES_NAV_GREEN, m::p(8.2, 68.4), 1.6, 1.6, 1.0, 64);
        Soft::draw(
            dc,
            &*PLANES_BEACON,
            m::p(10.0, 0.0),
            (if (t % 1.1) < 0.12 { 2.4 } else { 0.9 }),
            (if (t % 1.1) < 0.12 { 2.4 } else { 0.9 }),
            1.0,
            64,
        );
        for mut s in vec![-1.0, 1.0] {
            for mut y in PLANES_HERC_ENGINES.iter().cloned() {
                dc.draw_rectangle(Some(&*PLANES_PROP_DISC), None, m::r(21.0, y * s - 6.9, 1.6, 13.8));
                Planes::propeller_2(dc, 21.6, y * s, t * 22.0 + y, 1, 6.9);
                dc.draw_ellipse(Some(&*PLANES_GUN_LIGHT), Some(&*PLANES_GUN_EDGE), m::p(22.4, y * s), 1.4, 1.3);
            }
        }
        dc.pop();
    }
}

pub const GUNSHIPRAID_WARM: f64 = 2.8;
pub const GUNSHIPRAID_PER: f64 = 0.62;
pub static GUNSHIPRAID_FLASH: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F8FFE6A8"));
pub static GUNSHIPRAID_SMOKE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#80B8B4AE"));
#[derive(Clone, Default)]
pub struct GunshipRaid {
    pub path: Vec<GunshipRaidSegment>,
    pub shots: Vec<GunshipRaidShot>,
    pub span: f64,
    pub u: f64,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
    pub orbits: i32,
    pub track: Option<FlightTrack>,
}

impl GunshipRaid {
    pub fn new(mut stage: R, mut targets: &[P], mut icon_size: f64, mut screens: Option<&[R]>) -> Self {
        let mut this = Self::default();
        this.span = Scale::per_meter(icon_size) * 40.4;
        this.u = this.span / 137.0;
        this.reach = icon_size * 0.5;
        let mut speed: f64 = m::max(stage.h * 0.36, this.span * 1.6);

        let mut random: Random = Random::new(130);

        let mut groups: Vec<GunshipRaidGroup> = GunshipRaid::gather(targets, icon_size * 2.4);

        let mut pos: P = m::p(stage.right() + this.span * 1.2, stage.y + stage.h * 0.2);

        let mut dir: V = m::v(-1.0, 0.15);

        dir = dir.norm();
        let mut t: f64 = 0.3;

        let mut blasts: Vec<(P, f64)> = Vec::new();

        let mut sizes: Vec<f64> = Vec::new();

        let mut pending: Vec<GunshipRaidGroup> = groups.to_vec();

        let mut orbits: i32 = 0;

        while (pending.len() as i32) > 0 {
            let mut here: P = pos;

            let mut g: GunshipRaidGroup = pending.order_by(|x: GunshipRaidGroup| (x.center - here).len2()).first_();

            pending.remove_item(&g);
            orbits += 1;
            let mut radius: f64 = m::max(g.radius + icon_size * 1.8, this.span * 0.85);

            let mut screen: R = screens.map(|v1| v1.first_orby(|r: R| r.contains(g.center))).unwrap_or(stage);

            if screen.is_empty() {
                screen = stage;
            }
            radius = m::min(radius, m::max(this.span * 0.6, m::min(screen.w, screen.h) / 2.0 - this.span * 0.55));
            let mut inset: f64 = radius + this.span * 0.55;

            let mut orbit: P = m::p(
                (if screen.w > 2.0 * inset {
                    m::clamp(g.center.x, screen.x + inset, screen.right() - inset)
                } else {
                    screen.x + screen.w / 2.0
                }),
                (if screen.h > 2.0 * inset {
                    m::clamp(g.center.y, screen.y + inset, screen.bottom() - inset)
                } else {
                    screen.y + screen.h / 2.0
                }),
            );

            let mut away: V = pos - orbit;

            if away.len2() < 1.0 {
                away = m::v(1.0, 0.0);
            }
            away = away.norm();
            let mut p0: P = orbit + Fly::rot(away, -1.0) * radius;

            let mut n: V = orbit - p0;

            n = n.norm();
            let mut tangent: V = m::v(-n.y, n.x);

            let mut length: f64 = (p0 - pos).len();

            let mut hop: f64 = m::max(0.9, length * 1.15 / speed);

            this.path.push(GunshipRaid::hermite(t, t + hop, pos, dir * length, p0, tangent * length));
            t += hop;
            let mut theta0: f64 = m::atan2(p0.y - orbit.y, p0.x - orbit.x);

            let mut sign: f64 = (if (p0 - orbit).cross(tangent) > 0.0 { 1.0 } else { -1.0 });

            let mut omega: f64 = m::min(speed, radius * 0.9) / radius * sign;

            let mut members: Vec<P> = g.members.order_by(|m: P| (m - g.center).len2());

            let mut stay: f64 = GUNSHIPRAID_WARM + ((members.len() as i32) as f64) * GUNSHIPRAID_PER + 0.6;

            let mut t0: f64 = t;
            let mut c0: f64 = theta0;

            let mut center: P = orbit;

            this.path.push(GunshipRaidSegment {
                from: t0,
                to: t0 + stay,
                at: Fun(std::rc::Rc::new({ move |q: f64| center + m::v(m::cos(c0 + omega * (q - t0)), m::sin(c0 + omega * (q - t0))) * radius })),
            });
            {
                let mut b: f64 = t0 + 0.4;
                while b < t0 + GUNSHIPRAID_WARM - 0.2 {
                    let mut near: P = members[(random.next_below((members.len() as i32))) as usize];

                    let mut miss: P = near + Fly::rot(m::v(icon_size * (0.75 + 0.6 * random.next_f64()), 0.0), random.next_f64() * m::TAU);

                    for i in 0..5 {
                        let mut fire: f64 = b + (i as f64) * 0.045;

                        let mut to: P = miss + m::v((random.next_f64() - 0.5) * icon_size * 0.4, (random.next_f64() - 0.5) * icon_size * 0.4);

                        this.shots.push(GunshipRaidShot {
                            gun: GunshipRaidGun::G25,
                            fire: fire,
                            impact: fire + 0.18,
                            to: to,
                            kill: false,
                        });
                    }
                    b += 0.42;
                }
            }
            let mut close: P = members[0] + Fly::rot(m::v(icon_size * 0.9, 0.0), random.next_f64() * m::TAU);

            this.shots.push(GunshipRaidShot {
                gun: GunshipRaidGun::G40,
                fire: t0 + GUNSHIPRAID_WARM * 0.7,
                impact: t0 + GUNSHIPRAID_WARM * 0.7 + 0.26,
                to: close,
                kill: false,
            });
            for k in 0..(members.len() as i32) {
                let mut kill: f64 = t0 + GUNSHIPRAID_WARM + (k as f64) * GUNSHIPRAID_PER;

                let mut target: P = members[(k) as usize];

                let mut gun: GunshipRaidGun = (if k == 0 && (members.len() as i32) >= 3 {
                    GunshipRaidGun::G105
                } else {
                    (if k % 3 == 2 { GunshipRaidGun::G25 } else { GunshipRaidGun::G40 })
                });

                let mut flight: f64 = (if gun == GunshipRaidGun::G105 {
                    0.42
                } else {
                    (if gun == GunshipRaidGun::G40 { 0.26 } else { 0.18 })
                });

                if gun == GunshipRaidGun::G25 {
                    for i in 0..6 {
                        let mut fire: f64 = kill - flight - ((5 - i) as f64) * 0.045;

                        let mut to: P = target + m::v(icon_size * (0.7 - 0.14 * (i as f64)), 0.0) * (if i % 2 == 0 { 1.0 } else { -1.0 });

                        this.shots.push(GunshipRaidShot {
                            gun: GunshipRaidGun::G25,
                            fire: fire,
                            impact: fire + flight,
                            to: (if i == 5 { target } else { to }),
                            kill: i == 5,
                        });
                    }
                } else {
                    if gun == GunshipRaidGun::G40 {
                        this.shots.push(GunshipRaidShot {
                            gun: GunshipRaidGun::G40,
                            fire: kill - flight - 0.22,
                            impact: kill - 0.22,
                            to: target + Fly::rot(m::v(icon_size * 0.55, 0.0), random.next_f64() * m::TAU),
                            kill: false,
                        });
                    }
                    this.shots.push(GunshipRaidShot {
                        gun: gun,
                        fire: kill - flight,
                        impact: kill,
                        to: target,
                        kill: true,
                    });
                }
                blasts.push((target, kill));
                sizes.push(
                    (if gun == GunshipRaidGun::G105 {
                        1.35
                    } else {
                        (if gun == GunshipRaidGun::G40 { 0.85 } else { 0.6 })
                    }),
                );
            }
            t = t0 + stay;
            pos = (this.path[this.path.len() - 1].at)(t);
            let mut after: V = pos - (this.path[this.path.len() - 1].at)(t - 0.02);

            after = after.norm();
            dir = after;
        }
        this.orbits = orbits;
        let mut exit: P = m::p(stage.x - this.span * 2.0, stage.y - this.span);

        let mut out_length: f64 = (exit - pos).len();

        let mut out_hop: f64 = m::max(1.2, out_length * 1.1 / speed);

        this.path.push(GunshipRaid::hermite(t, t + out_hop, pos, dir * out_length, exit, m::v(-1.0, -0.3) * out_length));
        this.end = t + out_hop;
        this.blasts = blasts.clone();
        this.blast_sizes = Some(sizes.clone());
        this.track = Some(FlightTrack::new(&|a_: f64| this.planned(a_), 0.3, this.end, 75.0, 45.0, 0.45));
        let mut visible: Vec<R> = (if screens.is_some_and(|l_| !l_.is_empty()) { screens.unwrap().to_vec() } else { vec![stage] });

        fn ready_f(mut q: f64, mut to: P, this: &GunshipRaid, visible: &[R]) -> bool {
            this.on_gun_side(q, to) && visible.any_(|r: R| r.contains(this.at(q)))
        }
        {
            let mut i: i32 = 0;
            let mut first_ = true;
            loop {
                if !first_ {
                    i += 1;
                }
                first_ = false;
                if !(i < (this.shots.len() as i32)) {
                    break;
                }
                let mut s: GunshipRaidShot = this.shots[(i) as usize];

                if ready_f(s.fire, s.to, &this, &visible) {
                    continue;
                }
                let mut shift: f64 = -1.0;

                {
                    let mut q: f64 = 0.05;
                    while s.fire + q < this.end - 0.5 {
                        if ready_f(s.fire + q, s.to, &this, &visible) {
                            shift = q;
                            break;
                        }
                        q += 0.05;
                    }
                }
                if shift < 0.0 {
                    if !s.kill {
                        this.shots.remove(
                            ({
                                i -= 1;
                                i + 1
                            }) as usize,
                        );
                    }
                    continue;
                }
                this.shots[(i) as usize] = {
                    let mut w_ = s.clone();
                    w_.fire = s.fire + shift;
                    w_.impact = s.impact + shift;
                    w_
                };
                if s.kill {
                    let mut b: i32 = blasts.find_index_(|x: (P, f64)| x.0 == s.to && m::abs(x.1 - s.impact) < 1e-6);

                    if b >= 0 {
                        blasts[(b) as usize] = (s.to, s.impact + shift);
                    }
                }
            }
        }
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 2.0 });
        this
    }
    pub fn on_gun_side(&self, mut t: f64, mut target: P) -> bool {
        let mut d: V = target - self.at(t);

        let mut rel: f64 = m::remainder(m::atan2(d.y, d.x) - (self.heading_at(t) - m::PI / 2.0), 2.0 * m::PI);

        return m::abs(rel) <= 55.0 * m::PI / 180.0;
    }
    pub fn gather(mut icons: &[P], mut r: f64) -> Vec<GunshipRaidGroup> {
        let mut open: Vec<P> = icons.to_vec();

        let mut result: Vec<GunshipRaidGroup> = Vec::new();

        while (open.len() as i32) > 0 {
            let mut seed: P = open.order_by_desc(|c: P| open.count_(|o: P| (o - c).len() <= r)).first_();

            let mut members: Vec<P> = open.where_(|o: P| (o - seed).len() <= r);

            let mut center: P = m::p(members.average_by(|c: P| c.x), members.average_by(|c: P| c.y));

            result.push(GunshipRaidGroup {
                center: center,
                radius: members.max_by(|m: P| (m - center).len()),
                members: members.clone(),
            });
            open.remove_all_(|a_: P| members.contains(&a_));
        }
        return result.clone();
    }
    pub fn hermite(mut from: f64, mut to: f64, mut a: P, mut da: V, mut b: P, mut db: V) -> GunshipRaidSegment {
        GunshipRaidSegment {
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
        }
    }
    pub fn planned(&self, mut t: f64) -> P {
        for mut s in self.path.iter().cloned() {
            if t <= s.to {
                return (s.at)(m::max(t, s.from));
            }
        }
        return (self.path[self.path.len() - 1].at)(self.path[self.path.len() - 1].to);
    }
    pub fn at(&self, mut t: f64) -> P {
        self.track.as_ref().map(|v2| v2.at(t)).unwrap_or(self.planned(t))
    }
    pub fn heading_at(&self, mut t: f64) -> f64 {
        self.track.as_ref().map(|v3| v3.heading(t)).unwrap_or(0.0)
    }
    pub fn plane_at(&self, mut t: f64) -> P {
        self.at(t)
    }
    pub fn muzzle(&self, mut gun: GunshipRaidGun, mut t: f64) -> P {
        let mut offset: V = (if gun == GunshipRaidGun::G25 {
            (*PLANES_GUN25)
        } else {
            (if gun == GunshipRaidGun::G40 { (*PLANES_GUN40) } else { (*PLANES_GUN105) })
        });

        return self.at(t) + Fly::rot(offset * self.u, self.heading_at(t));
    }
}

impl Attack for GunshipRaid {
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
            let mut k: f64 = (t - s.fire) / (s.impact - s.fire);

            let mut from: P = self.muzzle(s.gun, s.fire);

            if k < 1.0 {
                let mut head: P = from + (s.to - from) * k;

                if s.gun == GunshipRaidGun::G105 {
                    Planes::shell(dc, head, self.u);
                } else {
                    Planes::tracer(
                        dc,
                        from + (s.to - from) * m::max(0.0, k - 0.35),
                        head,
                        (if s.gun == GunshipRaidGun::G40 { self.u * 1.5 } else { self.u }),
                    );
                }
            } else if !s.kill && t - s.impact < 0.5 {
                Planes::gun_hit(dc, s.to, t - s.impact, (if s.gun == GunshipRaidGun::G40 { self.u * 1.8 } else { self.u }));
            }
        }
        if t >= 0.3 && t <= self.end {
            let mut heading: f64 = self.heading_at(t);

            fn aim_f(mut gun: GunshipRaidGun, this: &GunshipRaid, t: f64, heading: f64) -> f64 {
                let mut shot: Option<GunshipRaidShot> = this
                    .shots
                    .where_(|s: GunshipRaidShot| s.gun == gun && s.fire >= t - 0.4)
                    .order_by(|s: GunshipRaidShot| m::abs(s.fire - t))
                    .first_opt();

                if shot.is_none() {
                    return 0.0;
                }
                let mut mount: P = this.at(t)
                    + Fly::rot(
                        (if gun == GunshipRaidGun::G25 {
                            m::v(23.0, -7.9)
                        } else {
                            (if gun == GunshipRaidGun::G40 { m::v(-10.0, -7.9) } else { m::v(-17.0, -8.0) })
                        }) * this.u,
                        heading,
                    );

                let mut d: V = shot.as_ref().unwrap().to - mount;

                let mut rel: f64 = m::atan2(d.y, d.x) - heading + m::PI / 2.0;

                while rel > m::PI {
                    rel -= m::TAU;
                }
                while rel < -m::PI {
                    rel += m::TAU;
                }
                return m::clamp(rel, -0.6, 0.6);
            }
            let mut last105: f64 = 9.0;

            for mut s0 in self.shots.iter().cloned() {
                if s0.gun == GunshipRaidGun::G105 && s0.fire <= t {
                    last105 = m::min(last105, t - s0.fire);
                }
            }
            let mut recoil: f64 = (if last105 < 0.08 { last105 / 0.08 } else { m::max(0.0, 1.0 - (last105 - 0.08) / 0.55) });

            Planes::ac130(
                dc,
                self.at(t),
                heading,
                self.u,
                0.9,
                t,
                (
                    aim_f(GunshipRaidGun::G25, self, t, heading),
                    aim_f(GunshipRaidGun::G40, self, t, heading),
                    aim_f(GunshipRaidGun::G105, self, t, heading),
                ),
                recoil,
            );
        }
        for mut s in self.shots.iter().cloned() {
            let mut age: f64 = t - s.fire;
            let mut life: f64 = (if s.gun == GunshipRaidGun::G25 {
                0.04
            } else {
                (if s.gun == GunshipRaidGun::G40 { 0.09 } else { 0.16 })
            });

            if age < 0.0 || age >= life {
                continue;
            }
            let mut size: f64 = (if s.gun == GunshipRaidGun::G25 {
                3.0
            } else {
                (if s.gun == GunshipRaidGun::G40 { 5.5 } else { 9.0 })
            });

            let mut muzzle: P = self.muzzle(s.gun, s.fire);

            let mut outward: V = s.to - muzzle;

            outward = outward.norm();
            Soft::draw(dc, &*GUNSHIPRAID_FLASH, muzzle + outward * 2.0 * self.u, size * self.u, size * 0.8 * self.u, 1.0 - age / life, 64);
        }
        for mut s in self.shots.where_(|s: GunshipRaidShot| s.gun != GunshipRaidGun::G25 && t >= s.fire && t - s.fire < 0.9) {
            let mut age: f64 = t - s.fire;

            let mut drift: V = self.at(s.fire) - self.at(m::max(0.0, s.fire - 0.05));

            drift = drift.norm();
            let mut puff: P = self.muzzle(s.gun, s.fire) - drift * (age * self.span * 0.3);

            let mut size: f64 = (if s.gun == GunshipRaidGun::G105 { 7.0 } else { 4.0 }) * self.u * (1.0 + age * 1.6);

            Soft::draw(dc, &*GUNSHIPRAID_SMOKE, puff, size, size, 0.55 * (1.0 - age / 0.9), 64);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum GunshipRaidGun {
    #[default]
    G25,
    G40,
    G105,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct GunshipRaidShot {
    pub gun: GunshipRaidGun,
    pub fire: f64,
    pub impact: f64,
    pub to: P,
    pub kill: bool,
}

#[derive(Clone)]
pub struct GunshipRaidSegment {
    pub from: f64,
    pub to: f64,
    pub at: Fun<dyn Fn(f64) -> P>,
}

#[derive(Clone, PartialEq, Default)]
pub struct GunshipRaidGroup {
    pub center: P,
    pub radius: f64,
    pub members: Vec<P>,
}
