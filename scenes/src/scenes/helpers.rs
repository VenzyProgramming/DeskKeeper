use super::*;

pub const HELPERS_DUME: &str = "dume";
pub const HELPERS_FORKLIFT: &str = "stapler";
pub const HELPERS_CRANE: &str = "kran";
pub const HELPERS_DRONES: &str = "drohnen";
pub const HELPERS_CHINOOK: &str = "chinook";
pub const HELPERS_MI26: &str = "mi26";
pub static HELPERS_ALL: LazyLock<Vec<String>> = LazyLock::new(|| {
    vec![
        HELPERS_DUME.to_string(),
        HELPERS_FORKLIFT.to_string(),
        HELPERS_CRANE.to_string(),
        HELPERS_DRONES.to_string(),
        HELPERS_CHINOOK.to_string(),
        HELPERS_MI26.to_string(),
    ]
});
pub static HELPERS_CURRENT: LazyLock<Slot<String>> = LazyLock::new(|| Slot::new(HELPERS_DUME.to_string()));
#[derive(Clone, Default)]
pub struct Helpers;

impl Helpers {
    pub fn create(
        mut kind: &str,
        mut icons: &[IconInfo],
        mut pick_of: &dyn Fn(&str) -> P,
        mut home: &HashMap<String, P>,
        mut from_cart: bool,
        mut start: f64,
        mut size: f64,
        mut screens: &[R],
        mut primary: R,
        mut order: &[String],
        mut icon_size: f64,
    ) -> Rc<dyn Helper> {
        (match kind {
            HELPERS_FORKLIFT => (Rc::new(ForkliftHelper::new(pick_of, home, from_cart, start, size, primary, order)) as Rc<dyn Helper>),
            HELPERS_CRANE => (Rc::new(CraneHelper::new(pick_of, home, from_cart, start, size, primary, order)) as Rc<dyn Helper>),
            HELPERS_DRONES => (Rc::new(DroneHelper::new(pick_of, home, from_cart, start, size, primary, order)) as Rc<dyn Helper>),
            HELPERS_CHINOOK => (Rc::new(LiftHelper::new(LiftHelperType::Chinook, pick_of, home, from_cart, start, size, primary, order, icon_size)) as Rc<dyn Helper>),
            HELPERS_MI26 => (Rc::new(LiftHelper::new(LiftHelperType::Mi26, pick_of, home, from_cart, start, size, primary, order, icon_size)) as Rc<dyn Helper>),
            _ => (Rc::new(Robot::new(icons, pick_of, home, from_cart, start, size, screens, primary, order)) as Rc<dyn Helper>),
        })
    }
    pub fn draw_portrait(mut dc: &Dc, mut kind: &str, mut at: P, mut size: f64) {
        match kind {
            HELPERS_FORKLIFT => {
                ForkliftHelper::draw_body(dc, at, -0.35, size, 0.6, true, 0.4);
            }
            HELPERS_CRANE => {
                CraneHelper::draw_truck(dc, at, -0.2, size, 1.0, -0.9, size * 3.2, 0.3);
            }
            HELPERS_DRONES => {
                DroneHelper::draw_drone(dc, at + m::v(-size * 0.9, -size * 0.25), 0.3, size * 0.8, 1.0, 0.3, true);
                DroneHelper::draw_drone(dc, at + m::v(size * 0.9, size * 0.35), -0.4, size * 0.8, 0.8, 0.9, false);
            }
            HELPERS_CHINOOK => {
                LiftHelper::draw_chinook(dc, at, -0.5, size * 2.9 / 15.9, 0.6, 0.4);
            }
            HELPERS_MI26 => {
                LiftHelper::draw_mi26(dc, at, -0.5, size * 5.6 / 33.7, 0.6, 0.4);
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Way {
    pub kind: i32,
    pub slot: V,
    pub from: P,
    pub to: P,
    pub start: f64,
    pub span: f64,
    pub index: i32,
}

#[derive(Clone, Default)]
pub struct PathHelper {
    pub r: f64,
    pub begin: f64,
    pub keys: Vec<(f64, P, f64)>,
    pub trips: HashMap<String, (Vec<(f64, f64, Way)>, P)>,
    pub end: f64,
}

impl PathHelper {
    pub fn carried(&self) -> i32 {
        (self.trips.len() as i32)
    }
    pub fn new(mut size: f64, mut start: f64) -> Self {
        let mut this = Self::default();
        this.r = size;
        this.begin = start;
        this
    }
    pub fn wy(mut kind: i32, mut slot: V, mut from: P, mut to: P, mut start: f64, mut span: f64, mut index: i32) -> Way {
        Way {
            kind: kind,
            slot: slot,
            from: from,
            to: to,
            start: start,
            span: span,
            index: index,
        }
    }
    pub fn basic(&self, mut w: Way, mut q: f64) -> P {
        (if w.kind == 1 {
            self.attached(q, w.slot)
        } else {
            w.from + (w.to - w.from) * Fly::smooth((q - w.start) / w.span)
        })
    }
    pub fn find(&self, mut id: &str, mut t: f64) -> (bool, bool, Way, f64, P) {
        let Some(mut trip) = self.trips.get(id).cloned() else {
            return (
                false,
                false,
                PathHelper::wy(0, Default::default(), Default::default(), Default::default(), 0.0, 1.0, 0),
                0.0,
                m::p(0.0, 0.0),
            );
        };
        if (trip.0.len() as i32) == 0 {
            return (
                false,
                false,
                PathHelper::wy(0, Default::default(), Default::default(), Default::default(), 0.0, 1.0, 0),
                0.0,
                m::p(0.0, 0.0),
            );
        }
        if t < trip.0[0].0 {
            return (
                false,
                false,
                PathHelper::wy(0, Default::default(), Default::default(), Default::default(), 0.0, 1.0, 0),
                0.0,
                m::p(0.0, 0.0),
            );
        }

        for (mut from, mut to, mut at) in trip.0.iter().cloned() {
            if t <= to {
                return (true, true, at, m::max(t, from), trip.1);
            }
        }
        return (true, false, PathHelper::wy(0, Default::default(), Default::default(), Default::default(), 0.0, 1.0, 0), 0.0, trip.1);
    }
    pub fn settle(&mut self, mut id: &str, mut home: P, mut from: f64, mut settle: f64, mut dropped: P) {
        self.leg(id, home, from, from + settle, PathHelper::wy(0, Default::default(), dropped, home, from, settle, 0));
    }
    pub fn pose(&self, mut t: f64) -> (P, f64) {
        if (self.keys.len() as i32) == 0 {
            return (Default::default(), 0.0);
        }
        if t <= self.keys[0].0 {
            return (self.keys[0].1, self.keys[0].2);
        }
        for i in 1..(self.keys.len() as i32) {
            if t > self.keys[(i) as usize].0 {
                continue;
            }
            let (mut t0, mut p0, mut h0) = self.keys[(i - 1) as usize];
            let (mut t1, mut p1, mut h1) = self.keys[(i) as usize];
            let mut k: f64 = Fly::smooth((t - t0) / m::max(1e-6, t1 - t0));

            return (p0 + (p1 - p0) * k, Fly::turn(h0, h1, k));
        }
        return (self.keys[self.keys.len() - 1].1, self.keys[self.keys.len() - 1].2);
    }
    pub fn move_(&mut self, t: &mut f64, p: &mut P, h: &mut f64, mut to: P, mut speed: f64) {
        let mut d: V = to - (*p);

        if d.len() < 1.0 {
            return;
        }
        let mut head: f64 = m::atan2(d.y, d.x);

        let mut turn: f64 = m::abs(PathHelper::wrap(head - (*h)));

        if turn > 0.05 {
            (*t) += 0.1 + turn / 3.2;
            self.keys.push(((*t), (*p), head));
        }
        (*h) = head;
        (*t) += m::max(0.3, d.len() / speed);
        self.keys.push(((*t), to, head));
        (*p) = to;
    }
    pub fn wait(&mut self, t: &mut f64, mut p: P, mut h: f64, mut dt: f64) {
        (*t) += dt;
        self.keys.push(((*t), p, h));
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
    pub fn attached(&self, mut q: f64, mut offset: V) -> P {
        let (mut p, mut h) = self.pose(q);
        return p + Fly::rot(offset, h);
    }
    pub fn batches(mut order: &[String], mut home: &HashMap<String, P>, mut max: i32, mut near: f64) -> Vec<Vec<String>> {
        let mut open: Vec<String> = order.to_vec();

        let mut result: Vec<Vec<String>> = Vec::new();

        while (open.len() as i32) > 0 {
            let mut first: String = open[0].clone();

            open.remove((0) as usize);
            let mut batch: Vec<String> = vec![first.clone()];

            for mut id in open.where_(|id: String| (home[id.as_str()] - home[first.as_str()]).len() <= near).take_(max - 1) {
                batch.push(id.clone());
                open.remove_item(&id);
            }
            result.push(batch.clone());
        }
        return result.clone();
    }
}

pub static FORKLIFTHELPER_PAINT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E8A317"));
pub static FORKLIFTHELPER_PAINT_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C2860F"));
pub static FORKLIFTHELPER_WEIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3A3D42"));
pub static FORKLIFTHELPER_TYRE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1C1D20"));
pub static FORKLIFTHELPER_SEAT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2A2C30"));
pub static FORKLIFTHELPER_STEEL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8A9096"));
pub static FORKLIFTHELPER_FORK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3135"));
pub static FORKLIFTHELPER_WOOD: LazyLock<Brush> = LazyLock::new(|| Fly::b("#90B07A48"));
pub static FORKLIFTHELPER_LAMP: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FFA020"));
pub static FORKLIFTHELPER_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#5A4410", 0.03));
pub static FORKLIFTHELPER_GUARD: LazyLock<Pen> = LazyLock::new(|| Fly::p("#202226", 0.045));
pub static FORKLIFTHELPER_WOOD_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#B0603A20", 0.02));
#[derive(Clone, Default)]
pub struct ForkliftHelper {
    pub base: PathHelper,
    pub slots: Vec<V>,
    pub loaded: Vec<(f64, f64)>,
    pub lift: Vec<(f64, f64)>,
    pub park: P,
}

impl ForkliftHelper {
    pub fn place(&self, mut w: Way, mut q: f64) -> P {
        self.base.basic(w, q)
    }
    pub fn new(mut pick_of: &dyn Fn(&str) -> P, mut home: &HashMap<String, P>, mut from_cart: bool, mut start: f64, mut size: f64, mut primary: R, mut order: &[String]) -> Self {
        let mut this = Self::default();
        this.base = PathHelper::new(size, start);
        this.slots = vec![
            m::v(this.base.r * 1.0, -this.base.r * 0.3),
            m::v(this.base.r * 1.0, this.base.r * 0.3),
            m::v(this.base.r * 1.45, -this.base.r * 0.3),
            m::v(this.base.r * 1.45, this.base.r * 0.3),
        ];
        this.park = m::p(primary.x + this.base.r * 1.5, primary.bottom() - this.base.r * 1.4);
        let mut p: P = m::p(primary.x - this.base.r * 2.2, this.park.y);

        let mut h: f64 = 0.0;
        let mut t: f64 = start;

        this.base.keys.push((t, p, h));
        this.lift.push((t, 0.0));
        let mut speed: f64 = this.base.r * 3.6;

        this.base.move_(&mut t, &mut p, &mut h, this.park, speed);
        for mut batch in PathHelper::batches(order, home, 4, this.base.r * 3.2) {
            let mut load_from: f64 = t;

            for k in 0..(batch.len() as i32) {
                let mut id: String = batch[(k) as usize].clone();

                let mut slot: V = this.slots[(k) as usize];

                if from_cart {
                    if k == 0 {
                        this.base.move_(&mut t, &mut p, &mut h, this.park, speed);
                    }
                    this.lift.push((t, 0.0));
                    this.base.wait(&mut t, p, h, 0.24);
                    this.lift.push((t, 0.15));
                } else {
                    let mut pick: P = pick_of(&id);

                    let mut d: V = pick - p;

                    let mut head: f64 = (if d.len2() > 1.0 { m::atan2(d.y, d.x) } else { h });

                    let mut stand: P = pick - Fly::rot(slot, head);

                    this.base.move_(&mut t, &mut p, &mut h, stand, speed);
                    this.lift.push((t, 0.0));
                    this.base.wait(&mut t, p, h, 0.32);
                    this.lift.push((t, 0.6));
                }
                let mut carried_from: f64 = t;

                this.base.trips.insert(id.clone(), (Vec::new(), home[id.as_str()]));
                this.base.leg(
                    &id,
                    home[id.as_str()],
                    carried_from,
                    f64::MAX,
                    PathHelper::wy(1, slot, Default::default(), Default::default(), 0.0, 1.0, 0),
                );
            }
            let mut center: P = m::p(batch.average_by(|id: String| home[id.as_str()].x), batch.average_by(|id: String| home[id.as_str()].y));

            let mut middle: V = m::v(
                batch.select_i(|_, k: i32| this.slots[(k) as usize].x).average_(),
                batch.select_i(|_, k: i32| this.slots[(k) as usize].y).average_(),
            );

            let mut way: V = center - p;

            let mut travel: f64 = (if way.len2() > 1.0 { m::atan2(way.y, way.x) } else { h });

            let mut stand_at: P = center - Fly::rot(middle, travel);

            this.base.move_(&mut t, &mut p, &mut h, stand_at, speed);
            this.lift.push((t, 0.6));
            this.base.wait(&mut t, p, h, 0.28);
            this.lift.push((t, 0.0));
            for k in 0..(batch.len() as i32) {
                let mut id: String = batch[(k) as usize].clone();

                let mut slot: V = this.slots[(k) as usize];

                let mut dropped: P = this.base.attached(t, slot);

                this.base.close(&id, t);
                this.base.settle(&id, home[id.as_str()], t, 0.36, dropped);
                t += 0.3;
                this.base.keys.push((t, p, h));
            }
            this.loaded.push((load_from, t));
            let mut back: P = p - m::v(m::cos(h), m::sin(h)) * this.base.r * 0.9;

            t += 0.45;
            this.base.keys.push((t, back, h));
            p = back;
        }
        this.base.move_(&mut t, &mut p, &mut h, this.park, speed);
        this.base.move_(&mut t, &mut p, &mut h, m::p(primary.x - this.base.r * 2.2, this.park.y), speed);
        this.base.end = t + 0.2;
        this
    }
    pub fn lift_at(&self, mut t: f64) -> f64 {
        for i in 1..(self.lift.len() as i32) {
            if t <= self.lift[(i) as usize].0 {
                return self.lift[(i - 1) as usize].1
                    + (self.lift[(i) as usize].1 - self.lift[(i - 1) as usize].1)
                        * Fly::smooth((t - self.lift[(i - 1) as usize].0) / m::max(1e-6, self.lift[(i) as usize].0 - self.lift[(i - 1) as usize].0));
            }
        }
        return (if (self.lift.len() as i32) > 0 { self.lift[self.lift.len() - 1].1 } else { 0.0 });
    }
    pub fn draw_body(mut dc: &Dc, mut at: P, mut heading: f64, mut size: f64, mut lift: f64, mut carrying: bool, mut t: f64) {
        dc.push_transform(Mat::shift(size * 0.08, size * 0.12));
        dc.push_transform(Fly::frame(at, heading, size));
        dc.draw_rounded_rectangle(Some(&*FLY_SHADOW), None, m::r(-0.8, -0.45, 1.35, 0.9), 0.12, 0.12);
        dc.pop();
        dc.pop();
        dc.push_transform(Fly::frame(at, heading, size));
        let mut rise: f64 = 0.05 * lift;

        if carrying {
            dc.draw_rounded_rectangle(Some(&*FORKLIFTHELPER_WOOD), Some(&*FORKLIFTHELPER_WOOD_EDGE), m::r(0.62 - rise, -0.5, 1.1, 1.0), 0.03, 0.03);
            for i in 0..4 {
                dc.draw_line(&*FORKLIFTHELPER_WOOD_EDGE, m::p(0.66 + (i as f64) * 0.34, -0.5), m::p(0.66 + (i as f64) * 0.34, 0.5));
            }
        }
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rectangle(Some(&*FORKLIFTHELPER_FORK), None, m::r(0.58, s * 0.22 - 0.045, 1.05, 0.09));
        }
        dc.draw_rectangle(Some(&*FORKLIFTHELPER_STEEL), Some(&*FORKLIFTHELPER_GUARD), m::r(0.5, -0.4, 0.1, 0.8));
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(Some(&*FORKLIFTHELPER_TYRE), None, m::r(0.2, s * 0.42 - 0.08, 0.3, 0.16), 0.05, 0.05);
            dc.draw_rounded_rectangle(Some(&*FORKLIFTHELPER_TYRE), None, m::r(-0.62, s * 0.38 - 0.07, 0.24, 0.14), 0.05, 0.05);
        }
        dc.draw_rounded_rectangle(Some(&*FORKLIFTHELPER_PAINT), Some(&*FORKLIFTHELPER_EDGE), m::r(-0.68, -0.38, 1.18, 0.76), 0.12, 0.12);
        dc.draw_rounded_rectangle(Some(&*FORKLIFTHELPER_WEIGHT), None, m::r(-0.76, -0.36, 0.3, 0.72), 0.14, 0.14);
        dc.draw_rounded_rectangle(Some(&*FORKLIFTHELPER_SEAT), None, m::r(-0.32, -0.16, 0.3, 0.32), 0.06, 0.06);
        dc.draw_ellipse(None, Some(&*FORKLIFTHELPER_GUARD), m::p(0.1, 0.0), 0.12, 0.12);
        dc.draw_rectangle(None, Some(&*FORKLIFTHELPER_GUARD), m::r(-0.46, -0.34, 0.82, 0.68));
        dc.draw_line(&*FORKLIFTHELPER_GUARD, m::p(-0.46, -0.34), m::p(0.36, 0.34));
        dc.draw_line(&*FORKLIFTHELPER_GUARD, m::p(-0.46, 0.34), m::p(0.36, -0.34));
        dc.draw_rectangle(Some(&*FORKLIFTHELPER_PAINT_DARK), None, m::r(-0.46, -0.04, 0.82, 0.08));
        Soft::draw(
            dc,
            &*FORKLIFTHELPER_LAMP,
            m::p(-0.4, 0.28),
            (if (t % 0.8) < 0.4 { 0.14 } else { 0.06 }),
            (if (t % 0.8) < 0.4 { 0.14 } else { 0.06 }),
            1.0,
            64,
        );
        dc.pop();
    }
}

impl Helper for ForkliftHelper {
    fn icon_at(&self, mut id: &str, mut t: f64) -> (bool, Option<P>) {
        let mut f: (bool, bool, Way, f64, P) = self.base.find(id, t);

        let mut at: Option<P> = None;

        if f.0 {
            at = (if f.1 { Some(self.place(f.2, f.3)) } else { Some(f.4) });
        }
        return (f.0, at);
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        if t < self.base.begin || t > self.base.end {
            return;
        }
        let (mut p, mut h) = self.base.pose(t);
        let mut carrying: bool = self.loaded.any_(|l: (f64, f64)| t >= l.0 && t <= l.1);

        ForkliftHelper::draw_body(dc, p, h, self.base.r, self.lift_at(t), carrying, t);
    }
    fn end(&self) -> f64 {
        self.base.end
    }
    fn carried(&self) -> i32 {
        self.base.carried()
    }
}

pub static CRANEHELPER_CHASSIS: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3B4046"));
pub static CRANEHELPER_CAB: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C8302A"));
pub static CRANEHELPER_CAB_ROOF: LazyLock<Brush> = LazyLock::new(|| Fly::b("#A62722"));
pub static CRANEHELPER_GLASS: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2C3846"));
pub static CRANEHELPER_YELLOW: LazyLock<Brush> = LazyLock::new(|| Fly::b("#F2B41C"));
pub static CRANEHELPER_YELLOW_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C9921A"));
pub static CRANEHELPER_TYRE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1C1D20"));
pub static CRANEHELPER_DECK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#5A5F66"));
pub static CRANEHELPER_PAD: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2A2C30"));
pub static CRANEHELPER_WEIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E3135"));
pub static CRANEHELPER_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#202226", 0.03));
pub static CRANEHELPER_ROPE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#202226", 0.025));
pub static CRANEHELPER_STRIPE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#202226", 0.05));
pub static CRANEHELPER_RED: LazyLock<Brush> = LazyLock::new(|| Fly::b("#C8302A"));
pub static CRANEHELPER_RED_DARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#A62722"));
pub static CRANEHELPER_STEEL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#8A9096"));
pub static CRANEHELPER_LIGHT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#FFF2B0"));
pub static CRANEHELPER_STRIPE2: LazyLock<Brush> = LazyLock::new(|| Fly::b("#1E2024"));
pub static CRANEHELPER_CRANE_LAMP: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FF9A20"));
pub static CRANEHELPER_THIN: LazyLock<Pen> = LazyLock::new(|| Fly::p("#202226", 0.018));
pub static CRANEHELPER_TREAD: LazyLock<Pen> = LazyLock::new(|| Fly::p("#3A3C40", 0.02));
pub static CRANEHELPER_ROPE_THIN: LazyLock<Pen> = LazyLock::new(|| Fly::p("#30343A", 0.016));
#[derive(Clone, Default)]
pub struct CraneHelper {
    pub base: PathHelper,
    pub boom: Vec<(f64, f64, f64)>,
    pub legs: Vec<(f64, f64)>,
    pub hook: Vec<(f64, f64)>,
    pub bed: Vec<V>,
    pub turret: V,
    pub reach: f64,
}

impl CraneHelper {
    pub fn place(&self, mut w: Way, mut q: f64) -> P {
        (if w.kind == 2 { self.hook(q) } else { self.base.basic(w, q) })
    }
    pub fn new(mut pick_of: &dyn Fn(&str) -> P, mut home: &HashMap<String, P>, mut from_cart: bool, mut start: f64, mut size: f64, mut primary: R, mut order: &[String]) -> Self {
        let mut this = Self::default();
        this.base = PathHelper::new(size, start);
        this.turret = m::v(-this.base.r * 0.62, 0.0);
        this.bed = vec![
            m::v(this.base.r * 0.05, -this.base.r * 0.24),
            m::v(this.base.r * 0.05, this.base.r * 0.24),
            m::v(this.base.r * 0.45, -this.base.r * 0.24),
            m::v(this.base.r * 0.45, this.base.r * 0.24),
        ];
        this.reach = this.base.r * 4.2;
        let mut park: P = m::p(primary.x + this.base.r * 2.2, primary.bottom() - this.base.r * 1.5);

        let mut p: P = m::p(primary.x - this.base.r * 3.0, park.y);

        let mut h: f64 = 0.0;
        let mut t: f64 = start;

        this.base.keys.push((t, p, h));
        this.boom.push((t, m::PI, this.base.r * 1.1));
        this.legs.push((t, 0.0));
        this.hook.push((t, 0.0));
        let mut speed: f64 = this.base.r * 5.0;

        let mut angle: f64 = m::PI;
        let mut length: f64 = this.base.r * 1.1;

        fn stow_f(tt: &mut f64, this: &mut CraneHelper, h: f64, angle: &mut f64, length: &mut f64) {
            slew_f(&mut (*tt), h + m::PI, this.base.r * 1.1, this, &mut (*angle), &mut (*length));
            this.legs.push(((*tt), 1.0));
            (*tt) += 0.25;
            this.legs.push(((*tt), 0.0));
        }
        fn deploy_f(tt: &mut f64, this: &mut CraneHelper) {
            this.legs.push(((*tt), 0.0));
            (*tt) += 0.3;
            this.legs.push(((*tt), 1.0));
            this.base.keys.push(((*tt), this.base.keys[this.base.keys.len() - 1].1, this.base.keys[this.base.keys.len() - 1].2));
        }
        fn slew_f(tt: &mut f64, mut a: f64, mut l: f64, this: &mut CraneHelper, angle: &mut f64, length: &mut f64) {
            let mut turn: f64 = m::abs(PathHelper::wrap(a - (*angle)));
            let mut extend: f64 = m::abs(l - (*length));

            let mut dt: f64 = m::max(0.12, m::max(turn / 4.6, extend / (this.base.r * 11.0)));

            this.boom.push(((*tt), (*angle), (*length)));
            (*tt) += dt;
            (*angle) = (*angle) + PathHelper::wrap(a - (*angle));
            (*length) = l;
            this.boom.push(((*tt), (*angle), (*length)));
            this.base.keys.push(((*tt), this.base.keys[this.base.keys.len() - 1].1, this.base.keys[this.base.keys.len() - 1].2));
            this.hook.push(((*tt), 0.0));
        }
        fn dip_f(tt: &mut f64, this: &mut CraneHelper) {
            this.hook.push(((*tt), 0.0));
            (*tt) += 0.11;
            this.hook.push(((*tt), 1.0));
            (*tt) += 0.09;
            this.hook.push(((*tt), 0.0));
            this.base.keys.push(((*tt), this.base.keys[this.base.keys.len() - 1].1, this.base.keys[this.base.keys.len() - 1].2));
        }
        fn aim_f(mut target: P, mut body: P, mut head: f64, this: &CraneHelper) -> (f64, f64) {
            let mut base0: P = body + Fly::rot(this.turret, head);

            let mut d: V = target - base0;

            return (m::atan2(d.y, d.x), m::clamp(d.len(), this.base.r * 0.6, this.reach));
        }
        let mut obstacles: Vec<P> = home.values_();

        if !from_cart {
            for mut o in order.iter().cloned() {
                obstacles.push(pick_of(&o));
            }
        }
        fn blocked_f(mut body: P, mut head: f64, this: &CraneHelper, obstacles: &[P]) -> i32 {
            let mut n: i32 = 0;

            for mut q in obstacles.iter().cloned() {
                let mut l: V = Fly::rot(q - body, -head);

                if l.x > -1.6 * this.base.r && l.x < 1.7 * this.base.r && m::abs(l.y) < 1.25 * this.base.r {
                    n += 1;
                }
            }
            return n;
        }
        let mut area: R = primary;

        area = area.grow(-this.base.r * 0.6, -this.base.r * 0.6);
        fn stand_for_f(mut target: P, mut from: P, mut next: Option<&[P]>, this: &CraneHelper, obstacles: &[P], area: R) -> P {
            let mut best: P = target;

            let mut score: f64 = f64::MAX;

            for mut dist in vec![1.9, 2.6, 3.3] {
                for k in 0..24 {
                    let mut a: f64 = (k as f64) * m::PI / 12.0;

                    let mut stand: P = target + m::v(m::cos(a), m::sin(a)) * (this.base.r * dist);

                    let mut travel: V = stand - from;

                    let mut head: f64 = (if travel.len2() > 1.0 { m::atan2(travel.y, travel.x) } else { 0.0 });

                    let mut body: P = stand - Fly::rot(this.turret, head);

                    let mut covered: i32 = (if next.is_none() { 0 } else { next.unwrap().count_(|q: P| (q - stand).len() < this.reach * 0.85) });

                    let mut sc: f64 =
                        ((blocked_f(body, head, this, obstacles) * 1000 + (if area.contains(body) { 0 } else { 400 })) as f64) + travel.len() / this.base.r + dist * 0.3 - ((covered * 6) as f64);

                    if sc < score {
                        score = sc;
                        best = stand;
                    }
                }
            }
            return best;
        }
        this.base.move_(&mut t, &mut p, &mut h, park, speed);
        for mut batch in PathHelper::batches(order, home, 4, this.base.r * 3.4) {
            let mut slot_of: HashMap<String, i32> = HashMap::new();

            let mut picks: Vec<String> = Vec::new();

            {
                let mut left: Vec<String> = batch.to_vec();

                let mut from: P = p;

                while (left.len() as i32) > 0 {
                    let mut next: String = (if from_cart {
                        left[0].clone()
                    } else {
                        left.order_by(|i: String| (pick_of(&i) - from).len2()).first_()
                    });

                    left.remove_item(&next);
                    picks.push(next.clone());
                    slot_of.insert(next.clone(), (picks.len() as i32) - 1);
                    if !from_cart {
                        from = pick_of(&next);
                    }
                }
            }
            if !from_cart {
                let mut deployed: bool = false;

                for k in 0..(picks.len() as i32) {
                    let mut id: String = picks[(k) as usize].clone();

                    let mut pick: P = pick_of(&id);

                    if (pick - (p + Fly::rot(this.turret, h))).len() > this.reach * 0.92 {
                        if deployed {
                            stow_f(&mut t, &mut this, h, &mut angle, &mut length);
                            deployed = false;
                        }
                        let mut stand: P = stand_for_f(pick, p, Some(&picks.skip_(k + 1).select(|x: String| pick_of(&x))), &this, &obstacles, area);

                        let mut travel: V = stand - p;

                        let mut head: f64 = (if travel.len2() > 1.0 { m::atan2(travel.y, travel.x) } else { h });

                        this.base.move_(&mut t, &mut p, &mut h, stand - Fly::rot(this.turret, head), speed);
                    }
                    if !deployed {
                        deploy_f(&mut t, &mut this);
                        deployed = true;
                    }
                    let (mut a, mut l) = aim_f(pick, p, h, &this);
                    slew_f(&mut t, a, l, &mut this, &mut angle, &mut length);
                    dip_f(&mut t, &mut this);
                    let mut picked: f64 = t - 0.09;

                    this.base.trips.insert(id.clone(), (Vec::new(), home[id.as_str()]));
                    this.base.leg(
                        &id,
                        home[id.as_str()],
                        picked,
                        f64::MAX,
                        PathHelper::wy(2, Default::default(), Default::default(), Default::default(), 0.0, 1.0, 0),
                    );
                    let mut slot_world: P = p + Fly::rot(this.bed[(k) as usize], h);

                    let (mut ba, mut bl) = aim_f(slot_world, p, h, &this);
                    slew_f(&mut t, ba, bl, &mut this, &mut angle, &mut length);
                    dip_f(&mut t, &mut this);
                    let mut kk: i32 = k;

                    this.base.close(&id, t - 0.09);
                    this.base.leg(
                        &id,
                        home[id.as_str()],
                        t - 0.09,
                        f64::MAX,
                        PathHelper::wy(1, this.bed[(kk) as usize], Default::default(), Default::default(), 0.0, 1.0, 0),
                    );
                }
                if deployed {
                    stow_f(&mut t, &mut this, h, &mut angle, &mut length);
                }
            }
            let mut set: bool = false;

            for k in 0..(batch.len() as i32) {
                let mut id: String = batch[(k) as usize].clone();

                let mut target: P = home[id.as_str()];

                if (target - (p + Fly::rot(this.turret, h))).len() > this.reach * 0.92 || !set {
                    if set {
                        stow_f(&mut t, &mut this, h, &mut angle, &mut length);
                    }
                    if (target - (p + Fly::rot(this.turret, h))).len() > this.reach * 0.92 {
                        let mut stand: P = stand_for_f(target, p, Some(&batch.skip_(k + 1).select(|i: String| home[i.as_str()])), &this, &obstacles, area);

                        let mut travel: V = stand - p;

                        let mut head: f64 = (if travel.len2() > 1.0 { m::atan2(travel.y, travel.x) } else { h });

                        this.base.move_(&mut t, &mut p, &mut h, stand - Fly::rot(this.turret, head), speed);
                    }
                    deploy_f(&mut t, &mut this);
                    set = true;
                }
                let mut slot_world: P = p + Fly::rot(this.bed[(slot_of[id.as_str()]) as usize], h);

                let (mut ba, mut bl) = aim_f(slot_world, p, h, &this);
                slew_f(&mut t, ba, bl, &mut this, &mut angle, &mut length);
                dip_f(&mut t, &mut this);
                if from_cart {
                    this.base.trips.insert(id.clone(), (Vec::new(), home[id.as_str()]));
                    this.base.leg(
                        &id,
                        home[id.as_str()],
                        t - 0.09,
                        f64::MAX,
                        PathHelper::wy(2, Default::default(), Default::default(), Default::default(), 0.0, 1.0, 0),
                    );
                } else {
                    this.base.close(&id, t - 0.09);
                    this.base.leg(
                        &id,
                        home[id.as_str()],
                        t - 0.09,
                        f64::MAX,
                        PathHelper::wy(2, Default::default(), Default::default(), Default::default(), 0.0, 1.0, 0),
                    );
                }
                let (mut a, mut l) = aim_f(target, p, h, &this);
                slew_f(&mut t, a, l, &mut this, &mut angle, &mut length);
                dip_f(&mut t, &mut this);
                let mut at: P = this.hook(t - 0.09);

                this.base.close(&id, t - 0.09);
                this.base.settle(&id, home[id.as_str()], t - 0.09, 0.2, at);
            }
            if set {
                stow_f(&mut t, &mut this, h, &mut angle, &mut length);
            }
        }
        this.base.move_(&mut t, &mut p, &mut h, park, speed);
        this.base.move_(&mut t, &mut p, &mut h, m::p(primary.x - this.base.r * 3.0, park.y), speed);
        this.base.end = t + 0.2;
        this
    }
    pub fn ease(mut list: &[(f64, f64)], mut t: f64) -> f64 {
        if (list.len() as i32) == 0 {
            return 0.0;
        }
        for i in 1..(list.len() as i32) {
            if t <= list[(i) as usize].0 {
                let mut a: f64 = list[(i - 1) as usize].1;
                let mut b: f64 = list[(i) as usize].1;

                return a + (b - a) * Fly::smooth((t - list[(i - 1) as usize].0) / m::max(1e-6, list[(i) as usize].0 - list[(i - 1) as usize].0));
            }
        }
        return list[list.len() - 1].1;
    }
    pub fn boom_at(&self, mut t: f64) -> (f64, f64) {
        for i in 1..(self.boom.len() as i32) {
            if t <= self.boom[(i) as usize].0 {
                let mut k: f64 = Fly::smooth((t - self.boom[(i - 1) as usize].0) / m::max(1e-6, self.boom[(i) as usize].0 - self.boom[(i - 1) as usize].0));

                return (
                    self.boom[(i - 1) as usize].1 + (self.boom[(i) as usize].1 - self.boom[(i - 1) as usize].1) * k,
                    self.boom[(i - 1) as usize].2 + (self.boom[(i) as usize].2 - self.boom[(i - 1) as usize].2) * k,
                );
            }
        }
        return (self.boom[self.boom.len() - 1].1, self.boom[self.boom.len() - 1].2);
    }
    pub fn hook(&self, mut t: f64) -> P {
        let (mut p, mut h) = self.base.pose(t);
        let (mut a, mut l) = self.boom_at(t);
        return p + Fly::rot(self.turret, h) + m::v(m::cos(a), m::sin(a)) * l;
    }
    pub fn draw_truck(mut dc: &Dc, mut at: P, mut heading: f64, mut size: f64, mut outriggers: f64, mut boom: f64, mut length: f64, mut dip: f64) {
        dc.push_transform(Mat::shift(size * 0.1, size * 0.15));
        dc.push_transform(Fly::frame(at, heading, size));
        dc.draw_rounded_rectangle(Some(&*FLY_SHADOW), None, m::r(-1.15, -0.44, 2.42, 0.88), 0.1, 0.1);
        dc.pop();
        dc.pop();
        dc.push_transform(Fly::frame(at, heading, size));
        for mut x in vec![-1.0, 0.56] {
            for mut s in vec![-1.0, 1.0] {
                let mut ext: f64 = 0.58 * outriggers;

                dc.draw_rectangle(
                    Some(&*CRANEHELPER_YELLOW_DARK),
                    Some(&*CRANEHELPER_EDGE),
                    m::r(x - 0.07, (if s > 0.0 { 0.3 } else { -0.3 - ext }), 0.14, ext + 0.02),
                );
                if ext > 0.02 {
                    dc.draw_line(&*CRANEHELPER_THIN, m::p(x, s * 0.32), m::p(x, s * (0.3 + ext)));
                    dc.draw_ellipse(Some(&*CRANEHELPER_PAD), Some(&*CRANEHELPER_EDGE), m::p(x, s * (0.32 + ext)), 0.13, 0.13);
                    dc.draw_ellipse(Some(&*CRANEHELPER_STEEL), Some(&*CRANEHELPER_EDGE), m::p(x, s * (0.32 + ext)), 0.06, 0.06);
                }
            }
        }
        for mut x in vec![-0.98, -0.68, 0.4, 0.7] {
            for mut s in vec![-1.0, 1.0] {
                let mut tyre: R = m::r(x - 0.13, s * 0.42 - 0.075, 0.26, 0.15);

                dc.draw_rounded_rectangle(Some(&*CRANEHELPER_TYRE), None, tyre, 0.05, 0.05);
                {
                    let mut tx: f64 = tyre.x + 0.04;
                    while tx < tyre.right() {
                        dc.draw_line(&*CRANEHELPER_TREAD, m::p(tx, tyre.y + 0.02), m::p(tx, tyre.bottom() - 0.02));
                        tx += 0.05;
                    }
                }
            }
        }
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_CHASSIS), Some(&*CRANEHELPER_EDGE), m::r(-1.16, -0.38, 2.02, 0.76), 0.06, 0.06);
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(
                Some(&*CRANEHELPER_YELLOW),
                Some(&*CRANEHELPER_EDGE),
                m::r(-1.14, (if s > 0.0 { 0.3 } else { -0.4 }), 0.62, 0.1),
                0.03,
                0.03,
            );
            dc.draw_rounded_rectangle(
                Some(&*CRANEHELPER_YELLOW),
                Some(&*CRANEHELPER_EDGE),
                m::r(0.26, (if s > 0.0 { 0.3 } else { -0.4 }), 0.58, 0.1),
                0.03,
                0.03,
            );
            dc.draw_rectangle(Some(&*CRANEHELPER_STEEL), None, m::r(-0.42, s * 0.36 - 0.03, 0.6, 0.06));
        }
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_DECK), Some(&*CRANEHELPER_EDGE), m::r(-0.28, -0.3, 1.0, 0.6), 0.04, 0.04);
        for mut x in vec![0.0, 0.3] {
            dc.draw_rectangle(None, Some(&*CRANEHELPER_THIN), m::r(x, -0.26, 0.24, 0.52));
        }
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_WEIGHT), None, m::r(0.52, -0.08, 0.16, 0.16), 0.03, 0.03);
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_RED), Some(&*CRANEHELPER_EDGE), m::r(0.78, -0.42, 0.47, 0.84), 0.11, 0.11);
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_RED_DARK), None, m::r(0.84, -0.34, 0.3, 0.68), 0.06, 0.06);
        dc.draw_rounded_rectangle(None, Some(&*CRANEHELPER_THIN), m::r(0.9, -0.12, 0.16, 0.24), 0.03, 0.03);
        dc.draw_rectangle(Some(&*CRANEHELPER_GLASS), None, m::r(1.15, -0.37, 0.07, 0.74));
        for mut s in vec![-1.0, 1.0] {
            dc.draw_rectangle(Some(&*CRANEHELPER_STRIPE2), None, m::r(1.08, s * 0.46 - 0.03, 0.05, 0.06));
            dc.draw_line(&*CRANEHELPER_THIN, m::p(1.1, s * 0.42), m::p(1.1, s * 0.45));
            dc.draw_rounded_rectangle(Some(&*CRANEHELPER_LIGHT), None, m::r(1.22, s * 0.3 - 0.05, 0.03, 0.1), 0.01, 0.01);
        }
        dc.push_transform(Mat::shift(-0.62, 0.0));
        dc.draw_ellipse(Some(&*CRANEHELPER_WEIGHT), Some(&*CRANEHELPER_EDGE), m::p(0.0, 0.0), 0.36, 0.36);
        dc.push_transform(Mat::turn(boom * 180.0 / m::PI));
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_YELLOW_DARK), Some(&*CRANEHELPER_EDGE), m::r(-0.5, -0.3, 0.86, 0.6), 0.07, 0.07);
        let mut weight: R = m::r(-0.62, -0.32, 0.22, 0.64);

        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_WEIGHT), Some(&*CRANEHELPER_EDGE), weight, 0.05, 0.05);
        dc.push_clip(&Geometry::round_rect(weight, 0.05, 0.05));
        {
            let mut y: f64 = -0.5;
            while y < 0.5 {
                dc.draw_line(&Pen::new(&*CRANEHELPER_YELLOW, 0.04, false, false), m::p(-0.64, y), m::p(-0.4, y + 0.2));
                y += 0.12;
            }
        }
        dc.pop();
        dc.draw_line(&*CRANEHELPER_THIN, m::p(-0.51, -0.32), m::p(-0.51, 0.32));
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_STRIPE2), Some(&*CRANEHELPER_EDGE), m::r(-0.36, -0.12, 0.16, 0.24), 0.05, 0.05);
        {
            let mut y: f64 = -0.1;
            while y <= 0.1 {
                dc.draw_line(&*CRANEHELPER_ROPE_THIN, m::p(-0.35, y), m::p(-0.21, y));
                y += 0.05;
            }
        }
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_YELLOW), Some(&*CRANEHELPER_EDGE), m::r(-0.12, 0.13, 0.3, 0.19), 0.05, 0.05);
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_GLASS), None, m::r(0.1, 0.15, 0.07, 0.15), 0.02, 0.02);
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_GLASS), None, m::r(-0.08, 0.16, 0.16, 0.06), 0.02, 0.02);
        let mut len: f64 = length / size;

        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_STEEL), Some(&*CRANEHELPER_EDGE), m::r(0.04, -0.05, m::min(0.7, len * 0.4), 0.1), 0.03, 0.03);
        let mut widths: Vec<f64> = vec![0.24, 0.2, 0.16];

        let mut ends: Vec<f64> = vec![m::max(0.6, len * 0.5), m::max(0.8, len * 0.78), len];

        let mut from: f64 = -0.2;

        for i in 0..3 {
            let mut w: f64 = widths[(i) as usize];
            let mut to: f64 = ends[(i) as usize];

            if to <= from {
                continue;
            }
            dc.draw_rounded_rectangle(
                (if i == 0 { Some(&*CRANEHELPER_YELLOW) } else { Some(&*CRANEHELPER_YELLOW_DARK) }),
                Some(&*CRANEHELPER_EDGE),
                m::r(from, -w / 2.0, to - from + 0.04, w),
                0.03,
                0.03,
            );
            dc.draw_line(&*CRANEHELPER_THIN, m::p(from, 0.0), m::p(to, 0.0));
            from = to - 0.08;
        }
        {
            let mut x: f64 = 0.2;
            while x < ends[0] - 0.1 {
                dc.draw_line(&*CRANEHELPER_STRIPE, m::p(x, -0.12), m::p(x, -0.08));
                x += 0.25;
            }
        }
        dc.draw_rounded_rectangle(Some(&*CRANEHELPER_RED), Some(&*CRANEHELPER_EDGE), m::r(len - 0.04, -0.1, 0.14, 0.2), 0.04, 0.04);
        dc.draw_ellipse(Some(&*CRANEHELPER_STEEL), Some(&*CRANEHELPER_EDGE), m::p(len + 0.03, -0.04), 0.035, 0.035);
        dc.draw_ellipse(Some(&*CRANEHELPER_STEEL), Some(&*CRANEHELPER_EDGE), m::p(len + 0.03, 0.04), 0.035, 0.035);
        let mut block: P = m::p(len + 0.08, 0.06 * dip);

        dc.draw_line(&*CRANEHELPER_ROPE_THIN, m::p(len + 0.03, -0.04), block + m::v(-0.03, -0.02));
        dc.draw_line(&*CRANEHELPER_ROPE_THIN, m::p(len + 0.03, 0.04), block + m::v(-0.03, 0.02));
        let mut bs: f64 = 1.0 - 0.25 * dip;

        dc.draw_rounded_rectangle(
            Some(&*CRANEHELPER_YELLOW),
            Some(&*CRANEHELPER_EDGE),
            m::r(block.x - 0.07 * bs, block.y - 0.06 * bs, 0.14 * bs, 0.12 * bs),
            0.03,
            0.03,
        );
        dc.draw_rectangle(Some(&*CRANEHELPER_STRIPE2), None, m::r(block.x - 0.07 * bs, block.y - 0.015 * bs, 0.14 * bs, 0.03 * bs));
        dc.draw_ellipse(Some(&*CRANEHELPER_WEIGHT), None, block + m::v(0.08 * bs, 0.0), 0.03 * bs, 0.03 * bs);
        dc.pop();
        dc.pop();
        Soft::draw(dc, &*CRANEHELPER_CRANE_LAMP, m::p(1.0, 0.0), 0.1, 0.1, 1.0, 64);
        dc.pop();
    }
}

impl Helper for CraneHelper {
    fn icon_at(&self, mut id: &str, mut t: f64) -> (bool, Option<P>) {
        let mut f: (bool, bool, Way, f64, P) = self.base.find(id, t);

        let mut at: Option<P> = None;

        if f.0 {
            at = (if f.1 { Some(self.place(f.2, f.3)) } else { Some(f.4) });
        }
        return (f.0, at);
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        if t < self.base.begin || t > self.base.end {
            return;
        }
        let (mut p, mut h) = self.base.pose(t);
        let (mut a, mut l) = self.boom_at(t);
        let mut outriggers: f64 = CraneHelper::ease(&self.legs.select(|x: (f64, f64)| (x.0, x.1)), t);
        let mut dip: f64 = CraneHelper::ease(&self.hook.select(|x: (f64, f64)| (x.0, x.1)), t);

        CraneHelper::draw_truck(dc, p, h, self.base.r, outriggers, a - h, l, dip);
    }
    fn end(&self) -> f64 {
        self.base.end
    }
    fn carried(&self) -> i32 {
        self.base.carried()
    }
}

pub static DRONEHELPER_PAD_FILL: LazyLock<Brush> = LazyLock::new(|| Fly::b("#3A3F46"));
pub static DRONEHELPER_PAD_MARK: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E8EAEC"));
pub static DRONEHELPER_BODY: LazyLock<Brush> = LazyLock::new(|| Fly::b("#F2F4F6"));
pub static DRONEHELPER_BODY_ACCENT: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2E7DD7"));
pub static DRONEHELPER_ARM: LazyLock<Brush> = LazyLock::new(|| Fly::b("#30343A"));
pub static DRONEHELPER_DISC: LazyLock<Brush> = LazyLock::new(|| Fly::b("#30202428"));
pub static DRONEHELPER_BLADE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#202428"));
pub static DRONEHELPER_LED: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E040FF80"));
pub static DRONEHELPER_LED_RED: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FF3030"));
pub static DRONEHELPER_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#202428", 0.03));
pub static DRONEHELPER_PAD_EDGE: LazyLock<Pen> = LazyLock::new(|| Fly::p("#E8EAEC", 0.05));
#[derive(Clone, Default)]
pub struct DroneHelper {
    pub base: PathHelper,
    pub drones: Vec<Vec<(f64, P, f64)>>,
    pub carrying: Vec<Vec<(f64, f64)>>,
    pub pad: P,
}

impl DroneHelper {
    pub fn place(&self, mut w: Way, mut q: f64) -> P {
        self.at(w.index, q) + m::v(0.0, self.base.r * 0.05)
    }
    pub fn new(mut pick_of: &dyn Fn(&str) -> P, mut home: &HashMap<String, P>, mut from_cart: bool, mut start: f64, mut size: f64, mut primary: R, mut order: &[String]) -> Self {
        let mut this = Self::default();
        this.base = PathHelper::new(size, start);
        this.pad = m::p(primary.x + this.base.r * 1.6, primary.bottom() - this.base.r * 1.6);
        let mut ids: Vec<String> = order.to_vec();

        let mut count: i32 = m::clamp(((ids.len() as i32) + 3) / 4, 2, 6);

        let mut speed: f64 = this.base.r * 5.2;
        let mut end: f64 = start;

        for d in 0..count {
            let mut path: Vec<(f64, P, f64)> = Vec::new();

            let mut busy: Vec<(f64, f64)> = Vec::new();

            this.drones.push(path.clone());
            this.carrying.push(busy.clone());
            let mut p: P = this.pad + m::v(((d % 3 - 1) as f64) * this.base.r * 0.9, ((d / 3) as f64) * this.base.r * 0.9);

            let mut t: f64 = start + (d as f64) * 0.3;

            path.push((t, p, 0.0));
            t += 0.35;
            path.push((t, p, 1.0));
            {
                let mut n: i32 = d;
                while n < (ids.len() as i32) {
                    let mut id: String = ids[(n) as usize].clone();

                    let mut from: P = (if from_cart { this.pad } else { pick_of(&id) });

                    let mut to: P = home[id.as_str()];

                    fn go_f(mut target: P, mut alt: f64, mut extra: f64, speed: f64, path: &mut Vec<(f64, P, f64)>, p: &mut P, t: &mut f64) {
                        (*t) += m::max(0.35, (target - (*p)).len() / speed) + extra;
                        (*path).push(((*t), target, alt));
                        (*p) = target;
                    }
                    go_f(from, 1.0, 0.0, speed, &mut path, &mut p, &mut t);
                    t += 0.22;
                    path.push((t, p, 0.35));
                    let mut grabbed: f64 = t;

                    t += 0.18;
                    path.push((t, p, 1.0));
                    go_f(to, 1.0, 0.0, speed, &mut path, &mut p, &mut t);
                    t += 0.22;
                    path.push((t, p, 0.35));
                    busy.push((grabbed, t));
                    let mut index: i32 = d;

                    this.base.trips.insert(id.clone(), (Vec::new(), home[id.as_str()]));
                    this.base.leg(
                        &id,
                        home[id.as_str()],
                        grabbed,
                        t,
                        PathHelper::wy(3, Default::default(), Default::default(), Default::default(), 0.0, 1.0, index),
                    );
                    t += 0.18;
                    path.push((t, p, 1.0));
                    n += count;
                }
            }
            t += m::max(
                0.35,
                (this.pad + m::v(((d % 3 - 1) as f64) * this.base.r * 0.9, ((d / 3) as f64) * this.base.r * 0.9) - p).len() / speed,
            );
            let mut land: P = this.pad + m::v(((d % 3 - 1) as f64) * this.base.r * 0.9, ((d / 3) as f64) * this.base.r * 0.9);

            path.push((t, land, 1.0));
            t += 0.35;
            path.push((t, land, 0.0));
            end = m::max(end, t);
        }
        this.base.end = end + 0.3;
        this
    }
    pub fn state(&self, mut d: i32, mut t: f64) -> (P, f64, f64) {
        let mut path: Vec<(f64, P, f64)> = self.drones[(d) as usize].clone();

        if t <= path[0].0 {
            return (path[0].1, path[0].2, 0.0);
        }
        for i in 1..(path.len() as i32) {
            if t <= path[(i) as usize].0 {
                let mut k: f64 = Fly::smooth((t - path[(i - 1) as usize].0) / m::max(1e-6, path[(i) as usize].0 - path[(i - 1) as usize].0));

                let mut v: V = path[(i) as usize].1 - path[(i - 1) as usize].1;

                return (
                    path[(i - 1) as usize].1 + v * k,
                    path[(i - 1) as usize].2 + (path[(i) as usize].2 - path[(i - 1) as usize].2) * k,
                    (if v.len2() > 1.0 { m::atan2(v.y, v.x) } else { 0.0 }),
                );
            }
        }
        return (path[path.len() - 1].1, path[path.len() - 1].2, 0.0);
    }
    pub fn at(&self, mut d: i32, mut t: f64) -> P {
        self.state(d, t).0
    }
    pub fn draw_drone(mut dc: &Dc, mut at: P, mut heading: f64, mut size: f64, mut alt: f64, mut spin: f64, mut loaded: bool) {
        let mut scale: f64 = size * (0.85 + 0.2 * alt);

        dc.push_transform(Mat::shift(size * 0.35 * alt, size * 0.55 * alt));
        dc.push_transform(Fly::frame(at, heading, scale));
        dc.draw_ellipse(Some(&*FLY_SHADOW), None, m::p(0.0, 0.0), 0.9, 0.9);
        dc.pop();
        dc.pop();
        dc.push_transform(Fly::frame(at, heading, scale));
        for mut ax in vec![-1.0, 1.0] {
            for mut ay in vec![-1.0, 1.0] {
                let mut rotor: P = m::p(ax * 0.55, ay * 0.55);

                let mut arm: Geometry = Geometry::open_new();

                {
                    let mut g: Geometry = arm.open();
                    g.begin_figure(m::p(ax * 0.08, ay * 0.12), true, true);
                    g.line_to(m::p(rotor.x + ay * 0.04, rotor.y - ax * 0.04), true, false);
                    g.line_to(m::p(rotor.x - ay * 0.04, rotor.y + ax * 0.04), true, false);
                    g.line_to(m::p(-ax * 0.04 + ax * 0.08, ay * 0.04), true, false);
                }

                dc.draw_geometry(Some(&*DRONEHELPER_ARM), None, &arm);
                dc.draw_ellipse(Some(&*DRONEHELPER_DISC), None, rotor, 0.42, 0.42);
                let mut a: f64 = spin * (if ax * ay > 0.0 { 1.0 } else { -1.0 });

                dc.draw_line(
                    &Pen::new(&*DRONEHELPER_BLADE, 0.07, false, false),
                    rotor + m::v(m::cos(a), m::sin(a)) * 0.38,
                    rotor - m::v(m::cos(a), m::sin(a)) * 0.38,
                );
                dc.draw_ellipse(Some(&*DRONEHELPER_ARM), None, rotor, 0.07, 0.07);
            }
        }
        dc.draw_rounded_rectangle(Some(&*DRONEHELPER_BODY), Some(&*DRONEHELPER_EDGE), m::r(-0.3, -0.22, 0.6, 0.44), 0.14, 0.14);
        dc.draw_rounded_rectangle(Some(&*DRONEHELPER_BODY_ACCENT), None, m::r(-0.3, -0.05, 0.6, 0.1), 0.04, 0.04);
        if loaded {
            dc.draw_rectangle(None, Some(&*DRONEHELPER_EDGE), m::r(-0.24, -0.3, 0.48, 0.6));
        }
        Soft::draw(dc, &*DRONEHELPER_LED, m::p(0.3, 0.14), 0.08, 0.08, 1.0, 64);
        Soft::draw(dc, &*DRONEHELPER_LED_RED, m::p(0.3, -0.14), 0.08, 0.08, 1.0, 64);
        dc.pop();
    }
}

impl Helper for DroneHelper {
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
        dc.draw_ellipse(
            Some(&*DRONEHELPER_PAD_FILL),
            Some(&*DRONEHELPER_PAD_EDGE),
            self.pad + m::v(0.0, self.base.r * 0.4),
            self.base.r * 1.7,
            self.base.r * 1.5,
        );
        dc.push_transform(Fly::frame(self.pad + m::v(0.0, self.base.r * 0.4), 0.0, self.base.r));
        dc.draw_rectangle(Some(&*DRONEHELPER_PAD_MARK), None, m::r(-0.32, -0.4, 0.1, 0.8));
        dc.draw_rectangle(Some(&*DRONEHELPER_PAD_MARK), None, m::r(0.22, -0.4, 0.1, 0.8));
        dc.draw_rectangle(Some(&*DRONEHELPER_PAD_MARK), None, m::r(-0.22, -0.05, 0.44, 0.1));
        dc.pop();
        for d in 0..(self.drones.len() as i32) {
            let (mut p, mut alt, mut heading) = self.state(d, t);
            let mut loaded: bool = self.carrying[(d) as usize].any_(|c: (f64, f64)| t >= c.0 && t <= c.1);

            DroneHelper::draw_drone(dc, p, heading, self.base.r * 0.62, alt, t * 7.0 + (d as f64), loaded);
        }
    }
    fn end(&self) -> f64 {
        self.base.end
    }
    fn carried(&self) -> i32 {
        self.base.carried()
    }
}
