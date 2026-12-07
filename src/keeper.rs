//! Hüter der Symbolanordnung: merkt sich je Bildschirmkombination, wo die Symbole liegen, und stellt sie nach einem Wechsel zurück.

use super::geo::*;
use super::screens::{self, Screen};
use super::shell::Desk;
use super::store::{self, get, Layout, Places};
use super::{loc, stage};
use std::collections::{BTreeMap, HashSet};
use std::sync::Mutex;
use std::time::Instant;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const SCENE: PCWSTR = w!("DeskKeeper.Szene.Aktiv");

fn held(name: PCWSTR) -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, name) }.map(|h| unsafe { CloseHandle(h) }).is_ok()
}
pub fn scene_busy() -> bool {
    held(SCENE)
}

fn apart(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}
/// Andere Symbole oder eine andere Lage.
pub fn differs(a: &Layout, b: &Layout) -> bool {
    a.len() != b.len() || a.iter().any(|(id, q)| get(b, id).is_none_or(|o| apart(*q, *o) > 2))
}
/// Wie viele Symbole wirklich woanders liegen; ein kleiner Versatz im Raster zählt nicht.
pub fn moved(a: &Layout, b: &Layout) -> usize {
    let away: Vec<[i32; 2]> = a.iter().filter_map(|(id, q)| get(b, id).map(|o| [o[0] - q[0], o[1] - q[1]])).collect();
    // früher wurde jeder Platz um denselben Betrag versetzt gemerkt; alles gleich weit verschoben heißt: nichts bewegt
    if away.len() >= 5 && apart(away[0], [0, 0]) <= 80 && away.iter().all(|d| apart(*d, away[0]) <= 2) {
        return 0;
    }
    away.iter().filter(|d| apart(**d, [0, 0]) >= NEAR).count()
}
pub const NEAR: i32 = 40;

trait World {
    fn key(&mut self) -> String;
    fn read(&mut self) -> Option<Layout>;
    /// Wohin die Symbole gehören; `None`, solange nichts bekannt ist.
    fn target(&mut self, key: &str, now: &Layout) -> Option<Layout>;
    fn apply(&mut self, l: &Layout);
    /// Sofort, nie mit einer Szene.
    fn quick(&mut self, l: &Layout);
    fn save(&mut self, key: &str, l: &Layout);
    fn saved(&mut self, key: &str) -> Option<Layout>;
    fn blocked(&mut self) -> bool;
    fn note(&mut self, _text: &str) {}
}

const SETTLE: f64 = 4.0;
const START: f64 = 8.0;
/// Nach dem Zurückstellen so lange aufpassen: ein langsam aufwachender Bildschirm mischt die Symbole noch einmal.
const GUARD: f64 = 20.0;

struct Guard {
    want: Layout,
    /// Was der Explorer daraus gemacht hat.
    seen: Option<Layout>,
    until: f64,
    again: u32,
}
struct Keeper<W> {
    world: W,
    watch: bool,
    at_start: bool,
    key: Option<String>,
    changed: f64,
    due: bool,
    candidate: Option<Layout>,
    guard: Option<Guard>,
}
impl<W: World> Keeper<W> {
    fn new(world: W, at_start: bool) -> Self {
        Keeper { world, watch: true, at_start, key: None, changed: f64::NEG_INFINITY, due: false, candidate: None, guard: None }
    }
    fn display_changed(&mut self, now: f64) {
        self.changed = now;
        self.due = true;
        self.candidate = None;
    }
    fn tick(&mut self, now: f64) {
        if self.world.blocked() {
            self.candidate = None;
            if let Some(g) = &mut self.guard {
                g.until = g.until.max(now + GUARD);
            }
            return;
        }
        let k = self.world.key();
        match &self.key {
            None => {
                self.key = Some(k.clone());
                self.due = self.at_start;
                self.changed = now - SETTLE + START;
            }
            Some(old) if *old != k => {
                self.key = Some(k);
                self.guard = None;
                return self.display_changed(now);
            }
            _ => {}
        }
        if now - self.changed < SETTLE {
            return;
        }
        if self.due {
            return self.put_back(&k, now);
        }
        if self.guard.as_ref().is_some_and(|g| now > g.until) {
            self.guard = None;
        }
        if let Some(mut g) = self.guard.take() {
            let Some(look) = self.world.read().filter(|_| self.world.key() == k) else {
                self.guard = Some(g);
                return;
            };
            match &g.seen {
                None => g.seen = Some(look),
                Some(seen) if moved(seen, &look) > 0 => {
                    self.candidate = None;
                    g.again += 1;
                    if g.again > 2 {
                        // bleibt trotzdem so: gewollt
                        return self.keep(&k);
                    }
                    self.world.quick(&g.want);
                    g.seen = self.world.read();
                    let n = g.seen.as_ref().map_or(0, |s| moved(s, &look));
                    self.world.note(&format!("restored · once more: {n} icons"));
                    self.guard = Some(g);
                    return;
                }
                _ => {}
            }
            self.guard = Some(g);
        }
        self.keep(&k);
    }
    fn put_back(&mut self, k: &str, now: f64) {
        // der Explorer ist noch nicht bereit: beim nächsten Mal
        let Some(current) = self.world.read() else { return };
        self.due = false;
        self.candidate = None;
        let target = if self.watch { self.world.target(k, &current) } else { None };
        if let Some(want) = target.filter(|t| moved(t, &current) > 0) {
            self.world.apply(&want);
            self.world.note(&format!("restored · {} of {} icons", moved(&want, &current), current.len()));
            // läuft gerade eine Szene, wird erst danach festgehalten
            let seen = if self.world.blocked() { None } else { self.world.read() };
            self.guard = Some(Guard { want, seen, until: now + GUARD, again: 0 });
            return;
        }
        if self.watch && self.world.saved(k).is_none() {
            self.world.save(k, &current);
            self.world.note(&format!("first · {} icons", current.len()));
        }
    }
    /// Eine neue Lage gilt erst, wenn sie zweimal hintereinander so aussieht.
    fn keep(&mut self, k: &str) {
        if !self.watch {
            return;
        }
        let Some(look) = self.world.read().filter(|_| self.world.key() == k) else { return };
        let saved = self.world.saved(k);
        if self.candidate.as_ref().is_some_and(|c| !differs(c, &look)) {
            let n = saved.as_ref().map_or(look.len(), |s| moved(s, &look));
            self.world.save(k, &look);
            self.candidate = None;
            self.world.note(&format!("saved · {n} icons changed"));
            return;
        }
        self.candidate = if saved.is_some_and(|s| !differs(&s, &look)) { None } else { Some(look) };
    }
    /// Beim Abmelden: jetzt merken, wenn gerade Ruhe ist.
    fn save_now(&mut self, now: f64) {
        if !self.watch || self.world.blocked() || self.due || now - self.changed < SETTLE {
            return;
        }
        let k = self.world.key();
        let Some(look) = self.world.read().filter(|_| self.key.as_ref() == Some(&k)) else { return };
        if self.world.saved(&k).is_none_or(|s| differs(&s, &look)) {
            self.world.save(&k, &look);
        }
    }
}

// ------------------------------------------------------------------ Wohin die Symbole gehören

/// Anordnungen mit möglichst vielen der jetzigen Geräte zuerst, darin die jüngste.
fn rank(plans: Vec<(Places, HashSet<String>)>, now: &[Screen]) -> Vec<Places> {
    let mut l: Vec<(usize, Places)> = plans.into_iter().map(|(q, d)| (now.iter().filter(|s| d.contains(&s.id)).count(), q)).collect();
    l.sort_by_key(|e| std::cmp::Reverse(e.0));
    l.into_iter().map(|e| e.1).collect()
}

/// Soll-Lage in Bildpunkten: der gemerkte Stand genau dieser Anordnung, sonst der jüngste bekannte Platz auf einem
/// angeschlossenen Gerät, sonst dieselbe Gruppe auf dem Hauptbildschirm. Abgeleitete Symbole weichen aus.
fn plan(current: &BTreeMap<String, P>, exact: Option<&BTreeMap<String, P>>, history: &[Places], now: &[Screen], step: V) -> BTreeMap<String, P> {
    let space = step.x.max(step.y);
    let mut out = current.clone();
    let mut guessed: Vec<String> = Vec::new();
    let mut lost = Vec::new();
    for id in current.keys() {
        if let Some(e) = exact.and_then(|e| get(e, id)) {
            out.insert(id.clone(), *e);
            continue;
        }
        let spots: Vec<_> = history.iter().filter_map(|h| get(h, id)).collect();
        if let Some(q) = spots.iter().find_map(|q| screens::locate(q, now, space * 0.45)) {
            out.insert(id.clone(), q);
            guessed.push(id.clone());
        } else if let Some(q) = spots.first() {
            lost.push((id.clone(), (*q).clone()));
        }
    }
    if let Some(main) = screens::primary(now) {
        for (id, q) in screens::mirror(&lost, main, v(space, step.y)) {
            out.insert(id.clone(), q);
            guessed.push(id);
        }
    }
    let down = step.y;
    let area = |q: P| now.iter().find(|s| s.bounds.contains(q)).map(Screen::area);
    let edge = |q: P| area(q).map_or(0.0, |a| (q.y - a.y).min(a.bottom() - q.y));
    let mut fixed: Vec<P> = out.iter().filter(|e| !guessed.contains(e.0)).map(|e| *e.1).collect();
    guessed.sort_by(|a, b| {
        let k = |id: &String| ((edge(out[id]) / down).round(), out[id].x);
        k(a).partial_cmp(&k(b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    for id in guessed {
        let mut q = out[&id];
        let a = area(q);
        let inward = if a.is_none_or(|a| q.x < a.x + a.w / 2.0) { space } else { -space };
        let dir = if a.is_none_or(|a| q.y < a.y + a.h / 2.0) { 1.0 } else { -1.0 };
        for _ in 0..400 {
            if !fixed.iter().any(|f| (f.x - q.x).abs() < space * 0.6 && (f.y - q.y).abs() < down * 0.6) {
                break;
            }
            q.y += dir * down;
            let Some(a) = a else { continue };
            if q.y > a.bottom() - down * 0.45 || q.y < a.y + down * 0.45 {
                q.y = if dir > 0.0 { a.y + down * 0.5 } else { a.bottom() - down * 0.5 };
                q.x += inward;
                if q.x > a.right() - space * 0.45 {
                    q.x = a.x + space * 0.5;
                }
                if q.x < a.x + space * 0.45 {
                    q.x = a.right() - space * 0.5;
                }
            }
        }
        out.insert(id, q);
        fixed.push(q);
    }
    out
}

/// Auf das Raster des Explorers legen; Versatz und Abstand stammen aus den jetzigen Symbolen.
pub fn snap(items: Layout, grid: &Layout, step: V) -> Layout {
    if grid.is_empty() || step.x < 8.0 || step.y < 8.0 {
        return items;
    }
    let offset = |i: usize, s: f64| {
        let mut n: BTreeMap<i32, usize> = BTreeMap::new();
        for q in grid.values() {
            *n.entry((q[i] as f64).rem_euclid(s).round() as i32 % s.round() as i32).or_default() += 1;
        }
        let top = n.values().max().copied().unwrap_or(0);
        // bei Gleichstand der zuerst gesehene
        grid.values().map(|q| (q[i] as f64).rem_euclid(s).round() as i32 % s.round() as i32).find(|v| n[v] == top).unwrap_or(0)
    };
    let (ox, oy) = (offset(0, step.x), offset(1, step.y));
    let to = |x: i32, o: i32, s: f64| o + (((x - o) as f64 / s).round() * s).round() as i32;
    items.into_iter().map(|(id, q)| (id, [to(q[0], ox, step.x), to(q[1], oy, step.y)])).collect()
}
fn to_items(d: &Desk, centers: BTreeMap<String, P>, grid: &Layout) -> Layout {
    let items = centers.into_iter().map(|(id, c)| (id, d.item(c))).collect();
    if store::options().keep_grid {
        snap(items, grid, d.step)
    } else {
        items
    }
}
fn centers(d: &Desk, l: &Layout) -> BTreeMap<String, P> {
    l.iter().map(|(id, q)| (id.clone(), d.center(*q))).collect()
}

/// Ein Stand aus einer anderen Anordnung, übertragen auf die jetzige.
pub fn translate(from: &str, l: Layout) -> Layout {
    let now = screens::now();
    if from == store::key_of(&now) {
        return l;
    }
    let (Ok(d), old) = (Desk::open(), store::screens_of(from)) else { return l };
    if old.is_empty() || now.is_empty() {
        return l;
    }
    // der Explorer zählt ab der linken oberen Ecke aller Bildschirme
    let shift = all(old.iter().map(|s| s.bounds)).corner() - d.origin;
    let places: Places = l.iter().filter_map(|(id, q)| Some((id.clone(), screens::place(d.center(*q) + shift, &old)?))).collect();
    let grid = d.snapshot();
    to_items(&d, plan(&centers(&d, &grid), None, &[places], &now, d.step), &grid)
}

// ------------------------------------------------------------------ Der echte Desktop

#[derive(Default)]
struct Real {
    checked: Option<String>,
}
/// Merken: laufender Stand und Plätze je Gerät.
pub fn remember(key: &str, l: &Layout) {
    // ändert sich viel, bleibt der alte Stand als Schnappschuss erreichbar
    if let Some(before) = store::auto(key).filter(|b| moved(b, l) >= 3) {
        store::auto_snap(key, &before);
    }
    store::set_auto(key, l);
    if let Ok(d) = Desk::open() {
        let now = screens::now();
        store::set_places(key, &l.iter().filter_map(|(id, q)| Some((id.clone(), screens::place(d.center(*q), &now)?))).collect());
    }
}
/// Zurückstellen, je nach Einstellung sofort oder mit dem Helfer.
pub fn restore(l: &Layout) {
    let few = || Desk::open().is_ok_and(|d| moved(&fit(l, &d), &d.snapshot()) <= 12);
    if store::options().restore_mode == "robot" && few() {
        stage::play(None, Some(l), false);
    } else {
        quick(l);
    }
}
/// Auf das Raster gelegt, wenn der Explorer eines hält; früher wurden alle Plätze leicht versetzt gemerkt.
pub fn fit(l: &Layout, d: &Desk) -> Layout {
    if d.snaps() && store::options().keep_grid {
        snap(l.clone(), &d.snapshot(), d.step)
    } else {
        l.clone()
    }
}
pub fn quick(l: &Layout) {
    if let Ok(mut d) = Desk::open() {
        let _ = d.restore(l);
    }
}
impl World for Real {
    fn key(&mut self) -> String {
        let now = screens::now();
        let key = store::key_of(&now);
        if self.checked.as_ref() != Some(&key) {
            self.checked = Some(key.clone());
            store::note(&format!("displays: {}", store::describe(&key)));
            let n = store::quarantine(&key);
            if n > 0 {
                store::note(&format!("{n} arrangement(s) with wrong scaling moved to profile\\quarantaene-dpi"));
            }
            store::remember_devices(&now);
        }
        key
    }
    fn read(&mut self) -> Option<Layout> {
        Some(Desk::open().ok()?.snapshot())
    }
    fn target(&mut self, key: &str, current: &Layout) -> Option<Layout> {
        let d = Desk::open().ok()?;
        let now = screens::now();
        let exact = store::auto(key).map(|l| centers(&d, &l));
        let history = rank(store::places(), &now);
        if exact.is_none() && history.is_empty() {
            return None;
        }
        Some(to_items(&d, plan(&centers(&d, current), exact.as_ref(), &history, &now, d.step), current))
    }
    fn apply(&mut self, l: &Layout) {
        restore(l);
    }
    fn quick(&mut self, l: &Layout) {
        quick(l);
    }
    fn save(&mut self, key: &str, l: &Layout) {
        remember(key, l);
    }
    fn saved(&mut self, key: &str) -> Option<Layout> {
        store::auto(key)
    }
    fn blocked(&mut self) -> bool {
        store::pending() || scene_busy()
    }
    fn note(&mut self, text: &str) {
        store::note(&format!("keeper: {text}"));
    }
}

/// Nach einem Absturz mitten in einer Szene: Symbole und Raster zurück.
pub fn recover() -> bool {
    if scene_busy() {
        return false;
    }
    let (Some(mut l), Ok(mut d)) = (store::load_pending(), Desk::open()) else { return false };
    if l.remove("::raster").is_some_and(|s| s[0] == 1) {
        d.set_flag(super::shell::SNAP, true);
    }
    let done = d.restore(&l).is_ok();
    if done {
        store::clear_pending();
        store::note("icons put back after an interrupted scene");
    }
    done
}

struct Engine {
    keeper: Keeper<Real>,
    begun: Instant,
    snapped: Instant,
}
impl Engine {
    fn tick(&mut self) {
        let o = store::options();
        loc::choose(&o.language);
        self.keeper.watch = o.watch;
        // von einer abgestürzten Szene übrig
        if store::pending() && !scene_busy() && store::pending_age() > 10 {
            recover();
        }
        self.keeper.tick(self.begun.elapsed().as_secs_f64());
        if o.auto_snapshot_minutes > 0 && self.snapped.elapsed().as_secs() >= o.auto_snapshot_minutes as u64 * 60 && !self.keeper.world.blocked() {
            self.snapped = Instant::now();
            self.snap();
        }
    }
    fn snap(&mut self) {
        if let Some(l) = self.keeper.world.read() {
            store::auto_snap(&self.keeper.world.key(), &l);
        }
    }
    fn save_all(&mut self) {
        self.keeper.save_now(self.begun.elapsed().as_secs_f64());
        if !self.keeper.world.blocked() {
            self.snap();
        }
    }
}
static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);
// die Ansicht des Explorers bleibt in ihrem Faden, hier liegen nur Zahlen
unsafe impl Send for Engine {}

unsafe extern "system" fn window(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let with = |f: &dyn Fn(&mut Engine)| {
        if let Ok(mut e) = ENGINE.try_lock() {
            if let Some(e) = e.as_mut() {
                f(e);
            }
        }
    };
    match msg {
        WM_TIMER => with(&Engine::tick),
        WM_DISPLAYCHANGE => with(&|e| e.keeper.display_changed(e.begun.elapsed().as_secs_f64())),
        // Sperren, Abmelden, Benutzerwechsel
        WM_WTSSESSION_CHANGE if matches!(w.0 as u32, 2 | 4 | 6 | 7) && store::options().save_on_user_switch => with(&Engine::save_all),
        LEAVE if store::options().save_on_exit => with(&Engine::save_all),
        SAVE => with(&|e| {
            if let Some(l) = e.keeper.world.read() {
                store::set_snap(&e.keeper.world.key(), &l);
            }
        }),
        RESTORE => {
            if let Some(l) = store::profile(&store::key()) {
                restore(&l);
            }
        }
        WM_ENDSESSION if w.0 != 0 && store::options().save_on_shutdown => with(&Engine::save_all),
        _ => {}
    }
    DefWindowProcW(h, msg, w, l)
}

const CLASS: PCWSTR = w!("DeskKeeper.Keeper");
const LEAVE: u32 = WM_APP;
pub const SAVE: u32 = WM_APP + 1;
pub const RESTORE: u32 = WM_APP + 2;

pub fn tell(what: u32) {
    unsafe {
        if let Ok(h) = FindWindowW(CLASS, None) {
            let _ = PostMessageW(h, what, WPARAM(0), LPARAM(0));
        }
    }
}
/// Das Programm endet: noch einmal merken.
pub fn leave() {
    unsafe {
        if let Ok(h) = FindWindowW(CLASS, None) {
            let _ = SendMessageTimeoutW(h, LEAVE, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 2000, None);
        }
    }
}

/// Läuft im Hintergrund, solange es das Programm gibt. `login`: mit Windows gestartet.
pub fn serve(login: bool) {
    std::thread::spawn(move || unsafe {
        screens::real_pixels();
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // der Desktop braucht nach der Anmeldung einen Moment
        std::thread::sleep(std::time::Duration::from_secs(if login { 4 } else { 1 }));
        store::migrate();
        recover();
        let o = store::options();
        *ENGINE.lock().unwrap() = Some(Engine { keeper: Keeper::new(Real::default(), if login { o.restore_at_login } else { o.restore_at_start }), begun: Instant::now(), snapped: Instant::now() });
        let me = GetModuleHandleW(None).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(window), hInstance: me.into(), lpszClassName: CLASS, ..Default::default() });
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, CLASS, w!(""), WS_POPUP, 0, 0, 0, 0, None, None, me, None) else { return };
        let _ = WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION);
        SetTimer(h, 1, 3000, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Place;

    struct Fake {
        key: &'static str,
        icons: Layout,
        stored: BTreeMap<String, Layout>,
        busy: bool,
    }
    impl World for Fake {
        fn key(&mut self) -> String {
            self.key.into()
        }
        fn read(&mut self) -> Option<Layout> {
            Some(self.icons.clone())
        }
        fn target(&mut self, key: &str, _: &Layout) -> Option<Layout> {
            self.stored.get(key).cloned()
        }
        fn apply(&mut self, l: &Layout) {
            self.icons = l.clone();
        }
        fn quick(&mut self, l: &Layout) {
            self.icons = l.clone();
        }
        fn save(&mut self, key: &str, l: &Layout) {
            self.stored.insert(key.into(), l.clone());
        }
        fn saved(&mut self, key: &str) -> Option<Layout> {
            self.stored.get(key).cloned()
        }
        fn blocked(&mut self) -> bool {
            self.busy
        }
    }
    fn l(x: i32) -> Layout {
        [("a".to_string(), [x, 0]), ("b".to_string(), [x, 100])].into()
    }
    fn run(k: &mut Keeper<Fake>, from: f64, to: f64) {
        let mut t = from;
        while t < to {
            k.tick(t);
            t += 3.0;
        }
    }

    #[test]
    fn merkt_und_stellt_zurueck() {
        let mut k = Keeper::new(Fake { key: "breit", icons: l(0), stored: BTreeMap::new(), busy: false }, true);
        run(&mut k, 0.0, 30.0);
        assert_eq!(k.world.stored["breit"], l(0));
        // verschoben: erst nach zwei gleichen Blicken
        k.world.icons = l(300);
        k.tick(30.0);
        assert_eq!(k.world.stored["breit"], l(0));
        k.tick(33.0);
        assert_eq!(k.world.stored["breit"], l(300));
        // Bildschirm weg: Windows schiebt alles zusammen, der alte Stand bleibt unberührt
        k.world.key = "klein";
        k.world.icons = l(10);
        run(&mut k, 36.0, 60.0);
        assert_eq!(k.world.stored["breit"], l(300));
        assert_eq!(k.world.stored["klein"], l(10));
        k.world.key = "breit";
        run(&mut k, 60.0, 69.0);
        assert_eq!(k.world.icons, l(300));
        // Nachzügler: Windows mischt noch einmal
        k.world.icons = l(50);
        k.tick(69.0);
        k.tick(72.0);
        assert_eq!(k.world.icons, l(300));
        assert_eq!(k.world.stored["breit"], l(300));
        // während einer Szene nichts anfassen
        k.world.busy = true;
        k.world.icons = l(900);
        run(&mut k, 75.0, 120.0);
        assert_eq!(k.world.stored["breit"], l(300));
    }

    #[test]
    fn ausgeschaltet() {
        let mut k = Keeper::new(Fake { key: "a", icons: l(0), stored: BTreeMap::new(), busy: false }, true);
        k.watch = false;
        run(&mut k, 0.0, 60.0);
        assert!(k.world.stored.is_empty());
    }

    fn screen(id: &str, b: R, primary: bool) -> Screen {
        Screen { id: id.into(), bounds: b, primary, dpi: 96, ..Default::default() }
    }

    #[test]
    fn plaetze() {
        let wide = screen("w", r(0.0, 0.0, 3440.0, 1440.0), true);
        let q = screens::place(p(3400.0, 60.0), &[wide.clone()]).unwrap();
        assert_eq!((q.dx, q.dy, q.monitor.as_str()), (3400.0, 60.0, "w"));
        // umgesteckt: derselbe Platz auf demselben Gerät
        let right = screen("w", r(1920.0, 0.0, 3440.0, 1440.0), false);
        assert_eq!(screens::locate(&q, &[right], 10.0), Some(p(5320.0, 60.0)));
        assert_eq!(screens::locate(&q, &[screen("x", r(0.0, 0.0, 100.0, 100.0), true)], 10.0), None);
        // Gerät fehlt: die rechte Spalte bleibt rechts
        let small = screen("n", r(0.0, 0.0, 1920.0, 1080.0), true);
        let m = screens::mirror(&[("a".into(), q.clone()), ("b".into(), Place { dy: 160.0, ..q })], &small, v(100.0, 100.0));
        assert_eq!(m, vec![("a".into(), p(1875.0, 60.0)), ("b".into(), p(1875.0, 160.0))]);
    }

    #[test]
    fn abgeleitete_weichen_aus() {
        let s = [screen("w", r(0.0, 0.0, 1000.0, 1000.0), true)];
        let spot = |x: f64, y: f64| screens::place(p(x, y), &s).unwrap();
        let now: BTreeMap<String, P> = [("a".to_string(), p(500.0, 500.0)), ("b".to_string(), p(600.0, 600.0))].into();
        let exact: BTreeMap<String, P> = [("a".to_string(), p(50.0, 50.0))].into();
        let history = [Places::from([("b".to_string(), spot(50.0, 50.0))])];
        let out = plan(&now, Some(&exact), &history, &s, v(100.0, 100.0));
        assert_eq!(out["a"], p(50.0, 50.0));
        assert_eq!(out["b"], p(50.0, 150.0));
    }

    #[test]
    fn raster() {
        let grid: Layout = [("a".to_string(), [21, 2]), ("b".to_string(), [121, 102])].into();
        let out = snap([("a".to_string(), [160, 60])].into(), &grid, v(100.0, 100.0));
        assert_eq!(out["a"], [121, 102]);
    }

    #[test]
    fn schluessel() {
        let key = r"\\?\DISPLAY#GSM0001#1&1&0&UID1#{e6f07b5f}@0,0,3440,1440,1,96;1000,1440,1920,1200,0,120";
        let l = store::split(key);
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].bounds, [0, 0, 3440, 1440]);
        assert!(l[1].hardware.is_empty());
        assert!(store::describe(key).ends_with(" · 3440×1440 · 1920×1200 (125 %)"));
        assert_eq!(screens::maker(&l[0].hardware), "LG");
    }
}
