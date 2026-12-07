use super::*;

pub const BOMBER_CRUISE: f64 = 0.16;
pub const BOMBER_PATH_STEP: f64 = 0.01;
pub static BOMBER_TRAIL_WIDE: LazyLock<Pen> = LazyLock::new(|| Bomber::make_pen(Color::argb(40, 230, 230, 235), 6.0));
pub static BOMBER_TRAIL_CORE: LazyLock<Pen> = LazyLock::new(|| Bomber::make_pen(Color::argb(110, 245, 245, 250), 1.6));
#[derive(Clone, Default, PartialEq)]
pub struct Bomber {
    pub reach: f64,
    pub stage: R,
    pub span: f64,
    pub enter: f64,
    pub release0: f64,
    pub release_step: f64,
    pub sweep_start: f64,
    pub missiles: Vec<BomberMissile>,
    pub end: f64,
    pub distance: Vec<f64>,
}

impl Bomber {
    pub fn new(mut stage: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.reach = f64::INFINITY;
        this.stage = stage;
        this.span = Scale::per_meter(icon_size) * 54.1;
        this.enter = 0.3;
        this.sweep_start = this.enter + (stage.w * 0.5 + this.span * 0.8) / (stage.w * BOMBER_CRUISE);
        this.release0 = this.enter + 0.6;
        this.release_step = (if (targets.len() as i32) > 1 {
            (this.sweep_start - 0.25 - this.release0) / (((targets.len() as i32) - 1) as f64)
        } else {
            0.0
        });
        this.build_path();
        let mut random: Random = Random::new(160);

        this.missiles = vec![Default::default(); (targets.len() as i32) as usize];
        for i in 0..(this.missiles.len() as i32) {
            let mut rt: f64 = this.release0 + (i as f64) * this.release_step;

            let (mut pos, mut heading) = this.pose(rt);
            let mut dir: V = m::v(m::cos(heading), m::sin(heading));

            let mut side: V = m::v(-dir.y, dir.x) * ((if i % 2 == 0 { 1.0 } else { -1.0 }) * this.span * 0.02);

            let mut drop: P = pos - dir * this.span * 0.02 + side * 0.3;

            let mut ignite: f64 = rt + 0.55;

            let mut dist: f64 = (targets[(i) as usize] - drop).len();

            let mut flight: f64 = 1.2 + dist / m::max(1.0, stage.w * 0.55);

            this.missiles[(i) as usize] = BomberMissile {
                drop: drop,
                v0: dir * this.speed(rt),
                target: targets[(i) as usize],
                release: rt,
                ignite: ignite,
                impact: ignite + flight,
                seed: random.next_f64(),
            };
        }
        let mut gone: f64 = this.sweep_start;

        while gone < this.sweep_start + 9.0 && this.pose(gone).0.x < stage.right() + this.span {
            gone += 0.05;
        }
        this.end = m::max(this.last_impact(), gone + 0.2);
        this
    }
    pub fn speed(&self, mut t: f64) -> f64 {
        self.stage.w * (BOMBER_CRUISE + 0.5 * Bomber::smooth((t - self.sweep_start) / 1.8) * m::max(0.0, t - self.sweep_start))
    }
    pub fn build_path(&mut self) {
        let mut n: i32 = ((20.0 / BOMBER_PATH_STEP) as i32) + 2;

        self.distance = vec![0.0; (n) as usize];
        for i in 1..n {
            self.distance[(i) as usize] = self.distance[(i - 1) as usize] + self.speed(self.enter + ((i - 1) as f64) * BOMBER_PATH_STEP) * BOMBER_PATH_STEP;
        }
    }
    pub fn distance(&self, mut t: f64) -> f64 {
        let mut f: f64 = m::clamp((t - self.enter) / BOMBER_PATH_STEP, 0.0, ((self.distance.len() as i32) as f64) - 1.001);

        let mut i: i32 = ((f) as i32);

        return self.distance[(i) as usize] + (self.distance[(i + 1) as usize] - self.distance[(i) as usize]) * (f - (i as f64));
    }
    pub fn pose(&self, mut t: f64) -> (P, f64) {
        return (
            self.place(t),
            m::atan2(self.place(t + 0.02).y - self.place(t - 0.02).y, self.place(t + 0.02).x - self.place(t - 0.02).x),
        );
    }
    pub fn place(&self, mut t: f64) -> P {
        let mut s: f64 = self.distance(t);

        let mut climb: f64 = t - self.sweep_start;

        climb = (if climb > 0.0 { climb * climb / (climb + 1.2) } else { 0.0 });
        return m::p(
            self.stage.x - self.span * 0.8 + s,
            self.stage.y + self.stage.h * 0.24 + m::sin(s / self.stage.w * 2.2) * self.stage.h * 0.05 - climb * self.stage.h * 0.03,
        );
    }
    pub fn sweep(&self, mut t: f64) -> f64 {
        20.0 + 45.0 * Bomber::smooth((t - self.sweep_start) / 1.6)
    }
    pub fn missile_at(&self, mut m: BomberMissile, mut t: f64) -> (P, V, f64, bool, f64) {
        if t < m.ignite {
            let mut k: f64 = t - m.release;

            let mut p: P = m.drop + m.v0 * k * 0.85;

            let mut dir: V = m.v0;

            dir = dir.norm();
            return (p, dir, 0.0, false, 1.0 - 0.35 * k);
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
        return ((pos).p(), vel, Bomber::smooth((t - m.ignite) / 0.35), true, 0.65 * (1.0 - u));
    }
    pub fn make_pen(mut c: Color, mut w: f64) -> Pen {
        let mut p: Pen = Pen::new(&Brush::solid(c), w, true, true);

        return p.clone();
    }
    pub fn smooth(mut v: f64) -> f64 {
        v = m::clamp(v, 0.0, 1.0);
        return v * v * (3.0 - 2.0 * v);
    }
}

impl Attack for Bomber {
    fn reach(&self) -> f64 {
        self.reach
    }
    fn explodes(&self) -> bool {
        true
    }
    fn blasts(&self) -> Vec<(P, f64)> {
        self.missiles.select(|m: BomberMissile| (m.target, m.impact))
    }
    fn last_impact(&self) -> f64 {
        self.missiles.max_by(|m: BomberMissile| m.impact)
    }
    fn end(&self) -> f64 {
        self.end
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

            dc.draw_geometry(None, Some(&*BOMBER_TRAIL_WIDE), &trail);
            dc.draw_geometry(None, Some(&*BOMBER_TRAIL_CORE), &trail);
        }
        for mut m in self.missiles.iter().cloned() {
            if t < m.release || t >= m.impact {
                continue;
            }
            let (mut pos, mut dir, mut fold, mut burning, mut alt) = self.missile_at(m, t);
            Art::missile(dc, pos, dir, fold, burning, alt, u, t + m.seed);
        }
        if t >= self.enter && t <= self.end {
            let (mut pos, mut heading) = self.pose(t);
            let mut afterburner: f64 = Bomber::smooth((t - self.sweep_start + 0.2) / 0.5);

            Art::bomber(dc, pos, heading, self.sweep(t), false, afterburner, u, t);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BomberMissile {
    pub drop: P,
    pub v0: V,
    pub target: P,
    pub release: f64,
    pub ignite: f64,
    pub impact: f64,
    pub seed: f64,
}
