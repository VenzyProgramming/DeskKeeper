use super::*;

pub const SCENE_ASCENT_END: f64 = 1.6;
pub const SCENE_LINGER: f64 = 1.0;
pub const SCENE_RETURN_START: f64 = 3.3;
pub const SCENE_TURN: f64 = 4.6;
pub const SCENE_PANELS_OPEN: f64 = 4.35;
pub const SCENE_FIRST_RELEASE: f64 = 4.62;
pub const SCENE_RELEASE_SPAN: f64 = 0.24;
pub const SCENE_IMPACT: f64 = 6.1;
pub const SCENE_BURST_TIME: f64 = 1.2;
pub const SCENE_BURN_TIME: f64 = 0.8;
pub const SCENE_HIDE_AFTER: f64 = 0.09;
pub const SCENE_PAUSE_SAMPLE: f64 = (SCENE_ASCENT_END + SCENE_LINGER + SCENE_RETURN_START) / 2.0;
pub const SCENE_NUKE_BURST: f64 = NUKECLOUD_LENGTH;
pub const SCENE_NUKE_LAUNCH: f64 = 2.6;
pub const SCENE_SETTLE: f64 = 0.8;
pub static SCENE_CREAM: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#FFF4DC"));
pub static SCENE_AMBER: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#FFB056"));
pub static SCENE_EMBER: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#FF6A1F"));
pub static SCENE_FLARE: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#FFD58A"));
pub static SCENE_CHAR: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#1C1916"));
pub static SCENE_CHAR_EDGE: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#3A2A1E"));
pub static SCENE_ASH_GREY: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#8F8780"));
pub static SCENE_SMOKE_FILL: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#B7AFA8"));
pub static SCENE_HEAT_GLOW: LazyLock<Brush> = LazyLock::new(|| Scene::glow("#70FF8A2E"));
pub static SCENE_CORE_GLOW: LazyLock<Brush> = LazyLock::new(|| Scene::glow("#F0FFF4DC"));
pub static SCENE_WAVE_BAND: LazyLock<Brush> = LazyLock::new(|| Scene::band());
pub static SCENE_NUKE_WHITE: LazyLock<Brush> = LazyLock::new(|| Scene::solid("#FFF8EE"));
pub static SCENE_DUST_BAND: LazyLock<Brush> = LazyLock::new(|| Scene::dust());
#[derive(Clone, Default)]
pub struct Scene {
    pub icons: Vec<IconInfo>,
    pub start: HashMap<String, P>,
    pub home: HashMap<String, P>,
    pub burn_at: HashMap<String, f64>,
    pub screens: Vec<R>,
    pub stage: R,
    pub jericho: bool,
    pub nuke: bool,
    pub all: R,
    pub cloud: Option<NukeCloud>,
    pub bomber: Option<Rc<dyn Attack>>,
    pub raid: Vec<(P, f64, f64)>,
    pub raid_size: Vec<f64>,
    pub icon_size: f64,
    pub length: f64,
    pub u: f64,
    pub r: f64,
    pub wave_speed: f64,
    pub final_flash: P,
    pub motes: Vec<SceneMote>,
    pub robot: Option<Rc<dyn Helper>>,
    pub main_trail: Vec<Pen>,
    pub mote_trail: Vec<Pen>,
    pub robot_start: f64,
    pub duration: f64,
    pub images: HashMap<String, Image>,
    pub carried_size: f64,
}

impl Scene {
    pub fn body_length(&self) -> f64 {
        self.length
    }
    pub fn robot_size(&self) -> f64 {
        self.r
    }
    pub fn flash_centers(&self) -> Vec<P> {
        (if self.bomber.is_some() {
            self.raid.select(|b: (P, f64, f64)| b.0)
        } else {
            self.motes.select(|m: SceneMote| m.end).append_(self.final_flash)
        })
    }
    pub fn has_bomber(&self) -> bool {
        self.bomber.is_some()
    }
    pub fn raid(&self) -> Vec<(P, f64, f64)> {
        self.raid.clone()
    }
    pub fn attack(&self) -> Option<Rc<dyn Attack>> {
        self.bomber.clone()
    }
    pub fn nuke(&self) -> bool {
        self.nuke
    }
    pub fn burst(&self) -> f64 {
        (if self.nuke { SCENE_NUKE_BURST } else { SCENE_BURST_TIME })
    }
    pub fn homes(&self) -> HashMap<String, P> {
        self.home.clone()
    }
    pub fn carried_count(&self) -> i32 {
        self.robot.as_ref().unwrap().carried()
    }
    pub fn robot_start(&self) -> f64 {
        self.robot_start
    }
    pub fn new(
        mut icons: &[IconInfo],
        mut targets: &HashMap<String, P>,
        mut icon_size: f64,
        mut screens: &[R],
        mut primary: R,
        mut with_jericho: bool,
        mut robot_size: f64,
        mut nuclear: bool,
        mut tu160: bool,
        mut attack: Option<&str>,
    ) -> Self {
        let mut this = Self::default();
        this.burn_at = HashMap::new();
        if !with_jericho || nuclear {
            attack = None;
        }
        this.icons = icons.to_vec();
        this.screens = (if (screens.len() as i32) > 0 { screens.to_vec() } else { vec![primary] });
        this.stage = primary;
        this.jericho = with_jericho;
        this.nuke = with_jericho && nuclear;
        this.all = this.screens.aggregate_(|a_: R, b_: R| a_.union(b_));
        this.icon_size = m::clamp(icon_size, 16.0, 160.0);
        this.length = this.icon_size * 3.0;
        this.u = this.length / 100.0;
        this.r = robot_size;
        this.main_trail = Scene::trail_pens(3.4 * this.u, 0.55);
        this.mote_trail = Scene::trail_pens(m::max(1.4, 1.1 * this.u), 0.45);
        this.start = icons.to_dict(|i: IconInfo| i.id.clone(), |i: IconInfo| i.center);
        this.home = icons.to_dict(|i: IconInfo| i.id.clone(), |i: IconInfo| targets.get(&i.id).cloned().unwrap_or(i.center));
        let mut random: Random = Random::new(376);

        let mut points: Vec<P> = this.spread_targets(&random);

        this.final_flash = (if this.nuke { m::p(primary.x + primary.w / 2.0, primary.y + primary.h * 0.52) } else { points[0] });
        this.motes = vec![Default::default(); (if this.nuke || attack.is_some() { 0 } else { 18 }) as usize];
        for index in 0..(this.motes.len() as i32) {
            let mut end: P = points[(index + 1) as usize];

            let mut release: f64 = SCENE_FIRST_RELEASE + (((index * 7) % (this.motes.len() as i32)) as f64) * (SCENE_RELEASE_SPAN / ((this.motes.len() as i32) as f64));

            let mut forward: V = this.carrier_heading(release);

            let mut across: V = m::v(-forward.y, forward.x);

            let mut side: f64 = (if index % 2 == 0 { 1.0 } else { -1.0 });

            let mut from: P = this.carrier_at(release) + forward * (2.0 * this.u) + across * (4.0 * side * this.u);

            let mut distance: f64 = (end - from).len();

            let mut carrier_v: V = (this.carrier_at(release + 0.01) - this.carrier_at(release - 0.01)) / 0.02;

            let mut v0: V = carrier_v * 0.9 + across * (side * carrier_v.len() * (0.45 + 0.3 * random.next_f64()));

            let mut flight: f64 = SCENE_IMPACT - release;

            let mut aim: V = end - from;

            aim = aim.norm();
            let mut dive: V = aim * 0.75 + m::v(0.0, 0.45);

            dive = dive.norm();
            let mut v1: V = dive * (distance / flight * 1.35);

            this.motes[(index) as usize] = SceneMote {
                start: from,
                v0: v0,
                end: end,
                v1: v1,
                release: release,
                seed: random.next_f64(),
            };
        }
        let mut diagonal: f64 = m::sqrt(primary.w * primary.w + primary.h * primary.h);

        this.wave_speed = (if this.nuke {
            m::sqrt(this.all.w * this.all.w + this.all.h * this.all.h) / 1.5
        } else {
            diagonal / 1.1
        });
        if this.nuke {
            let mut reach: f64 = vec![this.all.corner(), this.all.top_right(), this.all.bottom_left(), this.all.bottom_right()].max_by(|c: P| (c - this.final_flash).len()) * 1.03;

            this.cloud = Some(NukeCloud::new(this.final_flash, primary.h, reach, 11));
        }
        let mut on_primary: Vec<P> = icons.where_(|i: IconInfo| primary.contains(i.center)).select(|i: IconInfo| i.center);

        if attack.is_some()
            && let Some(strike) = Attacks::create(attack, primary, &points, &on_primary, this.icon_size, Some(&this.screens), Some(&icons.select(|i: IconInfo| i.center))).clone()
        {
            this.bomber = Some(strike.clone());
            for (mut p, mut when) in strike.blasts() {
                this.raid.push((p, when, random.next_f64()));
            }
            {
                let v_ = strike.blast_sizes().unwrap_or_else(|| vec![1.0; (this.raid.len() as i32) as usize]);
                this.raid_size.extend(v_)
            };
            let mut reach: f64 = strike.reach();

            for mut icon in icons.iter().cloned() {
                let mut direct: Vec<(P, f64)> = (if (reach).is_finite() {
                    this.raid
                        .where_(|b: (P, f64, f64)| (b.0 - icon.center).len() <= reach)
                        .select(|b: (P, f64, f64)| (b.0, b.1 + (b.0 - icon.center).len() / (icon_size * 14.0)))
                } else {
                    Vec::new()
                });

                this.burn_at.insert(
                    icon.id.clone(),
                    (if (this.raid.len() as i32) == 0 {
                        SCENE_IMPACT
                    } else {
                        (if !strike.explodes() {
                            this.raid.order_by(|b: (P, f64, f64)| (b.0 - icon.center).len2()).first_().1 + 0.02
                        } else {
                            (if (direct.len() as i32) > 0 {
                                direct.min_by(|b: (P, f64)| b.1) + 0.03 * random.next_f64()
                            } else {
                                this.raid.min_by(|b: (P, f64, f64)| b.1 + m::min(0.85, (b.0 - icon.center).len() / this.wave_speed)) + 0.04 * random.next_f64()
                            })
                        })
                    }),
                );
            }
        } else if this.jericho {
            for mut icon in icons.iter().cloned() {
                let mut near: f64 = this.flash_centers().min_by(|p: P| (p - icon.center).len());

                this.burn_at.insert(
                    icon.id.clone(),
                    SCENE_IMPACT
                        + (if this.cloud.is_some() {
                            0.05 + this.cloud.as_ref().unwrap().shock_arrival(near)
                        } else {
                            m::min(0.85, near / this.wave_speed)
                        })
                        + 0.04 * random.next_f64(),
                );
            }
        }
        this.robot_start = (if this.jericho {
            m::max(
                (if (this.burn_at.len() as i32) > 0 { this.burn_at.values_().max_() } else { SCENE_IMPACT }) + SCENE_BURN_TIME + 0.25,
                (if this.nuke {
                    SCENE_IMPACT + 3.9
                } else {
                    (if this.bomber.is_some() {
                        m::max(
                            this.bomber.as_ref().unwrap().last_impact() + 0.9,
                            (if this.bomber.as_ref().unwrap().explodes() {
                                0.0
                            } else {
                                this.bomber.as_ref().unwrap().end() - 0.4
                            }),
                        )
                    } else {
                        0.0
                    })
                }),
            )
        } else {
            0.2
        });
        let mut order: Vec<String> = (if this.jericho { this.home_route() } else { this.moved_route(m::p(primary.x, primary.bottom())) });

        this.robot = Some(Helpers::create(
            &HELPERS_CURRENT.get(),
            icons,
            &|id: &str| this.start[id],
            &this.home,
            this.jericho,
            this.robot_start,
            this.r,
            &this.screens,
            primary,
            &order,
            this.icon_size,
        ));
        this.duration = this.robot.as_ref().unwrap().end();
        this
    }
    pub fn home_route(&self) -> Vec<String> {
        let mut column: f64 = self.icon_size * 1.4;

        return self
            .icons
            .select(|i: IconInfo| i.id.clone())
            .order_by(|id: String| self.home[id.as_str()].y)
            .order_by(|id: String| m::round(self.home[id.as_str()].x / column))
            .order_by(|id: String| self.screen_index(self.home[id.as_str()]));
    }
    pub fn moved_route(&self, mut from: P) -> Vec<String> {
        let mut pending: Vec<String> = self
            .icons
            .where_(|i: IconInfo| (self.start[i.id.as_str()] - self.home[i.id.as_str()]).len() > 2.0)
            .select(|i: IconInfo| i.id.clone());

        let mut route: Vec<String> = Vec::new();

        let mut at: P = from;

        while (pending.len() as i32) > 0 {
            let mut next: String = pending.order_by(|id: String| (self.start[id.as_str()] - at).len2()).first_();

            pending.remove_item(&next);
            route.push(next.clone());
            at = self.home[next.as_str()];
        }
        return route.clone();
    }
    pub fn screen_index(&self, mut p: P) -> i32 {
        for i in 0..(self.screens.len() as i32) {
            if self.screens[(i) as usize].contains(p) {
                return i;
            }
        }
        return 0;
    }
    pub fn icon_centers(&self, mut t: f64) -> HashMap<String, Option<P>> {
        let mut result: HashMap<String, Option<P>> = HashMap::new();

        for mut icon in self.icons.iter().cloned() {
            result.insert(icon.id.clone(), self.icon_at(&icon.id, t));
        }
        return result.clone();
    }
    pub fn icon_at(&self, mut id: &str, mut t: f64) -> Option<P> {
        let mut current: Option<P> = Some(self.start[id]);

        if self.jericho
            && let Some(mut burn) = self.burn_at.get(id).cloned()
            && t >= burn + SCENE_HIDE_AFTER
        {
            current = None;
        } else if let Some(here) = current
            && let Some(moved) = self.bomber.as_ref().and_then(|v1| v1.move_(here, t))
        {
            current = Some(moved);
        }
        let (mut handled, mut at) = self.robot.as_ref().unwrap().icon_at(id, t);
        return (if handled { at } else { current });
    }
    pub fn draw(&self, mut dc: &Dc, mut t: f64) {
        if self.bomber.is_some() {
            self.bomber.as_ref().unwrap().draw(dc, t);
            if self.bomber.as_ref().unwrap().explodes() {
                for i in 0..(self.raid.len() as i32) {
                    let (mut p, mut when, mut seed) = self.raid[(i) as usize];
                    let mut age: f64 = t - when;

                    if age >= 0.0 && age <= SCENE_BURST_TIME {
                        self.draw_burst(
                            dc,
                            p,
                            age,
                            (0.8 + 0.15 * seed) * (if i < (self.raid_size.len() as i32) { self.raid_size[(i) as usize] } else { 1.0 }),
                            seed,
                        );
                    }
                }
            }
        } else if self.nuke {
            self.draw_nuke(dc, t);
        } else if self.jericho {
            self.draw_jericho(dc, t);
        }
        if self.jericho && self.bomber.as_ref().map(|v2| v2.explodes()) != Some(false) {
            self.draw_ash(dc, t);
        }
        self.robot.as_ref().unwrap().draw(dc, t);
        self.draw_carried(dc, t, false);
        if self.bomber.is_some() {
            self.bomber.as_ref().unwrap().draw_above(dc, t);
            self.draw_carried(dc, t, true);
        }
    }
    pub fn drawn_only(&self, mut id: &str, mut t: f64) -> bool {
        self.bomber.is_some() && self.bomber.as_ref().unwrap().draws_moved_icons() && !self.robot.as_ref().unwrap().icon_at(id, t).0 && self.icon_at(id, t).is_some()
    }
    pub fn resting(&self, mut id: &str, mut p: P) -> bool {
        (p - self.start[id]).len2() < 1.0 || (p - self.home[id]).len2() < 1.0
    }
    pub fn nuke_at(&self, mut t: f64) -> P {
        let mut k: f64 = m::clamp((t - SCENE_NUKE_LAUNCH) / (SCENE_IMPACT - SCENE_NUKE_LAUNCH), 0.0, 1.0);

        let mut a: P = m::p(self.stage.right() + self.length, self.stage.y - self.length * 1.2);

        let mut b: P = m::p(self.stage.x + self.stage.w * 0.85, self.stage.y + self.stage.h * 0.05);

        let mut c: P = m::p(self.final_flash.x + self.stage.w * 0.12, self.final_flash.y - self.stage.h * 0.3);

        let mut e: f64 = k * k * (0.5 + 0.5 * k);

        return Scene::cubic(a, b, c, self.final_flash - m::v(0.0, self.length * 0.05), e);
    }
    pub fn draw_nuke(&self, mut dc: &Dc, mut t: f64) {
        if t >= SCENE_NUKE_LAUNCH && t < SCENE_IMPACT {
            let mut p: P = self.nuke_at(t);

            let mut heading: V = Scene::unit(self.nuke_at(t + 0.01) - self.nuke_at(t - 0.01));

            self.ribbon(dc, t, &self.main_trail, SCENE_NUKE_LAUNCH, SCENE_IMPACT, 0.8, &|s: f64| {
                self.nuke_at(s) - Scene::unit(self.nuke_at(s + 0.01) - self.nuke_at(s - 0.01)) * (52.0 * self.u)
            });
            dc.push_transform(Scene::place(p - heading * (50.0 * self.u), heading, self.u));
            Art::nuke_missile(dc, 1.0 + 0.12 * m::sin(t * 67.0));
            dc.pop();
        }
        self.cloud.as_ref().map(|v3| v3.draw(dc, t - SCENE_IMPACT, self.all));
    }
    pub fn draw_jericho(&self, mut dc: &Dc, mut t: f64) {
        self.ribbon(dc, t, &self.main_trail, 0.0, SCENE_ASCENT_END, SCENE_LINGER, &|a_: f64| self.tail_at(a_));
        self.ribbon(dc, t, &self.main_trail, SCENE_RETURN_START, SCENE_IMPACT, 0.7, &|a_: f64| self.tail_at(a_));
        for mut mote in self.motes.iter().cloned() {
            self.ribbon(dc, t, &self.mote_trail, mote.release, SCENE_IMPACT, 0.34, &|s: f64| {
                let (mut p, mut h) = self.mote_at(mote, s);
                return p - h * (9.0 * self.mote_scale(mote));
            });
        }
        if t <= SCENE_ASCENT_END || (t >= SCENE_RETURN_START && t < SCENE_IMPACT) {
            dc.push_transform(Scene::place(self.carrier_at(t), self.carrier_heading(t), self.u));
            Art::rocket(dc, t >= SCENE_PANELS_OPEN, 1.0 + 0.12 * m::sin(t * 71.0) + 0.06 * m::sin(t * 43.0));
            dc.pop();
            self.draw_panels(dc, t);
        }
        for mut mote in self.motes.iter().cloned() {
            if t < mote.release || t >= SCENE_IMPACT {
                continue;
            }
            let (mut point, mut direction) = self.mote_at(mote, t);
            dc.push_transform(Scene::place(point, direction, self.mote_scale(mote)));
            Art::dart(dc, 0.9 * (1.0 + 0.18 * m::sin(t * 61.0 + mote.seed * 40.0)));
            dc.pop();
        }
        let mut age: f64 = t - SCENE_IMPACT;

        if age < 0.0 || age > SCENE_BURST_TIME {
            return;
        }
        for mut mote in self.motes.iter().cloned() {
            self.draw_burst(dc, mote.end, age, 0.55 + 0.2 * mote.seed, mote.seed);
        }
        self.draw_burst(dc, self.final_flash, age, 1.0, 0.65);
    }
    pub fn draw_panels(&self, mut dc: &Dc, mut t: f64) {
        for index in 0..2 {
            let mut side: f64 = (if index == 0 { -1.0 } else { 1.0 });

            let mut opened: f64 = SCENE_PANELS_OPEN + (index as f64) * 0.05;

            let mut age: f64 = t - opened;

            if age > 0.9 {
                continue;
            }
            let mut anchor_time: f64 = (if age < 0.0 { t } else { opened });

            let mut forward: V = self.carrier_heading(anchor_time);

            let mut across: V = m::v(-forward.y, forward.x);

            let mut fall: f64 = m::max(0.0, age);

            let mut swing: f64 = 1.0 - m::exp(-7.0 * fall);

            let mut position: P = self.carrier_at(anchor_time) + across * (side * (2.4 + 16.0 * swing) * self.u) - forward * (34.0 * fall * self.u) + m::v(0.0, 60.0 * fall * fall * self.u);

            let mut opacity: f64 = 1.0 - Scene::smooth((fall - 0.5) / 0.4);

            if opacity <= 0.0 {
                continue;
            }
            dc.push_opacity(opacity);
            dc.push_transform(Scene::place(position, forward, self.u));
            dc.push_transform(Mat::turn(side * (160.0 * fall * fall + 25.0 * swing)));
            Art::panel(dc);
            dc.pop();
            dc.pop();
            dc.pop();
        }
    }
    pub fn draw_burst(&self, mut dc: &Dc, mut p: P, mut age: f64, mut size: f64, mut seed: f64) {
        let mut s: f64 = 0.42 * self.length * size;

        let mut flash: f64 = 1.0 - Scene::smooth(age / 0.28);

        if flash > 0.01 {
            Soft::draw(dc, &*SCENE_HEAT_GLOW, p, s * 3.2, s * 3.0, flash, 64);
            Soft::draw(dc, &*SCENE_CORE_GLOW, p, s * 0.9, s * 0.9, flash, 64);
        }
        let mut wave: f64 = 1.0 - Scene::smooth(age / 0.75);

        if wave > 0.01 && size >= 1.0 {
            let mut radius: f64 = (if size >= 1.0 {
                self.wave_speed * age * 0.85
            } else {
                m::min(self.wave_speed * age * 0.45, self.length * 1.3)
            });

            Soft::draw(dc, &*SCENE_WAVE_BAND, p, radius, radius * 0.9, wave * (if size >= 1.0 { 0.55 } else { 0.3 }), 256);
        }
        let mut frames: Vec<Image> = Art::explosion();

        let mut k: f64 = m::clamp(age / SCENE_BURST_TIME, 0.0, 0.999);

        let mut image: Image = frames[((k * ((frames.len() as i32) as f64)) as i32) as usize].clone();

        let mut d: f64 = s * (if size >= 1.0 { 6.5 } else { 5.6 });

        let mut turn: f64 = (seed - 0.5) * 50.0;

        let mut mirror: f64 = (if seed > 0.5 { -1.0 } else { 1.0 });

        dc.push_transform(Mat::shift(p.x, p.y));
        dc.push_transform(Mat::turn(turn));
        dc.push_transform(Mat::scale(mirror, 1.0));
        dc.draw_image(&image, m::r(-d / 2.0, -d / 2.0, d, d));
        dc.pop();
        dc.pop();
        dc.pop();
        let mut sparks: f64 = 1.0 - Scene::smooth((age - 0.05) / 0.85);

        if sparks > 0.01 {
            let mut pen: Pen = Soft::fade_pen(&*SCENE_FLARE, m::max(1.0, s * 0.028), sparks);

            let mut count: i32 = (if size >= 1.0 { 18 } else { 9 });

            for n in 0..count {
                let mut a: f64 = (n as f64) * m::TAU / (count as f64) + seed * 5.4 + ((n % 3) as f64) * 0.23;

                let mut speed: f64 = s * (3.6 + 2.2 * (((n * 7 + ((seed * 10.0) as i32)) % 5) as f64) / 4.0) * m::sqrt(size);

                let mut v: V = m::v(m::cos(a), m::sin(a) - 0.45) * speed;

                fn at_f(mut q: f64, p: P, s: f64, v: V) -> P {
                    p + v * (1.0 - m::exp(-2.2 * q)) / 2.2 + m::v(0.0, s * 2.6 * q * q)
                }
                dc.draw_line(&pen, at_f(m::max(0.0, age - 0.05), p, s, v), at_f(age, p, s, v));
            }
        }
    }
    pub fn star_shape(mut c: P, mut outer: f64, mut inner: f64, mut turn: f64) -> Geometry {
        let mut g: Geometry = Geometry::open_new();

        {
            let mut ctx: Geometry = g.open();
            for k in 0..16 {
                let mut a: f64 = turn + (k as f64) * m::PI / 8.0;

                let mut rr: f64 = (if k % 2 == 0 { (if k % 4 == 0 { outer } else { outer * 0.6 }) } else { inner });

                let mut q: P = c + m::v(m::cos(a), m::sin(a)) * rr;

                if k == 0 {
                    ctx.begin_figure(q, true, true);
                } else {
                    ctx.line_to(q, true, false);
                }
            }
        }

        return g.clone();
    }
    pub fn draw_ash(&self, mut dc: &Dc, mut t: f64) {
        let mut s: f64 = self.icon_size;

        for mut icon in self.icons.iter().cloned() {
            let Some(mut burn) = self.burn_at.get(&icon.id).cloned() else {
                continue;
            };

            let mut a: f64 = t - burn;

            if a < 0.0 || a > SCENE_BURN_TIME {
                continue;
            }
            let mut c: P = self.start[icon.id.as_str()];

            let mut seed: f64 = ((Scene::stable_hash(&icon.id) & 0xffff) as f64) / 65535.0;

            let mut glow: f64 = 1.0 - Scene::smooth(a / 0.35);

            if glow > 0.01 {
                Soft::draw(dc, &*SCENE_HEAT_GLOW, c, s * 0.95, s * 0.95, glow, 64);
            }
            let mut body: f64 = (if a < SCENE_HIDE_AFTER {
                Scene::smooth(a / SCENE_HIDE_AFTER)
            } else {
                1.0 - Scene::smooth((a - 0.2) / 0.3)
            });

            if body > 0.01 {
                let mut k: f64 = 1.0 - 0.25 * Scene::smooth((a - 0.15) / 0.35);

                let mut box_: R = m::r(c.x - s * 0.42 * k, c.y - s * 0.42 * k, s * 0.84 * k, s * 0.84 * k);

                dc.draw_rounded_rectangle(
                    Some(&Soft::fade(&*SCENE_CHAR, body)),
                    Some(&Soft::fade_pen(&*SCENE_CHAR_EDGE, m::max(1.0, s * 0.03), body)),
                    box_,
                    s * 0.12,
                    s * 0.12,
                );
                let mut crack: Pen = Soft::fade_pen(&*SCENE_EMBER, m::max(1.0, s * 0.03), body * (1.0 - Scene::smooth((a - 0.1) / 0.3)));

                dc.draw_line(&crack, c + m::v(-0.3, -0.1 + seed * 0.2) * s * k, c + m::v(0.05, 0.08) * s * k);
                dc.draw_line(&crack, c + m::v(0.05, 0.08) * s * k, c + m::v(0.28, -0.22) * s * k);
                dc.draw_line(&crack, c + m::v(0.05, 0.08) * s * k, c + m::v(-0.05, 0.32) * s * k);
                dc.draw_rounded_rectangle(
                    Some(&Soft::fade(&*SCENE_CHAR, body)),
                    None,
                    m::r(c.x - s * 0.55, c.y + s * 0.5, s * 1.1, s * 0.28 * k),
                    s * 0.06,
                    s * 0.06,
                );
            }
            let mut flakes: f64 = Scene::smooth((a - 0.18) / 0.15) * (1.0 - Scene::smooth((a - 0.45) / 0.35));

            if flakes > 0.01 {
                let mut ember: Brush = Soft::fade(&*SCENE_EMBER, flakes);
                let mut grey: Brush = Soft::fade(&*SCENE_ASH_GREY, flakes);

                for f in 0..10 {
                    let mut fx: f64 = (((f * 37 + ((seed * 97.0) as i32)) % 100) as f64) / 100.0 - 0.5;
                    let mut fy: f64 = (((f * 53 + ((seed * 61.0) as i32)) % 100) as f64) / 100.0 - 0.5;

                    let mut q: f64 = m::max(0.0, a - 0.18);

                    let mut at: P = c + m::v(fx * s * 0.8 + m::sin(q * 9.0 + (f as f64)) * s * 0.06, fy * s * 0.7 + q * q * s * 2.4 + q * s * 0.3);

                    let mut size: f64 = s * (0.035 + 0.03 * ((f % 3) as f64));

                    dc.draw_rectangle((if f % 4 == 0 { Some(&ember) } else { Some(&grey) }), None, m::r(at.x - size / 2.0, at.y - size / 2.0, size, size));
                }
            }
        }
    }
    pub fn ribbon(&self, mut dc: &Dc, mut t: f64, mut pens: &[Pen], mut begin: f64, mut end: f64, mut linger: f64, mut emitter: &dyn Fn(f64) -> P) {
        let mut head: f64 = m::min(t, end);
        let mut tail: f64 = m::max(begin, t - linger);

        if head <= tail || t < begin {
            return;
        }
        let mut samples: i32 = 12;

        let mut step: f64 = linger / (samples as f64);

        let mut previous: P = emitter(head);

        for index in 1..=samples {
            let mut sample: f64 = head - (index as f64) * step;

            if sample < tail {
                break;
            }
            let mut age: f64 = (t - sample) / linger;

            let mut point: P = emitter(sample) + m::v(0.0, -9.0 * age * self.u);

            dc.draw_line(&pens[(m::clamp(((age * ((pens.len() as i32) as f64)) as i32), 0, (pens.len() as i32) - 1)) as usize], previous, point);
            previous = point;
        }
    }
    pub fn carrier_at(&self, mut s: f64) -> P {
        fn at_f(mut x: f64, mut y: f64, this: &Scene) -> P {
            m::p(this.stage.x + x * this.stage.w, this.stage.y + y * this.stage.h)
        }
        let mut margin: f64 = self.length * 0.7;

        if s <= SCENE_ASCENT_END {
            return Scene::cubic(
                at_f(0.0, 0.8, self) - m::v(margin, 0.0),
                at_f(0.26, 0.82, self),
                at_f(0.46, 0.42, self),
                at_f(0.56, 0.0, self) - m::v(0.0, margin),
                Scene::ease(s / SCENE_ASCENT_END),
            );
        }
        let mut bend: P = at_f(0.46, 0.36, self);

        let mut enter: P = at_f(0.66, 0.18, self);

        if s <= SCENE_TURN {
            return Scene::cubic(
                at_f(0.8, 0.0, self) - m::v(0.0, margin),
                at_f(0.8, 0.08, self),
                enter,
                bend,
                (s - SCENE_RETURN_START) / (SCENE_TURN - SCENE_RETURN_START),
            );
        }
        let mut aim: V = self.final_flash - bend;

        if aim.len2() < 1.0 {
            aim = m::v(1.0, 1.0);
        }
        aim = aim.norm();
        let mut end: P = self.final_flash - aim * (52.0 * self.u);

        let mut exit: P = bend + (bend - enter) * ((SCENE_IMPACT - SCENE_TURN) / (SCENE_TURN - SCENE_RETURN_START));

        return Scene::cubic(bend, exit, end - aim * (self.length * 0.8), end, (s - SCENE_TURN) / (SCENE_IMPACT - SCENE_TURN));
    }
    pub fn carrier_heading(&self, mut s: f64) -> V {
        let mut a: f64 = (if s <= SCENE_ASCENT_END { m::max(0.0, s - 0.004) } else { m::max(SCENE_RETURN_START, s - 0.004) });

        let mut b: f64 = (if s <= SCENE_ASCENT_END { m::min(SCENE_ASCENT_END, s + 0.004) } else { s + 0.004 });

        return Scene::unit(self.carrier_at(b) - self.carrier_at(a));
    }
    pub fn tail_at(&self, mut s: f64) -> P {
        self.carrier_at(s) - self.carrier_heading(s) * (54.0 * self.u)
    }
    pub fn mote_scale(&self, mut mote: SceneMote) -> f64 {
        m::max(0.9, 0.62 * self.u) * (0.9 + 0.2 * mote.seed)
    }
    pub fn mote_at(&self, mut mote: SceneMote, mut s: f64) -> (P, V) {
        let mut d: f64 = SCENE_IMPACT - mote.release;

        let mut u: f64 = m::clamp((s - mote.release) / d, 0.0, 1.0);

        let mut u2: f64 = u * u;
        let mut u3: f64 = u2 * u;

        let mut point: V = (mote.start).v() * (2.0 * u3 - 3.0 * u2 + 1.0) + mote.v0 * d * (u3 - 2.0 * u2 + u) + (mote.end).v() * (-2.0 * u3 + 3.0 * u2) + mote.v1 * d * (u3 - u2);

        let mut velocity: V = (mote.start).v() * (6.0 * u2 - 6.0 * u) + mote.v0 * d * (3.0 * u2 - 4.0 * u + 1.0) + (mote.end).v() * (-6.0 * u2 + 6.0 * u) + mote.v1 * d * (3.0 * u2 - 2.0 * u);

        let mut heading: V = Scene::unit(velocity);

        return ((point).p() - heading * (10.0 * self.mote_scale(mote)) * Scene::smooth(u / 0.3), heading);
    }
    pub fn spread_targets(&self, mut random: &Random) -> Vec<P> {
        let mut candidates: Vec<P> = Vec::new();

        for mut screen in self.screens.iter().cloned() {
            let mut step: f64 = m::min(screen.w, screen.h) / 10.0;

            {
                let mut y: f64 = screen.y + screen.h * 0.1;
                while y < screen.bottom() - screen.h * 0.08 {
                    {
                        let mut x: f64 = screen.x + screen.w * 0.07;
                        while x < screen.right() - screen.w * 0.05 {
                            candidates.push(m::p(x + (random.next_f64() - 0.5) * step * 0.6, y + (random.next_f64() - 0.5) * step * 0.6));
                            x += step;
                        }
                    }
                    y += step;
                }
            }
        }
        let mut main: P = m::p(self.stage.x + self.stage.w * 0.55, self.stage.y + self.stage.h * 0.55);

        if (self.icons.len() as i32) > 0 {
            let mut sigma: f64 = self.icon_size * 2.6;

            main = self
                .icons
                .select(|i: IconInfo| i.center)
                .order_by_desc(|c: P| self.icons.sum_by(|o: IconInfo| m::exp(-(o.center - c).len2() / (2.0 * sigma * sigma))))
                .first_();
            let mut cluster: Vec<P> = self.icons.where_(|o: IconInfo| (o.center - main).len() < sigma * 1.5).select(|o: IconInfo| o.center);

            main = m::p(cluster.average_by(|c: P| c.x), cluster.average_by(|c: P| c.y));
            let mut mid: P = main;

            main = cluster.order_by(|c: P| (c - mid).len2()).first_();
        }
        let mut chosen: Vec<P> = vec![main];

        let mut open: Vec<P> = self.icons.select(|i: IconInfo| i.center).where_(|c: P| (c - main).len() > self.main_blast_radius());

        while (chosen.len() as i32) < 19 && (open.len() as i32) > 0 {
            let mut seed: P = open.order_by_desc(|c: P| open.count_(|o: P| (o - c).len() <= self.mini_blast_radius())).first_();

            let mut group: Vec<P> = open.where_(|o: P| (o - seed).len() <= self.mini_blast_radius());

            let mut center: P = m::p(group.average_by(|c: P| c.x), group.average_by(|c: P| c.y));

            let mut at: P = group.order_by(|c: P| (c - center).len2()).first_();

            chosen.push(at);
            open.remove_all_(|o: P| (o - at).len() <= self.mini_blast_radius() * 1.05 || (o - seed).len() <= self.mini_blast_radius());
        }
        let mut targets: Vec<P> = self.icons.select(|i: IconInfo| i.center).order_by(|c: P| (c - main).len2());

        {
            let mut n: i32 = 0;
            while (chosen.len() as i32) < 19 && (targets.len() as i32) > 0 && n < 400 {
                let mut c: P = targets[(n % (targets.len() as i32)) as usize];

                chosen.push(c + m::v((random.next_f64() - 0.5) * self.icon_size * 0.5, (random.next_f64() - 0.5) * self.icon_size * 0.5));
                n += 1;
            }
        }
        while (chosen.len() as i32) < 19 && (candidates.len() as i32) > 0 {
            let mut best: P = candidates.order_by_desc(|p: P| chosen.min_by(|c: P| (c - p).len2())).first_();

            candidates.remove_item(&best);
            chosen.push(best);
        }
        while (chosen.len() as i32) < 19 {
            chosen.push(m::p(self.stage.x + random.next_f64() * self.stage.w, self.stage.y + random.next_f64() * self.stage.h));
        }
        return chosen.clone();
    }
    pub fn main_blast_radius(&self) -> f64 {
        self.length * 1.9
    }
    pub fn mini_blast_radius(&self) -> f64 {
        self.length * 0.95
    }
    pub fn screen_of(&self, mut p: P) -> R {
        for mut s in self.screens.iter().cloned() {
            if s.contains(p) {
                return s;
            }
        }
        return self.stage;
    }
    pub fn place(mut point: P, mut direction: V, mut scale: f64) -> Mat {
        let mut a: f64 = m::atan2(direction.y, direction.x);

        let mut c: f64 = m::cos(a) * scale;
        let mut s: f64 = m::sin(a) * scale;

        return Mat::new(c, s, -s, c, point.x, point.y);
    }
    pub fn trail_pens(mut width: f64, mut alpha: f64) -> Vec<Pen> {
        let mut pens: Vec<Pen> = vec![Default::default(); (6) as usize];

        let mut warm: Color = Color::hex("#FFC690");

        let mut smoke: Color = Color::hex("#B9B2AA");

        for index in 0..(pens.len() as i32) {
            let mut k: f64 = (index as f64) / (((pens.len() as i32) - 1) as f64);

            let mut m: f64 = m::min(1.0, k * 2.2);

            let mut color: Color = Color::argb(
                ((255.0 * alpha * m::pow(1.0 - k * 0.92, 1.4)) as i32),
                ((((warm.r as i32) as f64) + (((smoke.r as i32) - (warm.r as i32)) as f64) * m) as i32),
                ((((warm.g as i32) as f64) + (((smoke.g as i32) - (warm.g as i32)) as f64) * m) as i32),
                ((((warm.b as i32) as f64) + (((smoke.b as i32) - (warm.b as i32)) as f64) * m) as i32),
            );

            let mut pen: Pen = Pen::new(&Brush::solid(color), width * (0.7 + 1.5 * k), true, false);

            pens[(index) as usize] = pen.clone();
        }
        return pens.clone();
    }
    pub fn rotate(mut from: f64, mut to: f64, mut k: f64) -> f64 {
        let mut d: f64 = to - from;

        while d > m::PI {
            d -= m::TAU;
        }
        while d < -m::PI {
            d += m::TAU;
        }
        return from + d * k;
    }
    pub fn overshoot(mut k: f64) -> f64 {
        k = m::clamp(k, 0.0, 1.0);
        let mut e: f64 = k * k * (3.0 - 2.0 * k);

        return e + 0.06 * m::sin(m::PI * k) * m::max(0.0, k - 0.5) * 2.0;
    }
    pub fn drive(mut k: f64) -> f64 {
        k = m::clamp(k, 0.0, 1.0);
        return k * k * k * (k * (6.0 * k - 15.0) + 10.0);
    }
    pub fn cubic(mut a: P, mut b: P, mut c: P, mut d: P, mut t: f64) -> P {
        let mut w: f64 = 1.0 - t;

        return a + (b - a) * (3.0 * w * w * t) + (c - a) * (3.0 * w * t * t) + (d - a) * (t * t * t);
    }
    pub fn unit(mut v: V) -> V {
        if v.len2() < 1e-6 {
            return m::v(1.0, 0.0);
        }
        v = v.norm();
        return v;
    }
    pub fn ease(mut t: f64) -> f64 {
        t = m::clamp(t, 0.0, 1.0);
        return t * t * (1.6 - 0.6 * t);
    }
    pub fn smooth(mut v: f64) -> f64 {
        v = m::clamp(v, 0.0, 1.0);
        return v * v * (3.0 - 2.0 * v);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SceneMote {
    pub start: P,
    pub v0: V,
    pub end: P,
    pub v1: V,
    pub release: f64,
    pub seed: f64,
}
