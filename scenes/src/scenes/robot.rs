use super::*;

pub const ROBOT_CART_RATE: f64 = 120.0;
pub static ROBOT_REST: LazyLock<RobotArm> = LazyLock::new(|| RobotArm { yaw: 0.0, reach: 0.42, height: 0.85 });
#[derive(Clone, Default)]
pub struct Robot {
    pub steps: Vec<RobotStep>,
    pub r: f64,
    pub start: f64,
    pub trailer: bool,
    pub screens: Vec<R>,
    pub primary: R,
    pub cart: Vec<(P, f64)>,
    pub end: f64,
    pub curves: HashMap<i32, (P, P)>,
}

impl Robot {
    pub fn drives(&self) -> i32 {
        self.steps
            .count_(|s: RobotStep| (s.kind == RobotKind::Drive || s.kind == RobotKind::Carry) && (s.base_b - s.base_a).len() > 1.0)
    }
    pub fn steering_degrees(&self) -> f64 {
        let mut sum: f64 = 0.0;
        let mut last: f64 = f64::NAN;

        {
            let mut t: f64 = self.start;
            while t < self.end {
                let mut h: f64 = self.body_at(t).1;

                if !(last).is_nan() {
                    sum += m::abs(Robot::wrap(h - last));
                }
                last = h;
                t += 0.05;
            }
        }
        return sum * 180.0 / m::PI;
    }
    pub fn new(
        mut icons: &[IconInfo],
        mut pick_of: &dyn Fn(&str) -> P,
        mut home: &HashMap<String, P>,
        mut from_cart: bool,
        mut robot_start: f64,
        mut size: f64,
        mut screens: &[R],
        mut primary: R,
        mut order: &[String],
    ) -> Self {
        let mut this = Self::default();
        this.r = size;
        this.start = robot_start;
        this.trailer = from_cart;
        this.screens = screens.to_vec();
        this.primary = primary;
        let mut base_point: P = m::p(primary.x - this.r * 2.6, primary.bottom() - this.r * 1.6);

        let mut head: f64 = 0.0;

        let mut arm_pose: RobotArm = (*ROBOT_REST);

        let mut t: f64 = robot_start;

        let mut ids: Vec<String> = order.to_vec();

        let mut pace: f64 = m::clamp(18.0 / (m::max(1, (ids.len() as i32)) as f64), 0.62, 1.2);

        let mut arm: f64 = m::max(1.0, pace) * 1.35;

        for n in 0..(ids.len() as i32) {
            let mut id: String = ids[(n) as usize].clone();

            let mut drop: P = home[id.as_str()];

            let mut following: Option<P> = (if n + 1 < (ids.len() as i32) {
                (if from_cart {
                    Some(home[ids[(n + 1) as usize].as_str()])
                } else {
                    Some(pick_of(&ids[(n + 1) as usize]))
                })
            } else {
                None
            });

            if from_cart {
                let mut stand: P = (if this.in_reach(drop, base_point) {
                    base_point
                } else {
                    this.stand(drop, base_point, head, following)
                });

                this.drive(&mut t, &mut base_point, &mut head, &mut arm_pose, stand, pace);
                this.steps.push(RobotStep {
                    kind: RobotKind::Reach,
                    from: t,
                    to: {
                        t += 0.85 * arm;
                        t
                    },
                    base_a: stand,
                    base_b: stand,
                    head_a: head,
                    head_b: head,
                    arm_a: arm_pose,
                    arm_b: Default::default(),
                    icon: Some(id.clone()),
                    drop: drop,
                });
                this.steps.push(RobotStep {
                    kind: RobotKind::Grip,
                    from: t,
                    to: {
                        t += 0.24 * arm;
                        t
                    },
                    base_a: stand,
                    base_b: stand,
                    head_a: head,
                    head_b: head,
                    arm_a: Default::default(),
                    arm_b: Default::default(),
                    icon: Some(id.clone()),
                    drop: drop,
                });
                let mut place: RobotArm = this.aim(stand, head, drop, 0.0);

                this.steps.push(RobotStep {
                    kind: RobotKind::Swing,
                    from: t,
                    to: {
                        t += 0.85 * arm;
                        t
                    },
                    base_a: stand,
                    base_b: stand,
                    head_a: head,
                    head_b: head,
                    arm_a: Default::default(),
                    arm_b: place,
                    icon: Some(id.clone()),
                    drop: drop,
                });
                this.steps.push(RobotStep {
                    kind: RobotKind::Release,
                    from: t,
                    to: {
                        t += 0.34 * arm;
                        t
                    },
                    base_a: stand,
                    base_b: stand,
                    head_a: head,
                    head_b: head,
                    arm_a: place,
                    arm_b: place,
                    icon: Some(id.clone()),
                    drop: drop,
                });
                arm_pose = place;
            } else {
                let mut pick: P = pick_of(&id);

                let mut stand: P = (if this.in_reach(pick, base_point) { base_point } else { this.stand(pick, base_point, head, None) });

                this.drive(&mut t, &mut base_point, &mut head, &mut arm_pose, stand, pace);
                let mut grab: RobotArm = this.aim(stand, head, pick, 0.0);

                this.steps.push(RobotStep {
                    kind: RobotKind::Reach,
                    from: t,
                    to: {
                        t += 0.85 * arm;
                        t
                    },
                    base_a: stand,
                    base_b: stand,
                    head_a: head,
                    head_b: head,
                    arm_a: arm_pose,
                    arm_b: grab,
                    icon: Some(id.clone()),
                    drop: pick,
                });
                this.steps.push(RobotStep {
                    kind: RobotKind::Grip,
                    from: t,
                    to: {
                        t += 0.26 * arm;
                        t
                    },
                    base_a: stand,
                    base_b: stand,
                    head_a: head,
                    head_b: head,
                    arm_a: grab,
                    arm_b: grab,
                    icon: Some(id.clone()),
                    drop: pick,
                });
                let mut hold: RobotArm = RobotArm { yaw: 0.0, reach: 0.75, height: 0.8 };

                this.steps.push(RobotStep {
                    kind: RobotKind::Lift,
                    from: t,
                    to: {
                        t += 0.5 * arm;
                        t
                    },
                    base_a: stand,
                    base_b: stand,
                    head_a: head,
                    head_b: head,
                    arm_a: grab,
                    arm_b: hold,
                    icon: Some(id.clone()),
                    drop: pick,
                });
                let mut stand_drop: P = (if this.in_reach(drop, stand) { stand } else { this.stand(drop, stand, head, None) });

                let (mut c1, mut c2, mut turn) = this.curve(stand, head, stand_drop);
                let mut carry: f64 = m::clamp(Robot::curve_length(stand, c1, c2, stand_drop) / (this.r * 1.9), 0.9, 4.2) * pace;

                this.steps.push(RobotStep {
                    kind: RobotKind::Carry,
                    from: t,
                    to: {
                        t += carry;
                        t
                    },
                    base_a: stand,
                    base_b: stand_drop,
                    head_a: head,
                    head_b: turn,
                    arm_a: hold,
                    arm_b: hold,
                    icon: Some(id.clone()),
                    drop: pick,
                });
                this.curves.insert((this.steps.len() as i32) - 1, (c1, c2));
                head = turn;
                let mut place: RobotArm = this.aim(stand_drop, head, drop, 0.0);

                this.steps.push(RobotStep {
                    kind: RobotKind::Swing,
                    from: t,
                    to: {
                        t += 0.75 * arm;
                        t
                    },
                    base_a: stand_drop,
                    base_b: stand_drop,
                    head_a: head,
                    head_b: head,
                    arm_a: hold,
                    arm_b: place,
                    icon: Some(id.clone()),
                    drop: drop,
                });
                this.steps.push(RobotStep {
                    kind: RobotKind::Release,
                    from: t,
                    to: {
                        t += 0.36 * arm;
                        t
                    },
                    base_a: stand_drop,
                    base_b: stand_drop,
                    head_a: head,
                    head_b: head,
                    arm_a: place,
                    arm_b: place,
                    icon: Some(id.clone()),
                    drop: drop,
                });
                arm_pose = place;
                base_point = stand_drop;
            }
        }
        let mut screen: R = this.screen_of(base_point);

        let mut exit: P = m::p(
            (if base_point.x < screen.x + screen.w / 2.0 {
                screen.x - this.r * 3.5
            } else {
                screen.right() + this.r * 3.5
            }),
            base_point.y,
        );

        this.drive(&mut t, &mut base_point, &mut head, &mut arm_pose, exit, pace);
        this.end = t + 0.1;
        this.simulate();
        for i in 0..(this.steps.len() as i32) {
            let mut s: RobotStep = this.steps[(i) as usize].clone();

            if s.kind == RobotKind::Reach && from_cart {
                let mut cargo: P = this.cart_at(s.to).0;

                let mut into: RobotArm = this.aim(s.base_a, s.head_a, cargo, 0.45);

                this.steps[(i) as usize] = {
                    let mut w_ = s.clone();
                    w_.arm_b = into;
                    w_
                };
                this.steps[(i + 1) as usize] = {
                    let mut w_ = this.steps[(i + 1) as usize].clone();
                    w_.arm_a = into;
                    w_.arm_b = into;
                    w_
                };
                this.steps[(i + 2) as usize] = {
                    let mut w_ = this.steps[(i + 2) as usize].clone();
                    w_.arm_a = into;
                    w_
                };
            }
        }
        this
    }
    pub fn drive(&mut self, t: &mut f64, from: &mut P, head: &mut f64, arm: &mut RobotArm, mut to: P, mut pace: f64) {
        let mut dist: f64 = (to - (*from)).len();

        if dist < 1.0 {
            return;
        }
        let (mut c1, mut c2, mut end_head) = self.curve((*from), (*head), to);
        let mut length: f64 = (if dist < 1.0 { 0.0 } else { Robot::curve_length((*from), c1, c2, to) });

        let mut drive: f64 = (if dist < 1.0 { 0.0 } else { m::clamp(length / (self.r * 2.1), 0.7, 4.5) * pace });

        self.steps.push(RobotStep {
            kind: RobotKind::Drive,
            from: (*t),
            to: {
                (*t) += drive;
                (*t)
            },
            base_a: (*from),
            base_b: to,
            head_a: (*head),
            head_b: end_head,
            arm_a: (*arm),
            arm_b: (*ROBOT_REST),
            icon: None,
            drop: Default::default(),
        });
        self.curves.insert((self.steps.len() as i32) - 1, (c1, c2));
        (*from) = to;
        (*head) = end_head;
        (*arm) = (*ROBOT_REST);
    }
    pub fn curve(&self, mut from: P, mut head: f64, mut to: P) -> (P, P, f64) {
        let mut dist: f64 = (to - from).len();

        if dist < self.r * 0.3 {
            return (from, to, head);
        }
        let mut k: f64 = m::clamp(dist * 0.45, self.r * 0.6, self.r * 2.4);

        let mut change: f64 = m::abs(Robot::wrap(m::atan2(to.y - from.y, to.x - from.x) - head));

        let mut c1: P = from + m::v(m::cos(head), m::sin(head)) * k * m::max(0.2, m::cos(change / 2.0));

        let mut end: V = to - c1;

        end = end.norm();
        let mut c2: P = to - end * k * 0.6;

        return (c1, c2, m::atan2(end.y, end.x));
    }
    pub fn curve_length(mut a: P, mut b: P, mut c: P, mut d: P) -> f64 {
        let mut total: f64 = 0.0;

        let mut last: P = a;

        for i in 1..=16 {
            let mut p: P = Robot::bezier(a, b, c, d, (i as f64) / 16.0);

            total += (p - last).len();
            last = p;
        }
        return total;
    }
    pub fn bezier(mut a: P, mut b: P, mut c: P, mut d: P, mut t: f64) -> P {
        let mut w: f64 = 1.0 - t;

        return m::p(
            w * w * w * a.x + 3.0 * w * w * t * b.x + 3.0 * w * t * t * c.x + t * t * t * d.x,
            w * w * w * a.y + 3.0 * w * w * t * b.y + 3.0 * w * t * t * c.y + t * t * t * d.y,
        );
    }
    pub fn heading(mut from: P, mut to: P, mut current: f64) -> f64 {
        (if (to - from).len() < 1.0 { current } else { m::atan2(to.y - from.y, to.x - from.x) })
    }
    pub fn in_reach(&self, mut target: P, mut base_point: P) -> bool {
        let mut d: f64 = (target - base_point).len();

        return d >= self.r * 0.5 && d <= self.r * 1.55 && self.screen_of(target).contains(base_point);
    }
    pub fn stand(&self, mut target: P, mut coming_from: P, mut heading: f64, mut following: Option<P>) -> P {
        let mut screen: R = self.screen_of(target);

        let mut come: V = coming_from - target;

        if come.len2() > 1.0 {
            come = come.norm();
        }
        let mut best: P = target;

        let mut best_score: f64 = f64::MIN;

        for k in 0..16 {
            let mut a: f64 = (k as f64) * m::PI / 8.0;

            let mut dir: V = m::v(m::cos(a), m::sin(a));

            let mut p: P = target + dir * (self.r * 1.1);

            let mut room: f64 = m::min(m::min(p.x - screen.x, screen.right() - p.x), m::min(p.y - screen.y, screen.bottom() - p.y));

            let mut path: V = p - coming_from;

            let mut turn: f64 = (if path.len2() > 1.0 {
                m::abs(Robot::wrap(m::atan2(path.y, path.x) - heading)) / m::PI
            } else {
                0.0
            });

            let mut score: f64 = m::min(room, self.r * 2.4) / self.r + 0.5 * (dir).dot(come) - 1.1 * turn - 0.12 * path.len() / self.r
                + (if let Some(next) = following
                    && self.in_reach(next, p)
                {
                    1.6
                } else {
                    0.0
                });

            if score > best_score {
                best_score = score;
                best = p;
            }
        }
        let mut m: f64 = self.r * 0.7;

        return m::p(m::clamp(best.x, screen.x + m, screen.right() - m), m::clamp(best.y, screen.y + m, screen.bottom() - m));
    }
    pub fn aim(&self, mut base_point: P, mut head: f64, mut world: P, mut height: f64) -> RobotArm {
        let mut d: V = world - base_point;

        return RobotArm {
            yaw: Robot::wrap(m::atan2(d.y, d.x) - head),
            reach: m::clamp(d.len() / self.r, 0.35, 1.6),
            height: height,
        };
    }
    pub fn step_at(&self, mut t: f64) -> Option<RobotStep> {
        let mut last: Option<RobotStep> = None;

        for mut s in self.steps.iter().cloned() {
            if t < s.from {
                break;
            }
            last = Some(s.clone());
            if t < s.to {
                return Some(s.clone());
            }
        }
        return last.clone();
    }
    pub fn index_of(&self, mut s: &RobotStep) -> i32 {
        self.steps.index_of_(s.clone())
    }
    pub fn body_at(&self, mut t: f64) -> (P, f64) {
        let mut s: Option<RobotStep> = self.step_at(t);

        if s.is_none() {
            return ((if (self.steps.len() as i32) > 0 { self.steps[0].base_a } else { Default::default() }), 0.0);
        }
        let mut k: f64 = m::clamp((t - s.as_ref().unwrap().from) / m::max(1e-6, s.as_ref().unwrap().to - s.as_ref().unwrap().from), 0.0, 1.0);

        if (s.as_ref().unwrap().kind == RobotKind::Drive || s.as_ref().unwrap().kind == RobotKind::Carry)
            && let Some(mut c) = self.curves.get(&self.index_of(&s.as_ref().unwrap())).cloned()
        {
            let mut q: f64 = Robot::drive5(k);

            let mut pos: P = Robot::bezier(s.as_ref().unwrap().base_a, c.0, c.1, s.as_ref().unwrap().base_b, q);

            let mut ahead: V = Robot::bezier(s.as_ref().unwrap().base_a, c.0, c.1, s.as_ref().unwrap().base_b, m::min(1.0, q + 0.01))
                - Robot::bezier(s.as_ref().unwrap().base_a, c.0, c.1, s.as_ref().unwrap().base_b, m::max(0.0, q - 0.01));

            let mut heading: f64 = (if ahead.len2() > 1e-4 {
                m::atan2(ahead.y, ahead.x)
            } else {
                s.as_ref().unwrap().head_a + Robot::wrap(s.as_ref().unwrap().head_b - s.as_ref().unwrap().head_a) * q
            });

            return (pos, heading);
        }
        return (s.as_ref().unwrap().base_a, s.as_ref().unwrap().head_a);
    }
    pub fn arm_at(&self, mut t: f64) -> RobotArm {
        let mut s: Option<RobotStep> = self.step_at(t);

        if s.is_none() {
            return (*ROBOT_REST);
        }
        let mut k: f64 = m::clamp((t - s.as_ref().unwrap().from) / m::max(1e-6, s.as_ref().unwrap().to - s.as_ref().unwrap().from), 0.0, 1.0);

        if s.as_ref().unwrap().kind == RobotKind::Drive {
            let mut span: f64 = s.as_ref().unwrap().to - s.as_ref().unwrap().from;
            let mut back: f64 = m::min(span, m::max(1.0, span * 0.6));

            k = m::clamp((t - s.as_ref().unwrap().from) / m::max(1e-6, back), 0.0, 1.0);
        }
        let mut yaw_k: f64 = Robot::drive5(k);
        let mut reach_k: f64 = Robot::drive5(m::clamp((k - 0.08) / 0.92, 0.0, 1.0));

        let mut height: f64 = s.as_ref().unwrap().arm_a.height + (s.as_ref().unwrap().arm_b.height - s.as_ref().unwrap().arm_a.height) * Robot::drive5(k);

        if s.as_ref().unwrap().kind == RobotKind::Swing {
            height += 0.75 * m::sin(m::PI * k);
        }
        if s.as_ref().unwrap().kind == RobotKind::Reach {
            height += 0.35 * m::sin(m::PI * k);
        }
        return RobotArm {
            yaw: s.as_ref().unwrap().arm_a.yaw + Robot::wrap(s.as_ref().unwrap().arm_b.yaw - s.as_ref().unwrap().arm_a.yaw) * yaw_k,
            reach: s.as_ref().unwrap().arm_a.reach + (s.as_ref().unwrap().arm_b.reach - s.as_ref().unwrap().arm_a.reach) * reach_k,
            height: m::clamp(height, 0.0, 1.3),
        };
    }
    pub fn largest_arm_step(&self) -> (f64, f64) {
        let mut yaw: f64 = 0.0;
        let mut reach: f64 = 0.0;

        let mut last: RobotArm = self.arm_at(self.start);

        {
            let mut t: f64 = self.start + 1.0 / 60.0;
            while t < self.end {
                let mut a: RobotArm = self.arm_at(t);

                yaw = m::max(yaw, m::abs(Robot::wrap(a.yaw - last.yaw)) * 180.0 / m::PI);
                reach = m::max(reach, m::abs(a.reach - last.reach));
                last = a;
                t += 1.0 / 60.0;
            }
        }
        return (yaw, reach);
    }
    pub fn jaw_at(&self, mut t: f64) -> f64 {
        let mut s: Option<RobotStep> = self.step_at(t);

        if s.is_none() || t >= s.as_ref().unwrap().to {
            return 0.4;
        }
        let mut k: f64 = (t - s.as_ref().unwrap().from) / (s.as_ref().unwrap().to - s.as_ref().unwrap().from);

        return (match s.as_ref().unwrap().kind {
            RobotKind::Reach => 0.4 + 0.6 * m::min(1.0, k * 1.6),
            RobotKind::Grip => 1.0 - k,
            RobotKind::Lift | RobotKind::Carry | RobotKind::Swing => 0.0,
            RobotKind::Release => m::min(1.0, k * 2.5),
            _ => 0.4,
        });
    }
    pub fn tip(&self, mut t: f64) -> P {
        let (mut b, mut h) = self.body_at(t);
        let mut a: RobotArm = self.arm_at(t);

        return b + m::v(m::cos(h + a.yaw), m::sin(h + a.yaw)) * a.reach * self.r;
    }
    pub fn hitch_of(&self, mut b: P, mut head: f64) -> P {
        b - m::v(m::cos(head), m::sin(head)) * (self.r * 0.46)
    }
    pub fn bar(&self) -> f64 {
        self.r * 0.5
    }
    pub fn simulate(&mut self) {
        let (mut b0, mut h0) = self.body_at(self.start);
        let mut hitch: P = self.hitch_of(b0, h0);

        let mut center: P = hitch - m::v(m::cos(h0), m::sin(h0)) * self.bar();

        {
            let mut t: f64 = self.start;
            while t <= self.end + 0.05 {
                let (mut b, mut h) = self.body_at(t);
                hitch = self.hitch_of(b, h);
                let mut d: V = center - hitch;

                if d.len2() < 1e-6 {
                    d = -m::v(m::cos(h), m::sin(h));
                }
                d = d.norm();
                center = hitch + d * self.bar();
                self.cart.push((center, m::atan2(-d.y, -d.x)));
                t += 1.0 / ROBOT_CART_RATE;
            }
        }
    }
    pub fn cart_at(&self, mut t: f64) -> (P, f64) {
        if (self.cart.len() as i32) == 0 {
            return (Default::default(), 0.0);
        }
        let mut f: f64 = m::clamp((t - self.start) * ROBOT_CART_RATE, 0.0, (((self.cart.len() as i32) - 1) as f64));

        let mut i: i32 = ((f) as i32);

        let mut j: i32 = m::min((self.cart.len() as i32) - 1, i + 1);

        let mut k: f64 = f - (i as f64);

        let mut a: (P, f64) = self.cart[(i) as usize];

        let mut b: (P, f64) = self.cart[(j) as usize];

        return (a.0 + (b.0 - a.0) * k, a.1 + Robot::wrap(b.1 - a.1) * k);
    }
    pub fn draw_portrait(&self, mut dc: &Dc, mut b: P, mut head: f64, mut yaw: f64, mut reach: f64, mut height: f64, mut cart_angle: f64) {
        let mut u: f64 = self.r / 100.0;

        let mut hitch: P = self.hitch_of(b, head);

        let mut cart_dir: V = m::v(m::cos(head + cart_angle), m::sin(head + cart_angle));

        Art::top_trailer(dc, hitch - cart_dir * self.bar(), head + cart_angle, hitch, u);
        Art::top_base(dc, b, head, 0.0, u);
        let mut rr: f64 = reach * 100.0;
        let mut z: f64 = height * 50.0;

        let mut hs: f64 = 55.0;
        let mut l1: f64 = 85.0;
        let mut l2: f64 = 85.0;

        let mut dz: f64 = z - hs;
        let mut dist: f64 = m::clamp(m::sqrt(rr * rr + dz * dz), 1.0, l1 + l2 - 0.5);

        let mut a: f64 = m::atan2(dz, rr);
        let mut c2: f64 = m::acos(m::clamp((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist), -1.0, 1.0));

        Art::top_arm(dc, b, head + yaw, m::cos(a + c2) * l1, hs + m::sin(a + c2) * l1, rr, z, 0.6, u);
    }
    pub fn screen_of(&self, mut p: P) -> R {
        for mut s in self.screens.iter().cloned() {
            if s.contains(p) {
                return s;
            }
        }
        return self.primary;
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
    pub fn smooth(mut v: f64) -> f64 {
        v = m::clamp(v, 0.0, 1.0);
        return v * v * (3.0 - 2.0 * v);
    }
    pub fn drive5(mut k: f64) -> f64 {
        k = m::clamp(k, 0.0, 1.0);
        return k * k * k * (k * (6.0 * k - 15.0) + 10.0);
    }
    pub fn overshoot(mut k: f64) -> f64 {
        k = m::clamp(k, 0.0, 1.0);
        let mut e: f64 = k * k * (3.0 - 2.0 * k);

        return e + 0.05 * m::sin(m::PI * k) * m::max(0.0, k - 0.5) * 2.0;
    }
}

impl Helper for Robot {
    fn end(&self) -> f64 {
        self.end
    }
    fn carried(&self) -> i32 {
        self.steps.count_(|s: RobotStep| s.kind == RobotKind::Release)
    }
    fn icon_at(&self, mut id: &str, mut t: f64) -> (bool, Option<P>) {
        for mut s in self.steps.iter().cloned() {
            if s.icon.clone().unwrap_or_else(|| "".to_string()).as_str() != id {
                continue;
            }
            if t < s.from {
                return (false, None);
            }
            match s.kind {
                RobotKind::Reach if self.trailer => {
                    if t < s.to {
                        return (true, None);
                    }
                }
                RobotKind::Grip if self.trailer => {
                    if t < s.to {
                        return (true, (if t - s.from > (s.to - s.from) * 0.5 { Some(self.tip(t)) } else { None }));
                    }
                }
                RobotKind::Grip | RobotKind::Lift | RobotKind::Carry | RobotKind::Swing => {
                    if t < s.to {
                        return (true, Some(self.tip(t)));
                    }
                }
                RobotKind::Release => {
                    return (true, Some(s.drop));
                }
                _ => {}
            }
        }
        return (false, None);
    }
    fn draw(&self, mut dc: &Dc, mut t: f64) {
        if t < self.start - 0.01 || t > self.end {
            return;
        }
        let (mut b, mut h) = self.body_at(t);
        let mut arm: RobotArm = self.arm_at(t);

        let mut u: f64 = self.r / 100.0;

        let mut travel: f64 = (t - self.start) * 3.0;

        if self.trailer {
            let (mut c, mut ch) = self.cart_at(t);
            Art::top_trailer(dc, c, ch, self.hitch_of(b, h), u);
        }
        Art::top_base(dc, b, h, travel, u);
        let mut reach: f64 = arm.reach * 100.0;
        let mut z: f64 = arm.height * 50.0;

        let mut hs: f64 = 55.0;
        let mut l1: f64 = 85.0;
        let mut l2: f64 = 85.0;

        let mut dz: f64 = z - hs;
        let mut dist: f64 = m::clamp(m::sqrt(reach * reach + dz * dz), m::abs(l1 - l2) + 1.0, l1 + l2 - 0.5);

        let mut a: f64 = m::atan2(dz, reach);
        let mut c2: f64 = m::acos(m::clamp((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist), -1.0, 1.0));

        let mut e: f64 = m::cos(a + c2) * l1;
        let mut ez: f64 = hs + m::sin(a + c2) * l1;

        Art::top_arm(dc, b, h + arm.yaw, e, ez, reach, z, self.jaw_at(t), u);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum RobotKind {
    #[default]
    Drive,
    Reach,
    Grip,
    Swing,
    Release,
    Lift,
    Carry,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RobotArm {
    pub yaw: f64,
    pub reach: f64,
    pub height: f64,
}

#[derive(Clone, PartialEq, Default)]
pub struct RobotStep {
    pub kind: RobotKind,
    pub from: f64,
    pub to: f64,
    pub base_a: P,
    pub base_b: P,
    pub head_a: f64,
    pub head_b: f64,
    pub arm_a: RobotArm,
    pub arm_b: RobotArm,
    pub icon: Option<String>,
    pub drop: P,
}
