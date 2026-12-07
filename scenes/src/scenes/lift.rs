use super::*;

pub static LIFTHELPER_DUST_BRUSH: LazyLock<Brush> = LazyLock::new(|| Art::glow("#50A89A80"));
pub static LIFTHELPER_NET_LINE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C8B88A"));
pub static LIFTHELPER_SLING: LazyLock<Pen> = LazyLock::new(|| Fly::p("#30343A", 1.0));
pub static LIFTHELPER_NET_PEN: LazyLock<Pen> = LazyLock::new(|| Fly::p("#B0C8B88A", 0.8));
pub static LIFTHELPER_CHINOOK_BODY: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M7.95,0 C7.95,0.9 7.7,1.25 7.1,1.32 L4.4,1.35 C4.1,1.35 4,1.6 3.9,2.0 L-5.4,2.0 C-5.6,1.6 -5.8,1.42 -6.1,1.4 L-7.4,1.4 C-7.8,1.3 -7.95,0.9 -7.95,0 Z"));
pub static LIFTHELPER_CHINOOK_SPONSONS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M3.9,1.5 L3.9,2.0 L-5.4,2.0 L-5.4,1.5 Z"));
pub static LIFTHELPER_CHINOOK_GLASS: LazyLock<Geometry> =
    LazyLock::new(|| Fly::g("M7.85,-0.5 L7.6,-1.25 L7.05,-1.35 L7.15,-0.5 Z M7.85,0.5 L7.6,1.25 L7.05,1.35 L7.15,0.5 Z M7.9,-0.4 L7.9,0.4 L7.2,0.4 L7.2,-0.4 Z"));
pub static LIFTHELPER_CHINOOK_SPINE: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M5,-0.35 L-3.6,-0.35 L-3.6,0.35 L5,0.35 Z"));
pub static LIFTHELPER_CHINOOK_PYLON: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M-3.6,-0.8 C-4.4,-1.05 -7.2,-1.05 -7.9,-0.6 L-7.9,0.6 C-7.2,1.05 -4.4,1.05 -3.6,0.8 Z"));
pub static LIFTHELPER_CHINOOK_SEAMS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M3.9,-2 L3.9,2 M1,-2 L1,2 M-2,-2 L-2,2 M-6.3,-1.4 L-6.3,1.4 M6.2,-1.35 L6.2,1.35"));
pub static LIFTHELPER_CHINOOK_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M-6.3,-1.3 L-7.8,-1.1 M-6.3,1.3 L-7.8,1.1 M5.6,1.5 L5.6,1.1 L4.4,1.1 L4.4,1.5 M3,-0.35 L3,0.35 M0,-0.35 L0,0.35 M-2.6,-0.35 L-2.6,0.35 M1.6,-1.95 L1.6,-1.5 M1.6,1.95 L1.6,1.5 M-2.4,-1.95 L-2.4,-1.5 M-2.4,1.95 L-2.4,1.5 M7.1,-1.45 L7.1,1.45",
    )
});
pub static LIFTHELPER_SCREEN: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6C7458"));
pub static LIFTHELPER_HELI_TIP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#B8BCB0"));
pub static LIFTHELPER_HELI_ANTENNA: LazyLock<Pen> = LazyLock::new(|| Fly::p("#1C1F21", 0.08));
pub static LIFTHELPER_OLIVE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#4C5437"));
pub static LIFTHELPER_OLIVE_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3C4330"));
pub static LIFTHELPER_OLIVE_LIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#58613F"));
pub static LIFTHELPER_HELI_GLASS: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1F272D"));
pub static LIFTHELPER_HELI_BLADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#202426"));
pub static LIFTHELPER_HELI_DISC: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1C202428"));
pub static LIFTHELPER_ENGINE_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1C1F21"));
pub static LIFTHELPER_HELI_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#2A2F22", 0.06));
pub static LIFTHELPER_HELI_SEAM: LazyLock<Pen> = LazyLock::new(|| Fly::p("#424A33", 0.04));
pub static LIFTHELPER_HALO_BODY: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M16.9,0 C16.9,0.7 16.4,1.2 15.5,1.4 L12.7,2.15 L2.3,2.15 L-6,1.1 L-8.9,0.5 L-16.6,0.4 L-16.6,0 Z"));
pub static LIFTHELPER_HALO_SPONSONS: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M6.5,2 C6.5,2.6 6.1,2.75 5.5,2.75 L1.8,2.75 C1.2,2.75 0.8,2.5 0.8,2 Z"));
pub static LIFTHELPER_HALO_ENGINES: LazyLock<Geometry> =
    LazyLock::new(|| Fly::both("M10.4,0.2 C10.4,0.1 10.6,0.1 10.8,0.1 L10.8,2 C10.6,2.1 10.4,2 10.4,1.9 Z M10.6,0.2 L5.4,0.25 L4.8,0.8 L4.6,2.0 L5.4,2.1 L10.6,2.0 Z"));
pub static LIFTHELPER_HALO_GEARBOX: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M6.6,-1.1 C5.6,-1.4 2,-1.4 1,-0.9 L1,0.9 C2,1.4 5.6,1.4 6.6,1.1 Z"));
pub static LIFTHELPER_HALO_STAB: LazyLock<Geometry> = LazyLock::new(|| Fly::both("M-12.9,0 L-12.95,2.25 C-12.95,2.45 -13.1,2.5 -13.3,2.5 L-13.75,2.5 C-13.95,2.5 -14,2.4 -14,2.25 L-14,0 Z"));
pub static LIFTHELPER_HALO_GLASS: LazyLock<Geometry> =
    LazyLock::new(|| Fly::g("M16.8,-0.6 L16.4,-1.7 L15.5,-1.9 L15.6,-0.6 Z M16.8,0.6 L16.4,1.7 L15.5,1.9 L15.6,0.6 Z M16.9,-0.5 L16.9,0.5 L15.7,0.5 L15.7,-0.5 Z"));
pub static LIFTHELPER_HALO_CAMO: LazyLock<Geometry> =
    LazyLock::new(|| Fly::g("M13,-2.1 C11,-1 9,-1.6 7,-2.1 Z M6,2.1 C4,1 1,1.4 -1,1.9 Z M-2,-1.8 C-3,-1 -4,-0.8 -5,-1.2 Z M12,0.6 C10,1.8 8,1.6 7,0.4 Z"));
pub static LIFTHELPER_HALO_SEAMS: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M12,-2.1 L12,2.1 M6,-2.1 L6,2.1 M-3,-1.7 L-3,1.7 M14.6,-1.8 L14.6,1.8"));
pub static LIFTHELPER_HALO_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Fly::g(
        &"M-1,-1.95 C-2,-1.1 -3,-0.5 -4,0 C-3,0.5 -2,1.1 -1,1.95 M-7,-0.85 L-7,0.85 M-10,-0.45 L-10,0.45 M-13.2,-2.4 L-13.2,-0.45 M-13.2,2.4 L-13.2,0.45 M4,-2.75 L4,-2.1 M4,2.75 L4,2.1 M8,-2.1 L8,2.1 M10.6,-0.15 L5,-0.15 M10.6,0.15 L5,0.15",
    )
});
pub static LIFTHELPER_HALO_EXHAUST_R: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M5.2,1.2 L4.0,1.9 L4.3,2.4 L5.5,1.8 Z"));
pub static LIFTHELPER_HALO_EXHAUST_L: LazyLock<Geometry> = LazyLock::new(|| Fly::g("M5.2,-1.2 L4.0,-1.9 L4.3,-2.4 L5.5,-1.8 Z"));
pub static LIFTHELPER_MI_RED: LazyLock<Brush> = LazyLock::new(|| Art::glow("#C0FF3030"));
pub static LIFTHELPER_MI_GREEN: LazyLock<Brush> = LazyLock::new(|| Art::glow("#C040FF80"));
pub static LIFTHELPER_HALO_TOP: LazyLock<Brush> = LazyLock::new(|| Fly::b("#6C7254"));
pub static LIFTHELPER_HALO_SHADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5E6449"));
pub static LIFTHELPER_HALO_PATCH: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8A8160"));
#[derive(Clone, Default)]
pub struct LiftHelper {
    pub base: PathHelper,
    pub type_: LiftHelperType,
    pub altitude: Vec<(f64, f64)>,
    pub load: Vec<(f64, f64, i32)>,
    pub hook: Vec<(f64, f64)>,
    pub net: V,
    pub slots: Vec<V>,
    pub pm: f64,
}

impl LiftHelper {
    pub fn place(&self, mut w: Way, mut q: f64) -> P {
        (if w.kind == 4 {
            self.load(q, w.slot)
        } else {
            (if w.kind == 5 {
                w.from + (self.load(q, w.slot) - w.from) * Fly::smooth((q - w.start) / 0.3)
            } else {
                self.base.basic(w, q)
            })
        })
    }
    pub fn new(
        mut type_: LiftHelperType,
        mut pick_of: &dyn Fn(&str) -> P,
        mut home: &HashMap<String, P>,
        mut from_cart: bool,
        mut start: f64,
        mut size: f64,
        mut primary: R,
        mut order: &[String],
        mut icon_size: f64,
    ) -> Self {
        let mut this = Self::default();
        this.base = PathHelper::new(size, start);
        this.type_ = type_;
        this.pm = Scale::per_meter(icon_size);
        let mut capacity: i32 = (if type_ == LiftHelperType::Chinook { 4 } else { 8 });

        this.net = m::v(0.0, 0.0);
        let mut rows_max: i32 = (capacity + 1) / 2;

        this.slots = m::range(0, capacity).select(|i: i32| {
            m::v(
                (((rows_max - 1) as f64) / 2.0 - ((i / 2) as f64)) * icon_size * 1.05,
                (if i % 2 == 0 { -1.0 } else { 1.0 }) * icon_size * 0.55,
            )
        });
        let mut lz: P = m::p(primary.x + this.base.r * 2.2, primary.bottom() - this.base.r * 1.8);

        let mut p: P = m::p(primary.x - this.base.r * 5.0, primary.y + this.base.r * 2.0);

        let mut h: f64 = 0.0;
        let mut t: f64 = start;

        this.base.keys.push((t, p, h));
        this.altitude.push((t, 1.0));
        this.hook.push((t, 0.0));
        let mut speed: f64 = this.base.r * (if type_ == LiftHelperType::Chinook { 6.2 } else { 5.4 });

        fn net_at_f(mut body: P, mut head: f64, this: &LiftHelper) -> P {
            body + Fly::rot(this.net, head)
        }
        fn fly_f(mut target: P, mut head: f64, this: &mut LiftHelper, p: &mut P, h: &mut f64, t: &mut f64, speed: f64) {
            let mut body: P = target - Fly::rot(this.net, head);

            if (body - (*p)).len() > this.base.r * 2.5 {
                this.altitude.push(((*t), this.altitude[this.altitude.len() - 1].1));
                let mut up: f64 = (*t) + 0.3;

                this.altitude.push((up, 1.0));
                let mut goal: P = target - Fly::rot(this.net, m::atan2(target.y - (*p).y, target.x - (*p).x));

                this.base.move_(&mut (*t), &mut (*p), &mut (*h), goal, speed);
                this.altitude.push(((*t) - 0.35, 1.0));
                this.altitude.push(((*t), 0.55));
            } else {
                hop_f(net_at_f((*p), (*h), this), target, this, &mut (*p), (*h), &mut (*t), speed);
            }
        }
        fn hop_f(mut from: P, mut to: P, this: &mut LiftHelper, p: &mut P, h: f64, t: &mut f64, speed: f64) {
            let mut d: V = to - from;

            if d.len() < 1.0 {
                return;
            }
            (*t) += m::max(0.22, d.len() / (speed * 0.7));
            (*p) += d;
            this.base.keys.push(((*t), (*p), h));
            this.altitude.push(((*t), 0.55));
        }
        fn lower_f(this: &mut LiftHelper, p: P, h: f64, t: &mut f64) -> f64 {
            this.hook.push(((*t), 0.0));
            (*t) += 0.16;
            this.hook.push(((*t), 1.0));
            let mut at: f64 = (*t);

            (*t) += 0.14;
            this.hook.push(((*t), 0.0));
            this.base.keys.push(((*t), p, h));
            this.altitude.push(((*t), 0.55));
            return at;
        }
        for mut batch in PathHelper::batches(order, home, capacity, this.base.r * 5.0) {
            let mut loaded_from: f64 = 0.0;

            let mut ids: Vec<String> = batch.to_vec();

            if from_cart {
                fly_f(lz, h, &mut this, &mut p, &mut h, &mut t, speed);
                loaded_from = lower_f(&mut this, p, h, &mut t);
                for k in 0..(ids.len() as i32) {
                    let mut id: String = ids[(k) as usize].clone();

                    let mut slot: V = this.slots[(k) as usize];

                    this.base.trips.insert(id.clone(), (Vec::new(), home[id.as_str()]));
                    this.base.leg(
                        &id,
                        home[id.as_str()],
                        loaded_from,
                        f64::MAX,
                        PathHelper::wy(4, slot, Default::default(), Default::default(), 0.0, 1.0, 0),
                    );
                }
            } else {
                let mut left: Vec<String> = ids.to_vec();

                ids.clear();
                loaded_from = f64::NAN;
                while (left.len() as i32) > 0 {
                    let mut here: P = net_at_f(p, h, &this);

                    let mut id: String = left.order_by(|i: String| (pick_of(&i) - here).len2()).first_();

                    left.remove_item(&id);
                    ids.push(id.clone());
                    let mut slot: V = this.slots[((ids.len() as i32) - 1) as usize];

                    let mut pick: P = pick_of(&id) - Fly::rot(slot, h);

                    fly_f(pick, h, &mut this, &mut p, &mut h, &mut t, speed);
                    let mut grab: f64 = lower_f(&mut this, p, h, &mut t);

                    if (loaded_from).is_nan() {
                        loaded_from = grab;
                    }
                    let mut source: P = pick_of(&id);

                    let mut s: V = slot;

                    this.base.trips.insert(id.clone(), (Vec::new(), home[id.as_str()]));
                    this.base.leg(&id, home[id.as_str()], grab, grab + 0.3, PathHelper::wy(5, s, source, Default::default(), grab, 1.0, 0));
                    this.base
                        .leg(&id, home[id.as_str()], grab + 0.3, f64::MAX, PathHelper::wy(4, s, Default::default(), Default::default(), 0.0, 1.0, 0));
                }
            }
            let mut open: Vec<String> = ids.to_vec();

            while (open.len() as i32) > 0 {
                let mut here: P = net_at_f(p, h, &this);

                let mut id: String = open.order_by(|i: String| (home[i.as_str()] - here).len2()).first_();

                open.remove_item(&id);
                let mut slot: V = this.slots[(ids.index_of_(id.clone())) as usize];

                fly_f(home[id.as_str()] - Fly::rot(slot, h), h, &mut this, &mut p, &mut h, &mut t, speed);
                let mut drop: f64 = lower_f(&mut this, p, h, &mut t);

                this.base.close(&id, drop);
                this.base.settle(&id, home[id.as_str()], drop, 0.3, this.load(drop, slot));
            }
            this.load.push((loaded_from, t, (ids.len() as i32)));
        }
        this.altitude.push((t, this.altitude[this.altitude.len() - 1].1));
        this.altitude.push((t + 0.4, 1.0));
        this.base.move_(&mut t, &mut p, &mut h, m::p(primary.x - this.base.r * 6.0, primary.y - this.base.r * 3.0), speed);
        this.altitude.push((t, 1.0));
        this.base.end = t + 0.2;
        this
    }
    pub fn swing(&self, mut q: f64) -> V {
        let (mut a, _) = self.base.pose(q - 0.25);
        let (mut b, _) = self.base.pose(q);
        let mut v: V = (b - a) / 0.25;

        let mut max: f64 = (if (self.slots.len() as i32) > 1 { m::abs(self.slots[1].y) * 1.6 } else { self.base.r });

        let mut lag: V = -v * 0.12;

        return (if lag.len() > max { lag / lag.len() * max } else { lag });
    }
    pub fn load(&self, mut q: f64, mut slot: V) -> P {
        let (mut p, mut h) = self.base.pose(q);
        return p + self.swing(q) + Fly::rot(self.net + slot, h);
    }
    pub fn lerp(mut list: &[(f64, f64)], mut t: f64) -> f64 {
        if (list.len() as i32) == 0 {
            return 0.0;
        }
        if t <= list[0].0 {
            return list[0].1;
        }
        for i in 1..(list.len() as i32) {
            if t <= list[(i) as usize].0 {
                let mut k: f64 = Fly::smooth((t - list[(i - 1) as usize].0) / m::max(1e-6, list[(i) as usize].0 - list[(i - 1) as usize].0));

                return list[(i - 1) as usize].1 + (list[(i) as usize].1 - list[(i - 1) as usize].1) * k;
            }
        }
        return list[list.len() - 1].1;
    }
    pub fn draw_chinook(mut dc: &Dc, mut at: P, mut heading: f64, mut k: f64, mut alt: f64, mut spin: f64) {
        LiftHelper::shadow_of(dc, at, heading, k, alt, &[&*LIFTHELPER_CHINOOK_BODY, &*LIFTHELPER_CHINOOK_SPONSONS]);
        dc.push_transform(Fly::frame(at, heading, k));
        dc.draw_geometry(Some(&*LIFTHELPER_OLIVE), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_CHINOOK_BODY);
        dc.draw_geometry(Some(&*LIFTHELPER_OLIVE_DARK), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_CHINOOK_SPONSONS);
        dc.draw_geometry(None, Some(&*LIFTHELPER_HELI_SEAM), &*LIFTHELPER_CHINOOK_SEAMS);
        dc.draw_geometry(Some(&*LIFTHELPER_OLIVE_LIGHT), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_CHINOOK_SPINE);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(Some(&*LIFTHELPER_OLIVE_LIGHT), Some(&*LIFTHELPER_HELI_EDGE), m::r(-7.2, 1.75 * s - 0.45, 3.8, 0.9), 0.45, 0.45);
            dc.draw_ellipse(Some(&*LIFTHELPER_ENGINE_DARK), None, m::p(-3.45, 1.75 * s), 0.12, 0.38);
            dc.draw_rectangle(Some(&*LIFTHELPER_ENGINE_DARK), None, m::r(-7.3, 1.75 * s - 0.3, 0.2, 0.6));
        }
        dc.draw_geometry(Some(&*LIFTHELPER_OLIVE_LIGHT), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_CHINOOK_PYLON);
        dc.draw_geometry(Some(&*LIFTHELPER_HELI_GLASS), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_CHINOOK_GLASS);
        dc.draw_ellipse(Some(&*LIFTHELPER_OLIVE_LIGHT), Some(&*LIFTHELPER_HELI_EDGE), m::p(5.95, 0.0), 0.6, 0.6);
        dc.draw_rounded_rectangle(Some(&*LIFTHELPER_OLIVE_LIGHT), Some(&*LIFTHELPER_HELI_EDGE), m::r(4.6, -0.8, 2.5, 1.6), 0.6, 0.6);
        dc.draw_geometry(None, Some(&*LIFTHELPER_HELI_SEAM), &*LIFTHELPER_CHINOOK_DETAIL);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_ellipse(Some(&*LIFTHELPER_SCREEN), Some(&*LIFTHELPER_HELI_EDGE), m::p(-3.35, 1.75 * s), 0.16, 0.42);
            dc.draw_rectangle(Some(&Fly::b("#90D84040")), None, m::r(5.2, 1.5 * s - 0.08, 0.5, 0.16));
        }
        dc.draw_ellipse(Some(&*LIFTHELPER_ENGINE_DARK), None, m::p(-7.1, 0.45), 0.18, 0.18);
        dc.draw_rectangle(Some(&*LIFTHELPER_ENGINE_DARK), None, m::r(-5.6, -0.5, 1.4, 1.0));
        {
            let mut x: f64 = -5.5;
            while x < -4.2 {
                dc.draw_line(&*LIFTHELPER_HELI_SEAM, m::p(x, -0.45), m::p(x, 0.45));
                x += 0.25;
            }
        }
        dc.draw_line(&*LIFTHELPER_HELI_ANTENNA, m::p(2.2, -0.2), m::p(2.2, 0.2));
        dc.draw_line(&*LIFTHELPER_HELI_ANTENNA, m::p(-1.2, -0.2), m::p(-1.2, 0.2));
        LiftHelper::rotor(dc, m::p(5.95, 0.0), 9.14, 3, -spin, 0.81);
        LiftHelper::rotor(dc, m::p(-5.95, 0.0), 9.14, 3, spin + 0.5, 0.81);
        dc.pop();
    }
    pub fn draw_mi26(mut dc: &Dc, mut at: P, mut heading: f64, mut k: f64, mut alt: f64, mut spin: f64) {
        LiftHelper::shadow_of(dc, at, heading, k, alt, &[&*LIFTHELPER_HALO_BODY, &*LIFTHELPER_HALO_SPONSONS, &*LIFTHELPER_HALO_STAB]);
        dc.push_transform(Fly::frame(at, heading, k));
        dc.draw_geometry(Some(&*LIFTHELPER_HALO_SHADE), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_HALO_SPONSONS);
        dc.draw_geometry(Some(&*LIFTHELPER_HALO_SHADE), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_HALO_STAB);
        dc.draw_line(&*LIFTHELPER_HELI_SEAM, m::p(-13.65, -2.4), m::p(-13.65, 2.4));
        dc.draw_geometry(Some(&*LIFTHELPER_HALO_TOP), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_HALO_BODY);
        dc.draw_geometry(Some(&*LIFTHELPER_HALO_PATCH), None, &*LIFTHELPER_HALO_CAMO);
        dc.draw_geometry(None, Some(&*LIFTHELPER_HELI_SEAM), &*LIFTHELPER_HALO_SEAMS);
        dc.draw_geometry(Some(&*LIFTHELPER_HALO_SHADE), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_HALO_ENGINES);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_ellipse(Some(&*LIFTHELPER_ENGINE_DARK), None, m::p(4.7, 1.5 * s), 0.35, 0.55);
        }
        dc.draw_geometry(Some(&*LIFTHELPER_HALO_TOP), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_HALO_GEARBOX);
        dc.draw_geometry(Some(&*LIFTHELPER_HELI_GLASS), Some(&*LIFTHELPER_HELI_EDGE), &*LIFTHELPER_HALO_GLASS);
        dc.draw_geometry(None, Some(&*LIFTHELPER_HELI_SEAM), &*LIFTHELPER_HALO_DETAIL);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_ellipse(Some(&*LIFTHELPER_SCREEN), Some(&*LIFTHELPER_HELI_EDGE), m::p(10.7, 1.05 * s), 0.25, 0.85);
            dc.draw_geometry(Some(&*LIFTHELPER_ENGINE_DARK), None, (if s > 0.0 { &*LIFTHELPER_HALO_EXHAUST_R } else { &*LIFTHELPER_HALO_EXHAUST_L }));
        }
        dc.draw_rectangle(Some(&*LIFTHELPER_ENGINE_DARK), None, m::r(1.2, -0.6, 1.2, 1.2));
        {
            let mut y: f64 = -0.5;
            while y < 0.6 {
                dc.draw_line(&*LIFTHELPER_HELI_SEAM, m::p(1.2, y), m::p(2.4, y));
                y += 0.25;
            }
        }
        dc.draw_rounded_rectangle(None, Some(&*LIFTHELPER_HELI_SEAM), m::r(13.2, -0.5, 1.0, 1.0), 0.2, 0.2);
        dc.draw_line(&*LIFTHELPER_HELI_ANTENNA, m::p(-7.0, -0.2), m::p(-7.0, 0.2));
        dc.draw_line(&*LIFTHELPER_HELI_ANTENNA, m::p(-10.5, -0.2), m::p(-10.5, 0.2));
        Soft::draw(dc, &*LIFTHELPER_MI_RED, m::p(2.5, -2.75), 0.5, 0.5, 1.0, 64);
        Soft::draw(dc, &*LIFTHELPER_MI_GREEN, m::p(2.5, 2.75), 0.5, 0.5, 1.0, 64);
        dc.draw_rounded_rectangle(Some(&*LIFTHELPER_HALO_SHADE), Some(&*LIFTHELPER_HELI_EDGE), m::r(-17.4, -0.35, 3.4, 0.7), 0.3, 0.3);
        dc.draw_rectangle(Some(&*LIFTHELPER_HELI_DISC), None, m::r(-19.6, 0.45, 7.6, 0.3));
        for b in 0..5 {
            let mut a: f64 = spin * 3.0 + (b as f64) * m::TAU / 5.0;

            dc.draw_line(&Pen::new(&*LIFTHELPER_HELI_BLADE, 0.22, false, false), m::p(-15.8, 0.6), m::p(-15.8 + 3.8 * m::cos(a), 0.6));
        }
        LiftHelper::rotor(dc, m::p(5.0, 0.0), 16.0, 8, -spin, 0.8);
        dc.pop();
    }
    pub fn rotor(mut dc: &Dc, mut hub: P, mut radius: f64, mut blades: i32, mut angle: f64, mut chord: f64) {
        dc.draw_ellipse(Some(&*LIFTHELPER_HELI_DISC), None, hub, radius, radius);
        let mut pen: Pen = Pen::new(&*LIFTHELPER_HELI_BLADE, chord, false, false);

        let mut ghost: Pen = Pen::new(&Fly::b("#30202426"), chord * 1.6, false, false);

        for b in 0..blades {
            let mut a: f64 = angle + (b as f64) * m::TAU / (blades as f64);

            let mut tip: V = m::v(m::cos(a), m::sin(a)) * radius;

            let mut lag: V = m::v(m::cos(a - 0.18), m::sin(a - 0.18)) * radius;

            dc.draw_line(&ghost, hub, hub + lag);
            dc.draw_line(&pen, hub + tip * 0.06, hub + tip);
            dc.draw_line(&Pen::new(&*LIFTHELPER_HELI_TIP, chord, false, false), hub + tip * 0.96, hub + tip);
            dc.draw_line(&Pen::new(&*LIFTHELPER_OLIVE, chord * 0.7, false, false), hub, hub + tip * 0.08);
        }
        dc.draw_ellipse(Some(&*LIFTHELPER_ENGINE_DARK), None, hub, radius * 0.045, radius * 0.045);
        dc.draw_ellipse(Some(&*LIFTHELPER_OLIVE), None, hub, radius * 0.02, radius * 0.02);
    }
    pub fn shadow_of(mut dc: &Dc, mut at: P, mut heading: f64, mut k: f64, mut alt: f64, mut parts: &[&Geometry]) {
        let mut lift: f64 = alt * k * 6.0;

        dc.push_transform(Mat::shift(lift * 0.6, lift));
        dc.push_transform(Fly::frame(at, heading, k));
        for mut g in parts.iter().cloned() {
            dc.draw_geometry(Some(&*FLY_SHADOW), None, &g);
        }
        dc.pop();
        dc.pop();
    }
}

impl Helper for LiftHelper {
    fn icon_at(&self, mut id: &str, mut t: f64) -> (bool, Option<P>) {
        let mut f: (bool, bool, Way, f64, P) = self.base.find(id, t);

        let mut at: Option<P> = None;

        if f.0 {
            at = (if f.1 { Some(self.place(f.2, f.3)) } else { Some(f.4) });
        }
        return (f.0, at);
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        if t < self.base.begin - 0.5 || t > self.base.end + 0.5 {
            return;
        }
        let (mut p, mut h) = self.base.pose(t);
        let mut alt: f64 = LiftHelper::lerp(&self.altitude.select(|a: (f64, f64)| (a.0, a.1)), t);

        let mut down: f64 = LiftHelper::lerp(&self.hook, t);

        let mut rotor: f64 = self.pm * (if self.type_ == LiftHelperType::Chinook { 9.14 } else { 16.0 });

        if alt < 0.9 {
            Soft::draw(dc, &*LIFTHELPER_DUST_BRUSH, p, rotor * 1.25, rotor * 1.15, m::clamp((0.9 - alt) * 1.6, 0.0, 0.6), 64);
        }
        let mut hook_at: P = p;

        let mut net_at: P = p + self.swing(t) + Fly::rot(self.net, h);

        let mut current: (f64, f64, i32) = self.load.first_orby(|l: (f64, f64, i32)| t >= l.0 && t <= l.1);

        if current.2 > 0 || down > 0.02 {
            dc.draw_line(&*LIFTHELPER_SLING, hook_at, net_at);
            if current.2 > 0 {
                dc.push_transform(Fly::frame(net_at, h, self.base.r));
                let mut rows: i32 = (current.2 + 1) / 2;

                let mut q: f64 = (if (self.slots.len() as i32) > 2 { (self.slots[0].x - self.slots[2].x) / self.base.r } else { 0.42 });
                let mut w: f64 = self.slots[1].y / self.base.r;
                let mut x0: f64 = self.slots[0].x / self.base.r;

                let mut box_: R = m::r(x0 - ((rows - 1) as f64) * q - w * 0.95, -w * 1.95, ((rows - 1) as f64) * q + w * 1.9, w * 3.9);

                dc.draw_rounded_rectangle(None, Some(&Pen::new(&LIFTHELPER_NET_PEN.brush(), 0.025, false, false)), box_, 0.12, 0.12);
                {
                    let mut x: f64 = box_.x + 0.15;
                    while x < box_.right() {
                        dc.draw_line(&Pen::new(&LIFTHELPER_NET_PEN.brush(), 0.012, false, false), m::p(x, box_.y), m::p(x, box_.bottom()));
                        x += 0.15;
                    }
                }
                {
                    let mut y: f64 = box_.y + 0.15;
                    while y < box_.bottom() {
                        dc.draw_line(&Pen::new(&LIFTHELPER_NET_PEN.brush(), 0.012, false, false), m::p(box_.x, y), m::p(box_.right(), y));
                        y += 0.15;
                    }
                }
                let mut hl: P = (Fly::rot(hook_at - net_at, -h) / self.base.r).p();

                let mut rope: Pen = Pen::new(&LIFTHELPER_SLING.brush(), 0.02, false, false);

                for mut c in vec![box_.corner(), box_.top_right(), box_.bottom_left(), box_.bottom_right()] {
                    dc.draw_line(&rope, hl, c);
                }
                dc.pop();
            }
        }
        let mut spin: f64 = t * 9.0;

        if self.type_ == LiftHelperType::Chinook {
            LiftHelper::draw_chinook(dc, p, h, self.pm, alt, spin);
        } else {
            LiftHelper::draw_mi26(dc, p, h, self.pm, alt, spin);
        }
    }
    fn end(&self) -> f64 {
        self.base.end
    }
    fn carried(&self) -> i32 {
        self.base.carried()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum LiftHelperType {
    #[default]
    Chinook,
    Mi26,
}
