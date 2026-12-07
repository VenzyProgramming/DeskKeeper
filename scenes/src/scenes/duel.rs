use super::*;

pub const DUELRAID_FLIGHT: f64 = 1.25;
pub const DUELRAID_TRAIL_LIFE: f64 = 4.0;
pub const DUELRAID_SMOOTH: f64 = 150.0;
pub static DUELRAID_SMOKE: LazyLock<Brush> = LazyLock::new(|| Fly::b("#E6EEF0F2"));
pub static DUELRAID_VAPOR: LazyLock<Brush> = LazyLock::new(|| Fly::b("#FFFFFFFF"));
pub static DUELRAID_BURNER: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FF9A3C"));
pub static DUELRAID_BURNER_CORE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F8FFE8C0"));
pub static DUELRAID_MUZZLE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FFD27A"));
pub static DUELRAID_SOOT: LazyLock<Brush> = LazyLock::new(|| Art::glow("#B0262628"));
pub static DUELRAID_FIRE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FF8A2A"));
pub static DUELRAID_FIRE_CORE: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F8FFE6A0"));
pub static DUELRAID_HEAT: LazyLock<Brush> = LazyLock::new(|| Art::glow("#90FFB060"));
pub static DUELRAID_ASH: LazyLock<Brush> = LazyLock::new(|| Fly::b("#2A2A2C"));
#[derive(Clone, Default, PartialEq)]
pub struct DuelRaid {
    pub line: Vec<P>,
    pub cum: Vec<f64>,
    pub shots: Vec<DuelRaidShot>,
    pub bursts: Vec<DuelRaidBurst>,
    pub fans: Vec<DuelRaidFan>,
    pub passes: Vec<f64>,
    pub leads: Vec<f64>,
    pub speed: f64,
    pub span_f: f64,
    pub span_s: f64,
    pub u_f: f64,
    pub u_s: f64,
    pub along: f64,
    pub side: f64,
    pub t0: f64,
    pub length: f64,
    pub break_at: f64,
    pub kill_at: f64,
    pub crash_at: f64,
    pub air_bursts: Vec<(P, f64, f64)>,
    pub kill_point: P,
    pub kill_velocity: V,
    pub kill_heading: f64,
    pub blasts: Vec<(P, f64)>,
    pub blast_sizes: Option<Vec<f64>>,
    pub last_impact: f64,
    pub end: f64,
    pub reach: f64,
    pub track_f: Option<FlightTrack>,
    pub track_s: Option<FlightTrack>,
}

impl DuelRaid {
    pub fn bursts(&self) -> Vec<DuelRaidBurst> {
        self.bursts.clone()
    }
    pub fn fans(&self) -> Vec<DuelRaidFan> {
        self.fans.clone()
    }
    pub fn kill_at(&self) -> f64 {
        self.kill_at
    }
    pub fn crash_at(&self) -> f64 {
        self.crash_at
    }
    pub fn air_bursts(&self) -> Vec<(P, f64, f64)> {
        self.air_bursts.clone()
    }
    pub fn new(mut area: R, mut targets: &[P], mut icon_size: f64) -> Self {
        let mut this = Self::default();
        this.kill_at = f64::MAX / 4.0;
        this.crash_at = f64::MAX / 4.0;
        this.span_f = Scale::per_meter(icon_size) * 10.7;
        this.span_s = Scale::per_meter(icon_size) * 14.1;
        this.u_f = this.span_f / 68.0;
        this.u_s = this.span_s / 70.0;
        this.speed = m::max(area.w / 7.5, this.span_s * 2.4);
        let mut turn_rate: f64 = 70.0 * m::PI / 180.0;
        let mut radius: f64 = this.speed / turn_rate;

        this.side = m::min(this.span_s * 1.1, radius * 0.45);
        this.along = this.side;
        this.reach = icon_size * 0.5;
        this.break_at = f64::MAX / 4.0;
        let mut open: Vec<P> = targets.to_vec();

        let mut groups: Vec<Vec<P>> = Vec::new();

        let mut inner: R = area;

        inner = inner.grow(-this.span_s * 2.5, -this.span_s * 2.5);
        if inner.is_empty() {
            inner = area;
        }
        let mut mid: P = m::p(inner.x + inner.w / 2.0, inner.y + inner.h / 2.0);

        let mut start: P = m::p(area.x - this.span_s * 6.0, (if (open.len() as i32) > 0 { open.order_by(|p: P| p.x).first_().y } else { mid.y }));

        let mut prev: P = start;

        while (open.len() as i32) > 0 {
            let mut here: P = prev;

            let mut seed: P = open.order_by(|p: P| (p - here).len2()).first_();

            let mut g: Vec<P> = open.order_by(|p: P| (p - seed).len2()).take_(6).where_(|p: P| (p - seed).len() < icon_size * 4.8);

            open.remove_all_(|a_: P| g.contains(&a_));
            groups.push(g.clone());
            prev = m::p(g.average_by(|p: P| p.x), g.average_by(|p: P| p.y));
        }
        let mut index: Vec<i32> = Vec::new();

        let mut dt: f64 = 1.0 / 120.0;

        let mut capture: f64 = m::max(icon_size * 2.2, radius * 0.9);

        let mut pos: P = start;

        let mut hd: f64 = (if (groups.len() as i32) > 0 {
            m::atan2(groups[0].average_by(|p: P| p.y) - start.y, groups[0].average_by(|p: P| p.x) - start.x)
        } else {
            0.0
        });

        let mut rate: f64 = 0.0;

        let mut roll_accel: f64 = 45.0 * m::PI / 180.0;
        let mut gain: f64 = 1.1;

        fn turn_f(mut delta: f64, turn_rate: f64, dt: f64, hd: &mut f64, rate: &mut f64, roll_accel: f64, gain: f64) {
            let mut want: f64 = m::clamp(delta * gain, -turn_rate, turn_rate);

            let mut stop: f64 = m::sqrt(2.0 * roll_accel * m::abs(delta));

            want = m::clamp(want, -stop, stop);
            (*rate) += m::clamp(want - (*rate), -roll_accel * dt, roll_accel * dt);
            (*hd) += (*rate) * dt;
        }
        fn step_f(this: &mut DuelRaid, dt: f64, pos: &mut P, hd: f64) {
            (*pos) += m::v(m::cos(hd), m::sin(hd)) * this.speed * dt;
            this.cum.push(
                (if (this.line.len() as i32) == 0 {
                    0.0
                } else {
                    this.cum[this.cum.len() - 1] + ((*pos) - this.line[this.line.len() - 1]).len()
                }),
            );
            this.line.push((*pos));
        }
        this.line.push(pos);
        this.cum.push(0.0);
        let mut min_gap: f64 = 3.5;

        let mut last_pass: i32 = 0;

        fn steer_f(mut aim: P, turn_rate: f64, pos: &mut P, hd: &mut f64, rate: &mut f64, dt: f64, roll_accel: f64, gain: f64, this: &mut DuelRaid) {
            let mut want: f64 = m::atan2(aim.y - (*pos).y, aim.x - (*pos).x);

            turn_f(m::remainder(want - (*hd), 2.0 * m::PI), turn_rate, dt, &mut (*hd), &mut (*rate), roll_accel, gain);
            step_f(this, dt, &mut (*pos), (*hd));
        }
        for gi in 0..(groups.len() as i32) {
            let mut g: Vec<P> = groups[(gi) as usize].clone();

            let mut c: P = m::p(g.average_by(|p: P| p.x), g.average_by(|p: P| p.y));

            if gi > 0 {
                let mut away: P = mid + (mid - c) * 0.35;

                {
                    let mut run: f64 = 0.0;
                    while run < this.speed * min_gap * 0.3 {
                        steer_f(away, turn_rate, &mut pos, &mut hd, &mut rate, dt, roll_accel, gain, &mut this);
                        run += this.speed * dt;
                    }
                }
            }
            let mut turned: f64 = 0.0;
            let mut best: f64 = f64::MAX;

            let mut best_index: i32 = (this.line.len() as i32) - 1;

            for guard in 0..120 * 30 {
                let mut dist: f64 = (c - pos).len();

                if dist < best && ((index.len() as i32) == 0 || (((this.line.len() as i32) - 1 - last_pass) as f64) * dt >= min_gap) {
                    best = dist;
                    best_index = (this.line.len() as i32) - 1;
                }
                let mut rested: bool = (index.len() as i32) == 0 || (((this.line.len() as i32) - 1 - last_pass) as f64) * dt >= min_gap;

                if dist < capture && rested {
                    break;
                }
                if turned > 2.0 * m::PI && dist > best + this.speed * 0.3 {
                    break;
                }
                let mut want: f64 = m::atan2(c.y - pos.y, c.x - pos.x);

                let mut before: f64 = hd;

                turn_f(m::remainder(want - hd, 2.0 * m::PI), turn_rate, dt, &mut hd, &mut rate, roll_accel, gain);
                turned += m::abs(hd - before);
                step_f(&mut this, dt, &mut pos, hd);
            }
            index.push(best_index);
            last_pass = best_index;
        }
        let mut finale_index: i32 = (this.line.len() as i32) - 1;

        {
            let mut run: f64 = 0.0;
            while run < this.speed * 7.5 {
                steer_f(mid, turn_rate, &mut pos, &mut hd, &mut rate, dt, roll_accel, gain, &mut this);
                run += this.speed * dt;
            }
        }
        let mut diag: f64 = m::sqrt(area.w * area.w + area.h * area.h);

        {
            let mut run: f64 = 0.0;
            while run < diag * 1.6 + this.span_s * 10.0 {
                turn_f(0.0, turn_rate, dt, &mut hd, &mut rate, roll_accel, gain);
                step_f(&mut this, dt, &mut pos, hd);
                run += this.speed * dt;
            }
        }
        this.length = this.cum[this.cum.len() - 1];
        let mut first_d: f64 = (if (groups.len() as i32) > 0 { this.cum[(index[0]) as usize] } else { 0.0 });

        this.t0 = m::max(0.3, 1.8 - (first_d - this.along) / this.speed);
        for i in 0..(groups.len() as i32) {
            this.passes.push(this.t0 + (this.cum[(index[(i) as usize]) as usize] - this.along) / this.speed);
            this.leads.push((if i % 2 == 0 { 1.0 } else { -1.0 }));
        }
        let mut blasts: Vec<(P, f64)> = Vec::new();

        for i in 0..(groups.len() as i32) {
            let mut tp: f64 = this.passes[(i) as usize];

            let mut by_f35: bool = this.leads[(i) as usize] < 0.0;

            this.fans.push(DuelRaidFan { of_f35: !by_f35, start: tp - 0.4 });
            if i % 2 == 1 {
                this.bursts.push(DuelRaidBurst { by_f35: by_f35, start: tp - 1.05 });
            }
            let mut g: Vec<P> = groups[(i) as usize].order_by(|p: P| (p - this.plane_at(!by_f35, tp - 0.4)).len());

            for k in 0..(g.len() as i32) {
                let mut impact: f64 = tp + 0.1 + (k as f64) * 0.18;
                let mut best: f64 = impact - DUELRAID_FLIGHT;
                let mut best_angle: f64 = f64::MAX;

                {
                    let mut fire: f64 = impact - 1.6;
                    while fire <= impact - 0.8 {
                        let mut h: f64 = this.heading(by_f35, fire);

                        let mut to: V = this.plane_at(!by_f35, fire) - this.plane_at(by_f35, fire);

                        let mut off: f64 = m::abs(m::remainder(m::atan2(to.y, to.x) - h, 2.0 * m::PI));

                        if off < best_angle - 0.02 {
                            best_angle = off;
                            best = fire;
                        }
                        fire += 0.05;
                    }
                }
                this.shots.push(DuelRaidShot {
                    by_f35: by_f35,
                    fire: best,
                    impact: impact,
                    to: g[(k) as usize],
                });
                blasts.push((g[(k) as usize], impact));
            }
        }
        this.blasts = blasts.clone();
        this.blast_sizes = Some(blasts.select(|_| 1.05));
        this.last_impact = (if (blasts.len() as i32) > 0 { blasts.max_by(|b: (P, f64)| b.1) } else { 2.0 });
        let mut final_pass: f64 = (if (this.passes.len() as i32) > 0 { this.passes[this.passes.len() - 1] } else { 1.8 });

        this.passes.push(final_pass + 3.5);
        this.leads.push(1.0);
        fn aim_f(mut from: f64, mut to: f64, this: &DuelRaid) -> f64 {
            let mut best: f64 = from;
            let mut best_angle: f64 = f64::MAX;

            {
                let mut fire: f64 = from;
                while fire <= to {
                    let mut v: V = this.plane_at(true, fire) - this.plane_at(false, fire);

                    let mut off: f64 = m::abs(m::remainder(m::atan2(v.y, v.x) - this.heading(false, fire), 2.0 * m::PI));

                    if off < best_angle - 0.02 {
                        best_angle = off;
                        best = fire;
                    }
                    fire += 0.05;
                }
            }
            return best;
        }
        let mut fire1: f64 = aim_f(final_pass + 3.6, final_pass + 4.6, &this);
        let mut hit1: f64 = fire1 + 1.25;

        this.fans.push(DuelRaidFan { of_f35: true, start: fire1 + 0.45 });
        fn decoy_f(this: &DuelRaid, hit1: f64) -> P {
            let mut hh: f64 = this.heading(true, hit1 - 0.5);

            let mut back: V = -m::v(m::cos(hh), m::sin(hh));

            let mut across: V = m::v(-back.y, back.x);

            return this.plane_at(true, hit1 - 0.5) + back * this.span_f * 1.6 + across * this.span_f * 0.9;
        }
        let mut decoy_shot: i32 = (this.shots.len() as i32);
        let mut decoy_burst: i32 = (this.air_bursts.len() as i32);

        this.shots.push(DuelRaidShot {
            by_f35: false,
            fire: fire1,
            impact: hit1,
            to: decoy_f(&this, hit1),
        });
        this.air_bursts.push((decoy_f(&this, hit1), hit1, 0.6));
        this.bursts.push(DuelRaidBurst { by_f35: false, start: fire1 + 0.25 });
        let mut fire2: f64 = aim_f(fire1 + 0.7, fire1 + 1.5, &this);

        this.kill_at = fire2 + 1.25;
        this.fans.push(DuelRaidFan {
            of_f35: true,
            start: this.kill_at - 0.7,
        });
        this.kill_point = this.plane_at(true, this.kill_at);
        this.kill_velocity = (this.plane_at(true, this.kill_at) - this.plane_at(true, this.kill_at - 0.05)) / 0.05;
        this.kill_heading = this.heading(true, this.kill_at);
        let mut kill_shot: i32 = (this.shots.len() as i32);
        let mut kill_burst: i32 = (this.air_bursts.len() as i32);

        this.shots.push(DuelRaidShot {
            by_f35: false,
            fire: fire2,
            impact: this.kill_at,
            to: this.kill_point,
        });
        this.air_bursts.push((this.kill_point, this.kill_at, 1.4));
        this.crash_at = this.kill_at + 2.6;
        this.air_bursts.push((this.wreck_at(this.crash_at), this.crash_at, 1.7));
        this.break_at = this.kill_at + 0.9;
        this.last_impact = m::max(this.last_impact, this.crash_at + 1.0);
        this.end = m::max(m::max(this.last_impact + 0.4, this.break_at + 3.2), this.crash_at + 2.6);
        this.track_f = Some(FlightTrack::new(&|t: f64| this.planned(true, t), 0.0, this.end, 120.0, 80.0, 0.45));
        this.track_s = Some(FlightTrack::new(&|t: f64| this.planned(false, t), 0.0, this.end, 120.0, 80.0, 0.45));
        this.shots[(decoy_shot) as usize] = {
            let mut w_ = this.shots[(decoy_shot) as usize].clone();
            w_.to = decoy_f(&this, hit1);
            w_
        };
        this.air_bursts[(decoy_burst) as usize] = (decoy_f(&this, hit1), hit1, 0.6);
        this.kill_point = this.plane_at(true, this.kill_at);
        this.kill_velocity = (this.plane_at(true, this.kill_at) - this.plane_at(true, this.kill_at - 0.05)) / 0.05;
        this.kill_heading = this.heading(true, this.kill_at);
        this.shots[(kill_shot) as usize] = {
            let mut w_ = this.shots[(kill_shot) as usize].clone();
            w_.to = this.kill_point;
            w_
        };
        this.air_bursts[(kill_burst) as usize] = (this.kill_point, this.kill_at, 1.4);
        this.air_bursts[(kill_burst + 1) as usize] = (this.wreck_at(this.crash_at), this.crash_at, 1.7);
        this
    }
    pub fn on_line(&self, mut d: f64) -> P {
        if d <= 0.0 {
            let mut v0: V = self.line[1] - self.line[0];

            v0 = v0.norm();
            return self.line[0] + v0 * d;
        }
        if d >= self.length {
            let mut v1: V = self.line[self.line.len() - 1] - self.line[self.line.len() - 2];

            v1 = v1.norm();
            return self.line[self.line.len() - 1] + v1 * (d - self.length);
        }
        let mut i: i32 = self.cum.binary_search_(d);

        if i < 0 {
            i = !i - 1;
        }
        i = m::clamp(i, 0, (self.line.len() as i32) - 2);
        let mut seg: f64 = self.cum[(i + 1) as usize] - self.cum[(i) as usize];
        let mut k: f64 = (if seg > 0.0 { (d - self.cum[(i) as usize]) / seg } else { 0.0 });

        return self.line[(i) as usize] + (self.line[(i + 1) as usize] - self.line[(i) as usize]) * k;
    }
    pub fn break_at(&self) -> f64 {
        self.break_at
    }
    pub fn wreck_at(&self, mut t: f64) -> P {
        let mut tau: f64 = m::clamp(t - self.kill_at, 0.0, self.crash_at - self.kill_at);

        return self.kill_point + self.kill_velocity * (1.1 * (1.0 - m::exp(-tau / 1.1)));
    }
    pub fn wreck_heading(&self, mut t: f64) -> f64 {
        let mut tau: f64 = m::max(0.0, t - self.kill_at);

        return self.kill_heading + 1.8 * tau * tau;
    }
    pub fn lead(&self, mut t: f64) -> f64 {
        if (self.passes.len() as i32) == 0 {
            return 1.0;
        }
        if t <= self.passes[0] {
            return self.leads[0];
        }
        for i in 0..(self.passes.len() as i32) - 1 {
            if t > self.passes[(i + 1) as usize] {
                continue;
            }
            let mut gap: f64 = self.passes[(i + 1) as usize] - self.passes[(i) as usize];

            let mut k: f64 = m::clamp((t - self.passes[(i) as usize] - 0.3) / (gap * 0.75), 0.0, 1.0);

            return self.leads[(i) as usize] + (self.leads[(i + 1) as usize] - self.leads[(i) as usize]) * Fly::smooth(k);
        }
        return self.leads[self.leads.len() - 1];
    }
    pub fn f35_ahead(&self, mut t: f64) -> bool {
        self.lead(t) > 0.0
    }
    pub fn plane_at(&self, mut f35: bool, mut t: f64) -> P {
        (if f35 { self.track_f.clone() } else { self.track_s.clone() }).map(|v1| v1.at(t)).unwrap_or(self.planned(f35, t))
    }
    pub fn planned(&self, mut f35: bool, mut t: f64) -> P {
        let mut sign: f64 = (if f35 { 1.0 } else { -1.0 });
        let mut lead: f64 = self.lead(t);

        let mut brk: f64 = Fly::smooth((t - self.break_at) / 1.6);

        let mut theta: f64 = (1.0 - lead) / 2.0 * m::PI;

        let mut d: f64 = (t - self.t0) * self.speed + sign * self.along * m::cos(theta) + brk * sign * self.speed * 0.3 * m::max(0.0, t - self.break_at);

        let mut p: P = self.on_line(d);

        let (mut n, _) = self.across(d);
        let mut lateral: f64 = sign * self.side * m::sin(theta) + sign * brk * brk * self.speed * 0.9 * m::max(0.0, t - self.break_at);

        return p + n * lateral;
    }
    pub fn across(&self, mut d: f64) -> (V, f64) {
        let mut sum: V = V::default();

        let mut n: i32 = 12;

        let mut reach: f64 = self.speed * 0.7;

        for j in -n..=n {
            let mut x: f64 = d + reach * (j as f64) / (n as f64);

            let mut v: V = self.on_line(x + DUELRAID_SMOOTH * 0.5) - self.on_line(x - DUELRAID_SMOOTH * 0.5);

            if v.len() > 0.0 {
                v = v.norm();
                sum += v;
            }
        }
        let mut straight: f64 = sum.len() / ((2 * n + 1) as f64);

        if sum.len() < 1e-6 {
            return (m::v(0.0, 0.0), 0.0);
        }
        sum = sum.norm();
        return (m::v(-sum.y, sum.x), Fly::smooth(m::clamp((straight - 0.6) / 0.35, 0.0, 1.0)));
    }
    pub fn heading(&self, mut f35: bool, mut t: f64) -> f64 {
        if let Some(track) = (if f35 { self.track_f.clone() } else { self.track_s.clone() }).clone() {
            return track.heading(t);
        }
        let mut a: P = self.plane_at(f35, t - 0.04);

        let mut b: P = self.plane_at(f35, t + 0.04);

        return m::atan2(b.y - a.y, b.x - a.x);
    }
    pub fn missile_at(&self, mut s: DuelRaidShot, mut k: f64) -> P {
        let mut h: f64 = self.heading(s.by_f35, s.fire);

        let mut dir: V = m::v(m::cos(h), m::sin(h));

        let mut p0: P = self.plane_at(s.by_f35, s.fire) + dir * (if s.by_f35 { self.span_f } else { self.span_s }) * 0.55;

        let mut p1: P = p0 + dir * (self.speed * 0.9 + self.span_s * 1.5);

        let mut target: P = self.plane_at(!s.by_f35, s.impact - 0.3);

        let mut p2: P = target + (s.to - target) * 0.45;

        let mut p3: P = s.to;

        let mut m: f64 = 1.0 - k;

        return m::p(
            m * m * m * p0.x + 3.0 * m * m * k * p1.x + 3.0 * m * k * k * p2.x + k * k * k * p3.x,
            m * m * m * p0.y + 3.0 * m * m * k * p1.y + 3.0 * m * k * k * p2.y + k * k * k * p3.y,
        );
    }
    pub fn unrest(&self, mut width: f64) -> (f64, f64, f64, f64) {
        let mut max_turn: f64 = 0.0;
        let mut max_acc: f64 = 0.0;

        let mut flips: i32 = 0;

        let mut seconds: f64 = m::max(0.1, self.break_at - 0.5);

        for mut f in vec![true, false] {
            let mut last_rate: f64 = 0.0;

            let mut last_v: V = V::default();

            {
                let mut t: f64 = 0.5;
                while t < self.break_at {
                    let mut rate: f64 = m::remainder(self.heading(f, t + 1.0 / 60.0) - self.heading(f, t), 2.0 * m::PI) * 60.0 * 180.0 / m::PI;

                    max_turn = m::max(max_turn, m::abs(rate));
                    if m::abs(rate) > 8.0 && m::abs(last_rate) > 8.0 && m::sign(rate) != m::sign(last_rate) {
                        flips += 1;
                    }
                    if m::abs(rate) > 8.0 {
                        last_rate = rate;
                    }
                    let mut v: V = (self.plane_at(f, t + 1.0 / 60.0) - self.plane_at(f, t)) * 60.0;

                    if t > 0.5 {
                        max_acc = m::max(max_acc, (v - last_v).len() * 60.0 / self.speed);
                    }
                    last_v = v;
                    t += 1.0 / 60.0;
                }
            }
        }
        return (max_turn, (flips as f64) / (2.0 * seconds), max_acc, self.speed / width);
    }
    pub fn jerk(&self) -> (f64, f64, f64) {
        let mut jet: f64 = 0.0;
        let mut at: f64 = 0.0;
        let mut path: f64 = 0.0;

        let mut h: f64 = 0.05;

        fn rate_f(mut heading: &dyn Fn(f64) -> f64, mut t: f64, h: f64) -> f64 {
            m::remainder(heading(t + h) - heading(t - h), 2.0 * m::PI) / (2.0 * h) * 180.0 / m::PI
        }
        fn path_heading_f(mut t: f64, this: &DuelRaid) -> f64 {
            let mut d: f64 = (t - this.t0) * this.speed;

            let mut v: V = this.on_line(d + 4.0) - this.on_line(d - 4.0);

            return m::atan2(v.y, v.x);
        }
        {
            let mut t: f64 = 0.6;
            while t < self.break_at {
                for mut f in vec![true, false] {
                    let mut a: f64 = m::abs(rate_f(&|x: f64| self.heading(f, x), t + 0.05, h) - rate_f(&|x: f64| self.heading(f, x), t - 0.05, h)) / 0.1;

                    if a > jet {
                        jet = a;
                        at = t;
                    }
                }
                path = m::max(
                    path,
                    m::abs(rate_f(&|a_: f64| path_heading_f(a_, self), t + 0.05, h) - rate_f(&|a_: f64| path_heading_f(a_, self), t - 0.05, h)) / 0.1,
                );
                t += 1.0 / 60.0;
            }
        }
        return (jet, at, path);
    }
    pub fn closest_pass(&self) -> f64 {
        let mut min: f64 = f64::MAX;

        {
            let mut t: f64 = 0.5;
            while t < self.break_at {
                min = m::min(min, (self.plane_at(true, t) - self.plane_at(false, t)).len() / self.span_s);
                t += 1.0 / 60.0;
            }
        }
        return min;
    }
    pub fn metrics(&self, mut icon_size: f64) -> (f64, f64, f64, f64) {
        let mut max_v: f64 = 0.0;

        {
            let mut t: f64 = 0.5;
            while t < self.break_at {
                for mut f in vec![true, false] {
                    let mut v: f64 = (self.plane_at(f, t + 1.0 / 60.0) - self.plane_at(f, t)).len() * 60.0 / self.speed;

                    max_v = m::max(max_v, v);
                }
                t += 1.0 / 60.0;
            }
        }
        let mut angle: f64 = 0.0;
        let mut miss: f64 = 0.0;
        let mut behind: f64 = f64::MAX;

        for mut s in self.shots.iter().cloned() {
            let mut launch: V = self.missile_at(s, 0.02) - self.missile_at(s, 0.0);

            let mut h: f64 = self.heading(s.by_f35, s.fire);

            angle = m::max(angle, m::abs(m::remainder(m::atan2(launch.y, launch.x) - h, 2.0 * m::PI)) * 180.0 / m::PI);
            miss = m::max(miss, (self.plane_at(!s.by_f35, s.impact - 0.3) - s.to).len() / icon_size);
            let mut to: V = self.plane_at(!s.by_f35, s.fire) - self.plane_at(s.by_f35, s.fire);

            behind = m::min(behind, 180.0 - m::abs(m::remainder(m::atan2(to.y, to.x) - h, 2.0 * m::PI)) * 180.0 / m::PI);
        }
        return (max_v, angle, miss, (if behind == f64::MAX { 0.0 } else { behind }));
    }
    pub fn wreck(&self, mut dc: &Dc, mut t: f64) {
        if t < self.kill_at {
            return;
        }
        let mut tau: f64 = t - self.kill_at;
        let mut fall: f64 = self.crash_at - self.kill_at;

        for j in (1..=14).rev() {
            let mut tj: f64 = t - (j as f64) * 0.09;

            if tj < self.kill_at {
                continue;
            }
            let mut age: f64 = t - tj;

            Soft::draw(
                dc,
                &*DUELRAID_SOOT,
                self.wreck_at(tj),
                self.span_f * (0.3 + age * 0.6),
                self.span_f * (0.3 + age * 0.6),
                0.9 * (1.0 - age / 1.35),
                64,
            );
        }
        for k in 0..8 {
            let mut a: f64 = (k as f64) * 0.785 + 0.4;
            let mut v: f64 = self.speed * (0.35 + 0.08 * ((k % 4) as f64));

            let mut life: f64 = 1.4 + 0.15 * ((k % 3) as f64);

            if tau > life {
                continue;
            }
            let mut dir: V = m::v(m::cos(a), m::sin(a));

            let mut p: P = self.kill_point + self.kill_velocity * (0.6 * (1.0 - m::exp(-tau / 0.6))) + dir * v * (0.8 * (1.0 - m::exp(-tau / 0.8)));

            let mut fade: f64 = 1.0 - tau / life;
            let mut z: f64 = self.span_f * (0.05 + 0.02 * ((k % 3) as f64));

            Soft::draw(dc, &*DUELRAID_FIRE, p, z * 2.2, z * 2.2, 0.6 * fade, 64);
            dc.push_transform(Mat::turn_at((tau * ((200 + 60 * k) as f64)) % 360.0, p.x, p.y));
            dc.draw_rectangle(Some(&Soft::fade(&*DUELRAID_ASH, fade)), None, m::r(p.x - z, p.y - z * 0.5, z * 2.0, z));
            dc.pop();
        }
        if tau < fall {
            let mut p: P = self.wreck_at(t);

            let mut k: f64 = tau / fall;

            Soft::draw(dc, &*DUELRAID_FIRE, p, self.span_f * (0.6 + 0.12 * m::sin(t * 31.0)), self.span_f * 0.5, 0.95, 64);
            Planes::f35(dc, p, self.wreck_heading(t), self.u_f * (1.0 - 0.15 * k), 0.45 * (1.0 - Fly::smooth(k)), t, 0.0);
            Soft::draw(
                dc,
                &*DUELRAID_FIRE_CORE,
                p + m::v(m::cos(self.wreck_heading(t)), m::sin(self.wreck_heading(t))) * -self.span_f * 0.25,
                self.span_f * 0.26,
                self.span_f * 0.2,
                0.95,
                64,
            );
            Soft::draw(
                dc,
                &*DUELRAID_FIRE,
                p + m::v(m::cos(self.wreck_heading(t) + 1.6), m::sin(self.wreck_heading(t) + 1.6)) * self.span_f * 0.3,
                self.span_f * 0.22,
                self.span_f * 0.18,
                0.85,
                64,
            );
        } else {
            let mut age: f64 = tau - fall;

            let mut c: P = self.wreck_at(self.crash_at);

            for j in 0..4 {
                Soft::draw(
                    dc,
                    &*DUELRAID_SOOT,
                    c + m::v(m::cos((j as f64) * 1.7) * self.span_f * 0.3 * age, m::sin((j as f64) * 1.7) * self.span_f * 0.3 * age),
                    self.span_f * (0.6 + age * 0.45),
                    self.span_f * (0.55 + age * 0.4),
                    m::max(0.0, 0.65 - age * 0.18),
                    64,
                );
            }
        }
    }
    pub fn air_burst(&self, mut dc: &Dc, mut p: P, mut age: f64, mut size: f64) {
        let mut burst: f64 = 1.3;

        if age < 0.0 || age > burst {
            return;
        }
        let mut s: f64 = self.span_f * 0.55 * size;

        let mut flash: f64 = 1.0 - Fly::smooth(age / 0.25);

        if flash > 0.01 {
            Soft::draw(dc, &*DUELRAID_HEAT, p, s * 3.4, s * 3.2, flash, 64);
            Soft::draw(dc, &*DUELRAID_FIRE_CORE, p, s * 1.1, s * 1.1, flash, 64);
        }
        let mut frames: Vec<Image> = Art::explosion();

        let mut image: Image = frames[((m::clamp(age / burst, 0.0, 0.999) * ((frames.len() as i32) as f64)) as i32) as usize].clone();

        let mut d: f64 = s * 6.0;

        dc.draw_image(&image, m::r(p.x - d / 2.0, p.y - d / 2.0, d, d));
    }
    pub fn jet(&self, mut dc: &Dc, mut f35: bool, mut t: f64) {
        let mut at: P = self.plane_at(f35, t);

        let mut h: f64 = self.heading(f35, t);

        let mut span: f64 = (if f35 { self.span_f } else { self.span_s });
        let mut u: f64 = (if f35 { self.u_f } else { self.u_s });

        let mut fwd: V = m::v(m::cos(h), m::sin(h));

        let mut n: V = m::v(-fwd.y, fwd.x);

        let mut turn: f64 = m::abs(m::remainder(self.heading(f35, t + 0.1) - self.heading(f35, t - 0.1), 2.0 * m::PI));

        let mut g: f64 = m::clamp(turn * 4.0, 0.15, 1.0) + Fly::smooth((t - self.break_at) / 0.6) * 0.6;

        let mut tip: f64 = span * 0.48;

        {
            let mut sgn: i32 = -1;
            while sgn <= 1 {
                let mut prev: Option<P> = None;

                for i in 0..=18 {
                    let mut ti: f64 = t - (i as f64) * 0.045;

                    let mut p: P = self.plane_at(f35, ti);

                    let mut hi: f64 = self.heading(f35, ti);

                    let mut ni: V = m::v(-m::sin(hi), m::cos(hi));

                    let mut w: P = p + ni * ((sgn as f64) * tip) - m::v(m::cos(hi), m::sin(hi)) * span * 0.3;

                    if let Some(q) = prev
                        && (w - q).len() < span * 0.9
                    {
                        dc.draw_line(&Soft::fade_pen(&*DUELRAID_VAPOR, u * (1.4 + (i as f64) * 0.16), 0.32 * g * (1.0 - (i as f64) / 19.0)), q, w);
                    }
                    prev = Some(w);
                }
                sgn += 2;
            }
        }
        let mut ab: f64 = 0.55 + 0.25 * m::sin(t * 47.0 + (if f35 { 0.0 } else { 1.3 })) + Fly::smooth((t - self.break_at) / 0.5) * 0.5;

        let mut back: f64 = span * (if f35 { 0.6 } else { 0.62 });

        let mut nozzles: Vec<f64> = (if f35 { vec![0.0] } else { vec![-0.1, 0.1] });

        for mut o in nozzles.iter().cloned() {
            let mut c: P = at - fwd * back + n * (o * span);

            dc.push_transform(Mat::turn_at(h * 180.0 / m::PI, c.x, c.y));
            Soft::draw(dc, &*DUELRAID_BURNER, m::p(c.x - span * 0.12 * ab, c.y), span * 0.22 * ab, span * 0.09 * ab, 0.85, 64);
            Soft::draw(dc, &*DUELRAID_BURNER_CORE, c, span * 0.08 * ab, span * 0.045 * ab, 0.95, 64);
            dc.pop();
        }
        if f35 {
            Planes::f35(dc, at, h, u, 0.45, t, 0.0);
        } else {
            Planes::su57(dc, at, h, u, 0.45, t, 0.0);
        }
    }
}

impl Attack for DuelRaid {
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
            if t < s.fire || t > s.impact + DUELRAID_TRAIL_LIFE {
                continue;
            }
            let mut head: f64 = m::min(1.0, (t - s.fire) / (s.impact - s.fire));

            let mut u: f64 = (if s.by_f35 { self.u_f } else { self.u_s });

            let mut prev: P = self.missile_at(s, 0.0);

            for i in 1..=26 {
                let mut k: f64 = head * (i as f64) / 26.0;

                let mut p: P = self.missile_at(s, k);

                let mut age: f64 = t - (s.fire + k * (s.impact - s.fire));

                let mut fade: f64 = 1.0 - m::clamp(age / DUELRAID_TRAIL_LIFE, 0.0, 1.0);

                if fade > 0.02 {
                    dc.draw_line(&Soft::fade_pen(&*DUELRAID_SMOKE, (4.0 + 9.0 * (1.0 - fade)) * u * 1.3, 0.28 * fade * fade), prev, p);
                    dc.draw_line(&Soft::fade_pen(&*DUELRAID_SMOKE, (1.6 + 2.0 * (1.0 - fade)) * u * 1.3, 0.75 * fade * fade), prev, p);
                }
                prev = p;
            }
        }
        for mut f in self.fans.iter().cloned() {
            let mut age: f64 = t - f.start;

            if age < 0.0 || age > 1.8 {
                continue;
            }
            let mut origin: P = self.plane_at(f.of_f35, f.start);

            let mut h: f64 = self.heading(f.of_f35, f.start);

            let mut fwd: V = m::v(m::cos(h), m::sin(h));

            let mut n: V = m::v(-fwd.y, fwd.x);

            let mut span: f64 = (if f.of_f35 { self.span_f } else { self.span_s });

            for k in 0..6 {
                let mut sgn: f64 = (if k % 2 == 0 { 1.0 } else { -1.0 });
                let mut lane: f64 = ((1 + k / 2) as f64);

                let mut a: f64 = m::max(0.0, age - (k as f64) * 0.06);

                fn flare_at_f(mut x: f64, origin: P, fwd: V, n: V, span: f64, sgn: f64, lane: f64) -> P {
                    origin + n * (sgn * span * (0.9 + 0.55 * lane) * (1.0 - m::exp(-x * 2.2))) - fwd * (span * 1.6 * x + span * 0.5 * x * x * lane)
                }
                Planes::flare(
                    dc,
                    flare_at_f(m::max(0.0, a - 0.22), origin, fwd, n, span, sgn, lane),
                    flare_at_f(a, origin, fwd, n, span, sgn, lane),
                    (if f.of_f35 { self.u_f } else { self.u_s }) * 1.3,
                    a,
                    1.8,
                );
            }
        }
        for mut s in self.shots.iter().cloned() {
            if t < s.fire || t >= s.impact {
                continue;
            }
            let mut k: f64 = (t - s.fire) / (s.impact - s.fire);

            let mut p: P = self.missile_at(s, k);

            let mut q: P = self.missile_at(s, m::max(0.0, k - 0.03));

            let mut u: f64 = (if s.by_f35 { self.u_f } else { self.u_s });

            Planes::rocket(dc, q, p, u * 1.3, t);
            Planes::maverick(dc, p, m::atan2(p.y - q.y, p.x - q.x), u * 0.75);
        }
        for mut b in self.bursts.iter().cloned() {
            if t < b.start || t > b.start + 1.1 {
                continue;
            }
            let mut u: f64 = (if b.by_f35 { self.u_f } else { self.u_s });

            for i in 0..9 {
                let mut shot: f64 = b.start + (i as f64) * 0.07;
                let mut age: f64 = t - shot;

                if age < 0.0 || age > 0.42 {
                    continue;
                }
                let mut gun: P = self.plane_at(b.by_f35, shot);

                let mut h: f64 = self.heading(b.by_f35, shot);

                let mut fwd: V = m::v(m::cos(h), m::sin(h));

                let mut at: P = gun + fwd * ((if b.by_f35 { self.span_f } else { self.span_s }) * 0.6 + self.speed * 2.4 * age) + m::v(-fwd.y, fwd.x) * (((i % 3 - 1) as f64) * u * 2.0);

                Planes::tracer(dc, at - fwd * u * 10.0, at, u * 1.2);
            }
            if t < b.start + 0.6 && ((t * 30.0) as i32) % 2 == 0 {
                let mut gun: P = self.plane_at(b.by_f35, t);

                let mut h: f64 = self.heading(b.by_f35, t);

                Soft::draw(
                    dc,
                    &*DUELRAID_MUZZLE,
                    gun + m::v(m::cos(h), m::sin(h)) * (if b.by_f35 { self.span_f } else { self.span_s }) * 0.55,
                    u * 6.0,
                    u * 6.0,
                    0.9,
                    64,
                );
            }
        }
        self.wreck(dc, t);
        let mut f_first: bool = self.f35_ahead(t);

        for mut f in (if f_first { vec![false, true] } else { vec![true, false] }) {
            if !(f && t >= self.kill_at) {
                self.jet(dc, f, t);
            }
        }
        for (mut p, mut at, mut size) in self.air_bursts.iter().cloned() {
            self.air_burst(dc, p, t - at, size);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct DuelRaidShot {
    pub by_f35: bool,
    pub fire: f64,
    pub impact: f64,
    pub to: P,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct DuelRaidBurst {
    pub by_f35: bool,
    pub start: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct DuelRaidFan {
    pub of_f35: bool,
    pub start: f64,
}
