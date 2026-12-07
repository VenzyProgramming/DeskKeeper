use super::*;

pub const NUKECLOUD_LENGTH: f64 = 5.2;
pub const NUKECLOUD_DT: f64 = 1.0 / 60.0;
pub static NUKECLOUD_SHOCK_BAND: LazyLock<Brush> = LazyLock::new(|| NukeCloud::band(Color::argb(150, 255, 246, 232), Color::argb(60, 190, 170, 150), 0.82));
pub static NUKECLOUD_CONDENSATION: LazyLock<Brush> = LazyLock::new(|| NukeCloud::band(Color::argb(200, 255, 255, 255), Color::argb(120, 235, 240, 245), 0.55));
#[derive(Clone, Default)]
pub struct NukeCloud {
    pub ground: P,
    pub h: f64,
    pub shock_max: f64,
    pub shock_time: f64,
    pub particles: Vec<NukeCloudParticle>,
    pub heat: Vec<Brush>,
    pub smoke: Vec<Brush>,
    pub dust: Vec<Brush>,
}

impl NukeCloud {
    pub fn new(mut ground: P, mut screen_height: f64, mut shock_reach: f64, mut seed: i32) -> Self {
        let mut this = Self::default();
        this.ground = ground;
        this.h = screen_height;
        this.shock_max = shock_reach;
        this.shock_time = 1.7;
        this.heat = NukeCloud::palette(true);
        this.smoke = NukeCloud::palette(false);
        this.dust = NukeCloud::dust_palette();
        let mut random: Random = Random::new(seed);

        for i in 0..260 {
            this.particles.push({
                let mut o_ = NukeCloudParticle::new();
                o_.kind = NukeCloudType::Cap;
                o_.born = 0.05 + random.next_f64() * 0.5;
                o_.size = 0.018 + random.next_f64() * 0.016;
                o_.seed = random.next_f64();
                o_
            });
        }
        for i in 0..110 {
            this.particles.push({
                let mut o_ = NukeCloudParticle::new();
                o_.kind = NukeCloudType::Stem;
                o_.born = 0.45 + random.next_f64() * 2.4;
                o_.size = 0.012 + random.next_f64() * 0.012;
                o_.seed = random.next_f64();
                o_
            });
        }
        for i in 0..70 {
            this.particles.push({
                let mut o_ = NukeCloudParticle::new();
                o_.kind = NukeCloudType::Skirt;
                o_.born = 0.15 + random.next_f64() * 0.9;
                o_.size = 0.014 + random.next_f64() * 0.016;
                o_.seed = random.next_f64();
                o_
            });
        }
        this.integrate(&random);
        this
    }
    pub fn fireball(&self, mut t: f64) -> f64 {
        0.13 * m::pow(m::clamp(t / 0.6, 0.0, 1.0), 0.4) * (1.0 + 0.35 * NukeCloud::smooth((t - 0.6) / 1.6))
    }
    pub fn rise(&self, mut t: f64) -> f64 {
        0.42 * (1.0 - m::exp(-m::max(0.0, t - 0.15) / 1.1)) + self.fireball(t) * 0.6
    }
    pub fn temperature(mut t: f64) -> f64 {
        m::clamp(m::pow(1.0 + m::max(0.0, t) / 0.6, -1.1), 0.0, 1.0)
    }
    pub fn shock(&self, mut t: f64) -> f64 {
        self.shock_max * m::pow(m::clamp(t / self.shock_time, 0.0, 1.0), 0.4)
    }
    pub fn shock_arrival(&self, mut distance: f64) -> f64 {
        self.shock_time * m::pow(m::clamp(distance / self.shock_max, 0.0, 1.0), 2.5)
    }
    pub fn integrate(&mut self, mut random: &Random) {
        for pi in 0..(self.particles.len() as i32) {
            let mut p: NukeCloudParticle = self.particles[(pi) as usize].clone();

            p.phi = random.next_f64() * m::TAU;
            let mut pos: V = Default::default();

            let mut temp: f64 = 0.0;

            let mut ang: f64 = p.seed * m::TAU;

            match p.kind {
                NukeCloudType::Cap => {
                    let mut rr: f64 = self.fireball(p.born) * m::cbrt(random.next_f64());

                    let mut th: f64 = m::acos(2.0 * random.next_f64() - 1.0);

                    pos = m::v(m::abs(m::sin(th)) * rr, self.rise(p.born) * 0.3 + m::cos(th) * rr);
                    temp = 1.0;
                }
                NukeCloudType::Stem => {
                    pos = m::v(0.02 + random.next_f64() * 0.16, 0.0);
                    temp = 0.0;
                }
                _ => {
                    pos = m::v(self.shock(p.born) / self.h, 0.01);
                    temp = 0.0;
                }
            }
            {
                let mut t: f64 = p.born;
                while t <= NUKECLOUD_LENGTH {
                    let mut zc: f64 = self.rise(t);
                    let mut rf: f64 = self.fireball(t);

                    let mut v: V = Default::default();

                    match p.kind {
                        NukeCloudType::Cap => {
                            let mut a: f64 = rf * 0.8;

                            let mut rise: f64 = (self.rise(t + NUKECLOUD_DT) - zc) / NUKECLOUD_DT;

                            let mut circulation: f64 = 1.0 * m::exp(-(t - 0.4) / 2.6);

                            let mut d: V = pos - m::v(a, zc);

                            let mut dist2: f64 = d.len2() + 0.003;

                            v = m::v(0.0, rise) + m::v(d.y, -d.x) * (circulation * 0.035 / dist2) * m::exp(-d.len2() / (rf * rf * 3.0));
                            v += m::v(pos.x * 0.45, -(pos.y - zc) * 0.4) * NukeCloud::smooth((t - 1.0) / 1.8);
                            temp = m::min(temp, NukeCloud::temperature(t - p.seed * 0.35) * (0.55 + 0.45 * m::exp(-d.len() / rf)));
                        }
                        NukeCloudType::Stem => {
                            let mut top: f64 = self.rise(t) - self.fireball(t) * 0.7;

                            let mut up: f64 = m::max(0.0, 0.34 * (1.0 - pos.y / m::max(0.05, top)));

                            v = m::v(-pos.x * 1.5, up + 0.02);
                            if pos.y > top {
                                v = m::v(pos.x * 0.35, 0.02);
                            }
                        }
                        _ => {
                            let mut age: f64 = t - p.born;

                            v = m::v(0.25 * m::exp(-age * 1.6), 0.05 * m::exp(-age));
                        }
                    }
                    v += m::v(m::sin(t * 3.1 + p.seed * 40.0), m::cos(t * 2.7 + p.seed * 31.0)) * 0.01;
                    pos += v * NUKECLOUD_DT;
                    if pos.x < 0.0 {
                        pos.x = -pos.x;
                    }
                    p.track.push((m::p(pos.x, pos.y), temp));
                    t += NUKECLOUD_DT;
                }
            }
            self.particles[(pi) as usize] = p.clone();
        }
    }
    pub fn draw(&self, mut dc: &Dc, mut age: f64, mut all: R) {
        if age < 0.0 || age > NUKECLOUD_LENGTH {
            return;
        }
        let mut flash: f64 = m::max(m::exp(-age / 0.035), 0.75 * m::exp(-m::pow((age - 0.32) / 0.28, 2.0)));

        if age > 0.6 {
            flash *= m::exp(-(age - 0.6) / 0.35);
        }
        if flash > 0.01 {
            dc.draw_rectangle(Some(&Brush::solid(Color::argb(((255.0 * m::min(0.94, flash)) as i32), 0xFF, 0xFB, 0xF2))), None, all);
        }
        let mut shock: f64 = self.shock(age);

        let mut shock_fade: f64 = 1.0 - NukeCloud::smooth(age / 2.2);

        if shock_fade > 0.01 {
            Soft::draw(dc, &*NUKECLOUD_SHOCK_BAND, self.ground, shock, shock * 0.86, shock_fade * 0.5, 256);
        }
        let mut wilson: f64 = m::exp(-m::pow((age - 0.45) / 0.18, 2.0));

        if wilson > 0.02 {
            Soft::draw(dc, &*NUKECLOUD_CONDENSATION, self.ground - m::v(0.0, self.h * 0.05), self.h * 0.34, self.h * 0.26, wilson * 0.32, 128);
        }
        let mut frame: i32 = ((age / NUKECLOUD_DT) as i32);

        let mut visible: Vec<(f64, NukeCloudParticle, P, f64)> = Vec::new();

        for mut p in self.particles.iter().cloned() {
            if age < p.born {
                continue;
            }
            let mut i: i32 = m::min((p.track.len() as i32) - 1, frame - ((p.born / NUKECLOUD_DT) as i32));

            if i < 0 {
                continue;
            }
            let (mut pos, mut temp) = p.track[(i) as usize];
            visible.push((pos.x * m::sin(p.phi), p.clone(), pos, temp));
        }
        visible.sort_with(|a: (f64, NukeCloudParticle, P, f64), b: (f64, NukeCloudParticle, P, f64)| (if a.0 < b.0 { -1 } else { (if a.0 > b.0 { 1 } else { 0 }) }));
        let mut zc0: f64 = self.rise(age);
        let mut rf0: f64 = m::max(0.05, self.fireball(age));

        for (mut depth, mut p, mut pos, mut temp) in visible.iter().cloned() {
            let mut life: f64 = age - p.born;

            let mut size: f64 = self.h * p.size * (1.0 + 1.15 * m::sqrt(life));

            let mut fade: f64 = NukeCloud::smooth(life / 0.25) * (1.0 - NukeCloud::smooth((age - 3.6) / 1.6));

            if p.kind == NukeCloudType::Skirt {
                fade *= 1.0 - NukeCloud::smooth(life / 2.4);
            }
            if fade <= 0.01 {
                continue;
            }
            let mut x: f64 = pos.x * m::cos(p.phi);

            let mut at: P = m::p(self.ground.x + x * self.h, self.ground.y - pos.y * self.h + depth * self.h * 0.18);

            let mut light: f64 = m::clamp(0.45 + (pos.y - zc0) / (rf0 * 2.4) - x * 0.5 + depth * 1.2, 0.0, 1.0);

            let mut brush: Brush = (if p.kind == NukeCloudType::Skirt {
                self.dust[((p.seed * (((self.dust.len() as i32) - 1) as f64)) as i32) as usize].clone()
            } else {
                (if temp > 0.16 {
                    self.heat[((m::clamp(temp, 0.0, 1.0) * (((self.heat.len() as i32) - 1) as f64)) as i32) as usize].clone()
                } else {
                    self.smoke[((light * (((self.smoke.len() as i32) - 1) as f64)) as i32) as usize].clone()
                })
            });

            Soft::draw(dc, &brush, at, size, size * 0.9, fade * (if p.kind == NukeCloudType::Cap { 0.8 } else { 0.65 }), 64);
        }
        let mut t: f64 = NukeCloud::temperature(age);

        if t > 0.35 {
            let mut c: P = m::p(self.ground.x, self.ground.y - self.rise(age) * self.h);

            let mut rf: f64 = self.fireball(age) * self.h;

            Soft::draw(
                dc,
                &self.heat[((t * (((self.heat.len() as i32) - 1) as f64)) as i32) as usize],
                c,
                rf * 1.05,
                rf,
                m::min(1.0, (t - 0.35) * 2.2),
                64,
            );
        }
    }
    pub fn smooth(mut v: f64) -> f64 {
        v = m::clamp(v, 0.0, 1.0);
        return v * v * (3.0 - 2.0 * v);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub enum NukeCloudType {
    #[default]
    Cap,
    Stem,
    Skirt,
}

#[derive(Clone, Default, PartialEq)]
pub struct NukeCloudParticle {
    pub kind: NukeCloudType,
    pub born: f64,
    pub size: f64,
    pub seed: f64,
    pub phi: f64,
    pub track: Vec<(P, f64)>,
}

impl NukeCloudParticle {
    pub fn new() -> Self {
        let mut this = Self::default();
        this
    }
}
