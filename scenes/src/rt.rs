//! Was die übersetzten Szenen an Rechenhilfen brauchen.

pub use crate::dc::*;
pub use crate::geo::{P, R, V};
pub use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::ops::{Add, Deref, Div};
pub use std::rc::Rc;
pub use std::sync::LazyLock;
use std::cell::RefCell;
use std::sync::RwLock;

pub mod m {
    pub use crate::geo::{p, r, v};
    use crate::geo::{P, R, V};
    pub use std::f64::consts::{E, PI, TAU};
    pub fn max<T: PartialOrd>(a: T, b: T) -> T {
        if b > a { b } else { a }
    }
    pub fn min<T: PartialOrd>(a: T, b: T) -> T {
        if b < a { b } else { a }
    }
    pub fn clamp<T: PartialOrd>(x: T, lo: T, hi: T) -> T {
        if x < lo { lo } else if x > hi { hi } else { x }
    }
    pub fn abs<T: PartialOrd + Default + std::ops::Neg<Output = T>>(x: T) -> T {
        if x < T::default() { -x } else { x }
    }
    pub trait Signed {
        fn sign_(self) -> i32;
    }
    impl Signed for f64 {
        fn sign_(self) -> i32 {
            (self > 0.0) as i32 - (self < 0.0) as i32
        }
    }
    impl Signed for i32 {
        fn sign_(self) -> i32 {
            self.signum()
        }
    }
    pub fn sign<T: Signed>(x: T) -> i32 {
        x.sign_()
    }
    macro_rules! one { ($($n:ident $m:ident),*) => { $(pub fn $n(x: f64) -> f64 { x.$m() })* } }
    one!(sin sin, cos cos, tan tan, atan atan, asin asin, acos acos, sqrt sqrt, exp exp, log ln, floor floor, ceil ceil, round round_ties_even, cbrt cbrt, log10 log10);
    pub fn atan2(y: f64, x: f64) -> f64 {
        y.atan2(x)
    }
    pub fn pow(a: f64, b: f64) -> f64 {
        a.powf(b)
    }
    pub fn round_to(x: f64, n: i32) -> f64 {
        let k = 10f64.powi(n);
        (x * k).round_ties_even() / k
    }
    /// Rest zum nächsten Vielfachen.
    pub fn remainder(a: f64, b: f64) -> f64 {
        a - b * (a / b).round_ties_even()
    }
    pub fn angle_between(a: V, b: V) -> f64 {
        (a.x * b.y - b.x * a.y).atan2(a.dot(b)).to_degrees()
    }
    pub fn range(a: i32, n: i32) -> Vec<i32> {
        (a..a + n).collect()
    }
    pub fn span(a: P, b: P) -> R {
        r(a.x.min(b.x), a.y.min(b.y), (a.x - b.x).abs(), (a.y - b.y).abs())
    }
    pub fn sized(a: P, s: V) -> R {
        r(a.x, a.y, s.x, s.y)
    }
}

/// Gespeicherte Funktion.
pub struct Fun<T: ?Sized>(pub Rc<T>);
impl<T: ?Sized> Clone for Fun<T> {
    fn clone(&self) -> Self {
        Fun(self.0.clone())
    }
}
impl<T: ?Sized> Deref for Fun<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

/// Gemeinsamer, veränderlicher Wert.
pub struct Slot<T>(RwLock<T>);
impl<T: Clone> Slot<T> {
    pub fn new(x: T) -> Self {
        Slot(RwLock::new(x))
    }
    pub fn get(&self) -> T {
        self.0.read().unwrap().clone()
    }
    pub fn set(&self, x: T) {
        *self.0.write().unwrap() = x;
    }
}

/// Dieselbe Zufallsfolge wie in .NET: die Szenen sind auf ihre Startwerte abgestimmt.
#[derive(Clone)]
pub struct Random(RefCell<([i32; 56], usize, usize)>);
impl Default for Random {
    fn default() -> Self {
        Random::new(0)
    }
}
impl Random {
    pub fn new(seed: i32) -> Self {
        const MAX: i32 = i32::MAX;
        let mut a = [0i32; 56];
        let mut mj = 161803398 - if seed == i32::MIN { MAX } else { seed.abs() };
        a[55] = mj;
        let (mut mk, mut ii) = (1, 0usize);
        for _ in 1..55 {
            ii += 21;
            if ii >= 55 {
                ii -= 55;
            }
            a[ii] = mk;
            mk = mj.wrapping_sub(mk);
            if mk < 0 {
                mk = mk.wrapping_add(MAX);
            }
            mj = a[ii];
        }
        for _ in 1..5 {
            for i in 1..56 {
                let mut n = i + 30;
                if n >= 55 {
                    n -= 55;
                }
                a[i] = a[i].wrapping_sub(a[1 + n]);
                if a[i] < 0 {
                    a[i] = a[i].wrapping_add(MAX);
                }
            }
        }
        Random(RefCell::new((a, 0, 21)))
    }
    pub fn next(&self) -> i32 {
        let mut s = self.0.borrow_mut();
        let (a, i, p) = &mut *s;
        *i = if *i + 1 >= 56 { 1 } else { *i + 1 };
        *p = if *p + 1 >= 56 { 1 } else { *p + 1 };
        let mut r = a[*i].wrapping_sub(a[*p]);
        if r == i32::MAX {
            r -= 1;
        }
        if r < 0 {
            r = r.wrapping_add(i32::MAX);
        }
        a[*i] = r;
        r
    }
    pub fn next_f64(&self) -> f64 {
        self.next() as f64 * (1.0 / i32::MAX as f64)
    }
    pub fn next_below(&self, n: i32) -> i32 {
        (self.next_f64() * n as f64) as i32
    }
    pub fn next_in(&self, a: i32, b: i32) -> i32 {
        (self.next_f64() * (b - a) as f64) as i32 + a
    }
}

fn order<K: PartialOrd>(a: &K, b: &K) -> std::cmp::Ordering {
    a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
}
/// Listen wie in der Vorlage abfragen; jeder Schritt gibt eine neue Liste.
pub trait Linq<T: Clone> {
    fn all(&self) -> &[T];
    fn select<U>(&self, f: impl FnMut(T) -> U) -> Vec<U> {
        self.all().iter().cloned().map(f).collect()
    }
    fn select_i<U>(&self, mut f: impl FnMut(T, i32) -> U) -> Vec<U> {
        self.all().iter().cloned().enumerate().map(|(i, x)| f(x, i as i32)).collect()
    }
    fn select_many<U>(&self, f: impl FnMut(T) -> Vec<U>) -> Vec<U> {
        self.all().iter().cloned().flat_map(f).collect()
    }
    fn where_(&self, mut f: impl FnMut(T) -> bool) -> Vec<T> {
        self.all().iter().filter(|x| f((*x).clone())).cloned().collect()
    }
    fn where_i(&self, mut f: impl FnMut(T, i32) -> bool) -> Vec<T> {
        self.all().iter().enumerate().filter(|(i, x)| f((*x).clone(), *i as i32)).map(|x| x.1.clone()).collect()
    }
    fn order_by<K: PartialOrd>(&self, mut f: impl FnMut(T) -> K) -> Vec<T> {
        let mut l: Vec<(K, T)> = self.all().iter().map(|x| (f(x.clone()), x.clone())).collect();
        l.sort_by(|a, b| order(&a.0, &b.0));
        l.into_iter().map(|x| x.1).collect()
    }
    fn order_by_desc<K: PartialOrd>(&self, mut f: impl FnMut(T) -> K) -> Vec<T> {
        let mut l: Vec<(K, T)> = self.all().iter().map(|x| (f(x.clone()), x.clone())).collect();
        l.sort_by(|a, b| order(&b.0, &a.0));
        l.into_iter().map(|x| x.1).collect()
    }
    fn sort_with(&mut self, f: impl FnMut(T, T) -> i32)
    where
        Self: AsMut<[T]>,
    {
        let mut f = f;
        self.as_mut().sort_by(|a, b| f(a.clone(), b.clone()).cmp(&0));
    }
    fn any_(&self, f: impl FnMut(T) -> bool) -> bool {
        self.all().iter().cloned().any(f)
    }
    fn all_(&self, f: impl FnMut(T) -> bool) -> bool {
        self.all().iter().cloned().all(f)
    }
    fn count_(&self, mut f: impl FnMut(T) -> bool) -> i32 {
        self.all().iter().filter(|x| f((*x).clone())).count() as i32
    }
    fn first_(&self) -> T {
        self.all()[0].clone()
    }
    fn first_by(&self, f: impl FnMut(T) -> bool) -> T {
        self.where_(f)[0].clone()
    }
    fn last_(&self) -> T {
        self.all()[self.all().len() - 1].clone()
    }
    fn last_by(&self, f: impl FnMut(T) -> bool) -> T {
        self.where_(f).pop().unwrap()
    }
    fn first_or(&self) -> T
    where
        T: Default,
    {
        self.all().first().cloned().unwrap_or_default()
    }
    fn first_orby(&self, f: impl FnMut(T) -> bool) -> T
    where
        T: Default,
    {
        self.where_(f).first().cloned().unwrap_or_default()
    }
    fn min_(&self) -> T
    where
        T: PartialOrd,
    {
        self.all().iter().cloned().min_by(order).unwrap()
    }
    fn max_(&self) -> T
    where
        T: PartialOrd,
    {
        self.all().iter().cloned().reduce(|a, b| if b > a { b } else { a }).unwrap()
    }
    fn min_by<K: PartialOrd + Clone>(&self, f: impl FnMut(T) -> K) -> K {
        self.select(f).min_()
    }
    fn max_by<K: PartialOrd + Clone>(&self, f: impl FnMut(T) -> K) -> K {
        self.select(f).max_()
    }
    fn sum_(&self) -> T
    where
        T: Add<Output = T> + Default,
    {
        self.all().iter().cloned().fold(T::default(), |a, b| a + b)
    }
    fn sum_by<K: Add<Output = K> + Default + Clone>(&self, f: impl FnMut(T) -> K) -> K {
        self.select(f).sum_()
    }
    fn average_(&self) -> T
    where
        T: Add<Output = T> + Default + Div<f64, Output = T>,
    {
        self.sum_() / self.all().len() as f64
    }
    fn average_by(&self, f: impl FnMut(T) -> f64) -> f64 {
        self.select(f).average_()
    }
    fn min_by_<K: PartialOrd>(&self, f: impl FnMut(T) -> K) -> T {
        self.order_by(f).remove(0)
    }
    fn max_by_<K: PartialOrd>(&self, f: impl FnMut(T) -> K) -> T {
        self.order_by_desc(f).remove(0)
    }
    fn take_(&self, n: i32) -> Vec<T> {
        self.all().iter().take(n.max(0) as usize).cloned().collect()
    }
    fn skip_(&self, n: i32) -> Vec<T> {
        self.all().iter().skip(n.max(0) as usize).cloned().collect()
    }
    fn concat_(&self, o: &[T]) -> Vec<T> {
        self.all().iter().chain(o).cloned().collect()
    }
    fn reverse_(&self) -> Vec<T> {
        self.all().iter().rev().cloned().collect()
    }
    fn distinct_(&self) -> Vec<T>
    where
        T: PartialEq,
    {
        let mut l: Vec<T> = Vec::new();
        for x in self.all() {
            if !l.contains(x) {
                l.push(x.clone());
            }
        }
        l
    }
    fn aggregate_(&self, f: impl FnMut(T, T) -> T) -> T {
        self.all().iter().cloned().reduce(f).unwrap()
    }
    /// Gruppen in der Reihenfolge ihres ersten Auftretens.
    fn group_by_<K: PartialEq>(&self, mut f: impl FnMut(T) -> K) -> Vec<(K, Vec<T>)> {
        let mut l: Vec<(K, Vec<T>)> = Vec::new();
        for x in self.all() {
            let k = f(x.clone());
            match l.iter_mut().find(|g| g.0 == k) {
                Some(g) => g.1.push(x.clone()),
                None => l.push((k, vec![x.clone()])),
            }
        }
        l
    }
    fn to_dict<K: Eq + Hash, U>(&self, mut k: impl FnMut(T) -> K, mut v: impl FnMut(T) -> U) -> HashMap<K, U> {
        self.all().iter().map(|x| (k(x.clone()), v(x.clone()))).collect()
    }
    fn append_(&self, x: T) -> Vec<T> {
        let mut l = self.all().to_vec();
        l.push(x);
        l
    }
    fn first_opt(&self) -> Option<T> {
        self.all().first().cloned()
    }
    fn first_optby(&self, mut f: impl FnMut(T) -> bool) -> Option<T> {
        self.all().iter().find(|x| f((*x).clone())).cloned()
    }
    fn last_opt(&self) -> Option<T> {
        self.all().last().cloned()
    }
    fn last_optby(&self, mut f: impl FnMut(T) -> bool) -> Option<T> {
        self.all().iter().rev().find(|x| f((*x).clone())).cloned()
    }
    fn last_or(&self) -> T
    where
        T: Default,
    {
        self.all().last().cloned().unwrap_or_default()
    }
    fn last_orby(&self, f: impl FnMut(T) -> bool) -> T
    where
        T: Default,
    {
        self.last_optby(f).unwrap_or_default()
    }
    fn take_while_(&self, mut f: impl FnMut(T) -> bool) -> Vec<T> {
        self.all().iter().take_while(|x| f((*x).clone())).cloned().collect()
    }
    /// Stelle oder, wenn nicht vorhanden, die Ergänzung der Einfügestelle.
    fn binary_search_(&self, x: T) -> i32
    where
        T: PartialOrd,
    {
        match self.all().binary_search_by(|o| order(o, &x)) {
            Ok(i) => i as i32,
            Err(i) => !(i as i32),
        }
    }
    fn index_of_(&self, x: T) -> i32
    where
        T: PartialEq,
    {
        self.all().iter().position(|y| *y == x).map_or(-1, |i| i as i32)
    }
    fn find_index_(&self, f: impl FnMut(T) -> bool) -> i32 {
        self.all().iter().cloned().position(f).map_or(-1, |i| i as i32)
    }
}
impl<T: Clone> Linq<T> for [T] {
    fn all(&self) -> &[T] {
        self
    }
}
impl<T: Clone> Linq<T> for Vec<T> {
    fn all(&self) -> &[T] {
        self
    }
}
pub trait VecExt<T> {
    fn remove_item(&mut self, x: &T)
    where
        T: PartialEq;
    fn remove_all_(&mut self, f: impl FnMut(T) -> bool);
    fn sort_(&mut self)
    where
        T: PartialOrd;
}
impl<T: Clone> VecExt<T> for Vec<T> {
    fn remove_item(&mut self, x: &T)
    where
        T: PartialEq,
    {
        if let Some(i) = self.iter().position(|o| o == x) {
            self.remove(i);
        }
    }
    fn remove_all_(&mut self, mut f: impl FnMut(T) -> bool) {
        self.retain(|x| !f(x.clone()));
    }
    fn sort_(&mut self)
    where
        T: PartialOrd,
    {
        self.sort_by(order);
    }
}
pub trait DictExt<K, V> {
    fn pairs(&self) -> Vec<(K, V)>;
    fn keys_(&self) -> Vec<K>;
    fn values_(&self) -> Vec<V>;
}
impl<K: Clone + Eq + Hash, V: Clone> DictExt<K, V> for HashMap<K, V> {
    fn pairs(&self) -> Vec<(K, V)> {
        self.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
    fn keys_(&self) -> Vec<K> {
        self.keys().cloned().collect()
    }
    fn values_(&self) -> Vec<V> {
        self.values().cloned().collect()
    }
}
