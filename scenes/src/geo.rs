//! Punkte, Vektoren und Rechtecke in Bildpunkten.

use std::ops::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct P {
    pub x: f64,
    pub y: f64,
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct V {
    pub x: f64,
    pub y: f64,
}
pub const fn p(x: f64, y: f64) -> P {
    P { x, y }
}
pub const fn v(x: f64, y: f64) -> V {
    V { x, y }
}
impl Eq for P {}
impl std::hash::Hash for P {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        (self.x + 0.0).to_bits().hash(h);
        (self.y + 0.0).to_bits().hash(h);
    }
}
impl P {
    pub fn v(self) -> V {
        v(self.x, self.y)
    }
}
impl V {
    pub fn p(self) -> P {
        p(self.x, self.y)
    }
    pub fn cross(self, o: V) -> f64 {
        self.x * o.y - self.y * o.x
    }
    pub fn len(self) -> f64 {
        self.x.hypot(self.y)
    }
    pub fn len2(self) -> f64 {
        self.x * self.x + self.y * self.y
    }
    pub fn norm(self) -> V {
        self / self.len()
    }
    pub fn dot(self, o: V) -> f64 {
        self.x * o.x + self.y * o.y
    }
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x)
    }
}
impl Sub for P {
    type Output = V;
    fn sub(self, o: P) -> V {
        v(self.x - o.x, self.y - o.y)
    }
}
impl Add<V> for P {
    type Output = P;
    fn add(self, o: V) -> P {
        p(self.x + o.x, self.y + o.y)
    }
}
impl Sub<V> for P {
    type Output = P;
    fn sub(self, o: V) -> P {
        p(self.x - o.x, self.y - o.y)
    }
}
impl AddAssign<V> for P {
    fn add_assign(&mut self, o: V) {
        *self = *self + o;
    }
}
impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        v(self.x + o.x, self.y + o.y)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        v(self.x - o.x, self.y - o.y)
    }
}
impl SubAssign<V> for P {
    fn sub_assign(&mut self, o: V) {
        *self = *self - o;
    }
}
impl SubAssign for V {
    fn sub_assign(&mut self, o: V) {
        *self = *self - o;
    }
}
impl MulAssign<f64> for V {
    fn mul_assign(&mut self, k: f64) {
        *self = *self * k;
    }
}
impl DivAssign<f64> for V {
    fn div_assign(&mut self, k: f64) {
        *self = *self / k;
    }
}
impl AddAssign for V {
    fn add_assign(&mut self, o: V) {
        *self = *self + o;
    }
}
impl Mul<f64> for V {
    type Output = V;
    fn mul(self, k: f64) -> V {
        v(self.x * k, self.y * k)
    }
}
impl Mul<V> for f64 {
    type Output = V;
    fn mul(self, o: V) -> V {
        o * self
    }
}
impl Div<f64> for V {
    type Output = V;
    fn div(self, k: f64) -> V {
        v(self.x / k, self.y / k)
    }
}
impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        v(-self.x, -self.y)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct R {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
pub const fn r(x: f64, y: f64, w: f64, h: f64) -> R {
    R { x, y, w, h }
}
impl R {
    pub fn top_right(self) -> P {
        P { x: self.right(), y: self.y }
    }
    pub fn bottom_left(self) -> P {
        P { x: self.x, y: self.bottom() }
    }
    pub fn bottom_right(self) -> P {
        P { x: self.right(), y: self.bottom() }
    }
    pub fn right(self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(self) -> f64 {
        self.y + self.h
    }
    pub fn center(self) -> P {
        p(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn corner(self) -> P {
        p(self.x, self.y)
    }
    pub fn is_empty(self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
    pub fn contains(self, q: P) -> bool {
        q.x >= self.x && q.x <= self.right() && q.y >= self.y && q.y <= self.bottom()
    }
    pub fn union(self, o: R) -> R {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        r(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    pub fn grow(self, dx: f64, dy: f64) -> R {
        r(self.x - dx, self.y - dy, self.w + 2.0 * dx, self.h + 2.0 * dy)
    }
    /// Abstand eines Punktes zum Rechteck, zum Quadrat; innen 0.
    pub fn away(self, q: P) -> f64 {
        let dx = (self.x - q.x).max(0.0).max(q.x - self.right());
        let dy = (self.y - q.y).max(0.0).max(q.y - self.bottom());
        dx * dx + dy * dy
    }
}
pub fn all(rects: impl IntoIterator<Item = R>) -> R {
    rects.into_iter().reduce(R::union).unwrap_or_default()
}
/// Wie clamp, nur ohne Abbruch, wenn die Grenzen verkehrt liegen.
pub fn hold(x: f64, lo: f64, hi: f64) -> f64 {
    x.min(hi).max(lo)
}
