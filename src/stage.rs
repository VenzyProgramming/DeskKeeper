//! Eine Szene auf dem echten Desktop, in eigenem Prozess: Stand sichern, Bühne über den Desktop legen, Symbole bewegen,
//! am Ende alles genau an seinen Platz. Esc bricht ab; nach einem Absturz stellt der Hüter den gesicherten Stand her.

use super::geo::*;
use super::keeper::{self, NEAR};
use super::loc::t;
use super::screens::{self, Screen};
use super::shell::{class, Desk};
use super::store::{self, get, Layout};
use crate::icons;
use std::collections::{BTreeMap, HashMap};
use std::mem::size_of;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use deskkeeper_scenes::dc::{Dc, Image, Mat};
use deskkeeper_scenes::scenes as scene;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_ESCAPE};
use windows::Win32::UI::Shell::{IShellDispatch, Shell};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Soll-Lage für den Szenenprozess.
fn targets_file() -> PathBuf {
    store::folder().join("szene-ziel.json")
}

/// Was zerstört werden kann; die Namen stehen unter `w.` und `h.` in den Texten.
pub const WEAPONS: [&str; 26] = ["jericho", "nuke", "tu160", "tu22m3", "su34", "ka52", "tu95", "il76", "ac130", "shahed", "a10", "su25", "f35", "su57", "duel", "b2", "mig31", "s70", "su35", "mq9", "sr71", "vacuum", "gravity", "cat", "pug", "shepherd"];
pub const HELPERS: [&str; 6] = ["dume", "stapler", "kran", "drohnen", "chinook", "mi26"];

/// Ob gerade eine Szene beginnen darf.
pub fn ready() -> Result<(), String> {
    if keeper::scene_busy() {
        return Err(t("r.busy").into());
    }
    let d = Desk::open()?;
    if d.auto() {
        return Err(t("r.autoArrange").into());
    }
    if d.icons.is_empty() {
        return Err(t("r.noIcons").into());
    }
    Ok(())
}

/// Startet den Szenenprozess. `front`: vorher die Fenster wegräumen, danach zurückholen.
pub fn start(what: Option<&str>, targets: Option<&Layout>, front: bool) {
    let file = targets_file();
    match targets {
        Some(t) => {
            if let Ok(b) = serde_json::to_vec(t) {
                let _ = std::fs::create_dir_all(store::folder());
                let _ = crate::files::replace(&file, &b);
            }
        }
        None => drop(std::fs::remove_file(&file)),
    }
    let _ = std::fs::remove_file(end_file());
    crate::spawn(&["--scene", what.unwrap_or("back"), if front { "front" } else { "" }]);
}
/// Wie `start`, kommt aber erst zurück, wenn die Szene die Symbole hat: der Hüter soll so lange nicht weitersehen.
pub fn play(what: Option<&str>, targets: Option<&Layout>, front: bool) {
    start(what, targets, front);
    for _ in 0..40 {
        if keeper::scene_busy() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
/// Wie die letzte Szene ausging.
fn end_file() -> PathBuf {
    store::folder().join("szene-ende.txt")
}
pub fn ended() -> Option<String> {
    let t = std::fs::read_to_string(end_file()).ok()?;
    let _ = std::fs::remove_file(end_file());
    Some(t)
}

// ------------------------------------------------------------------ Szene vorbereiten

fn far(a: &[i32; 2], b: &[i32; 2]) -> bool {
    (a[0] - b[0]).abs() >= NEAR || (a[1] - b[1]).abs() >= NEAR
}
/// Wohin am Ende: was nur leicht verrutscht ist, bleibt.
fn finals(before: &Layout, targets: &Layout) -> Layout {
    before.iter().map(|(id, q)| (id.clone(), *get(targets, id).filter(|t| far(t, q)).unwrap_or(q))).collect()
}
/// Nur leicht verrutscht: gleich zurück, dafür fährt niemand.
fn nudges(before: &Layout, targets: &Layout) -> Layout {
    before.iter().filter_map(|(id, q)| get(targets, id).filter(|t| *t != q && !far(t, q)).map(|t| (id.clone(), *t))).collect()
}

fn choose(c: &store::Choice) {
    let helper = scene::HELPERS_ALL.iter().find(|h| **h == c.helper).cloned().unwrap_or_else(|| scene::HELPERS_DUME.into());
    scene::HELPERS_CURRENT.set(helper);
    if let Some(s) = scene::ART_SKINS.iter().find(|s| s.id == c.skin) {
        scene::ART_CURRENT.set(s.clone());
    }
}

fn build(d: &Desk, homes: &HashMap<String, P>, all: &[Screen], main: &Screen, what: Option<&str>) -> scene::Scene {
    let icons: Vec<scene::IconInfo> = d.icons.iter().map(|i| scene::IconInfo { id: i.id.clone(), name: i.name.clone(), center: i.center }).collect();
    let bounds: Vec<R> = all.iter().map(|s| s.bounds).collect();
    let k = main.dpi as f64 / 96.0;
    let attack = what.filter(|w| scene::ATTACKS_ALL.iter().any(|a| a == w));
    let mut s = scene::Scene::new(&icons, homes, d.icon_size, &bounds, main.bounds, what.is_some(), 64.0 * k, what == Some("nuke"), false, attack);
    // getragene Symbole zeichnet die Bühne selbst, in der Größe der Ansicht
    let px = (d.view_size() as f64 * k).round() as i32;
    s.carried_size = px as f64;
    s.images = d.icons.iter().filter_map(|i| Some((i.id.clone(), image(&i.id, px)?))).collect();
    s
}
fn image(id: &str, px: i32) -> Option<Image> {
    let c = icons::of_item(id, px)?;
    Some(Image::premultiplied(c.size[0] as i32, c.size[1] as i32, c.pixels.iter().flat_map(|p| p.to_array()).collect()))
}

// ------------------------------------------------------------------ Symbole bewegen

/// Der Explorer lässt sich Zeit: eigener Faden, der immer nur den neuesten Stand weitergibt.
struct Mover {
    to: Option<mpsc::Sender<Vec<(String, P)>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Mover {
    fn new(stash: P, room: f64) -> Mover {
        let (to, rx) = mpsc::channel::<Vec<(String, P)>>();
        let thread = std::thread::spawn(move || {
            screens::real_pixels();
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            let Ok(d) = Desk::open() else { return };
            let mut asked = false;
            while let Ok(first) = rx.recv() {
                let mut m: BTreeMap<String, P> = first.into_iter().collect();
                rx.try_iter().for_each(|l| m.extend(l));
                let l: Vec<(String, P)> = m.into_iter().collect();
                d.shift(&l);
                if let Some((id, _)) = l.iter().find(|e| !asked && e.1 == stash) {
                    asked = true;
                    if let Some(q) = d.now(id).filter(|q| (*q - stash).len() > room) {
                        store::note(&format!("Explorer refused the spot outside the screens: {:.0},{:.0}", q.x, q.y));
                    }
                }
                std::thread::sleep(Duration::from_millis(12));
            }
        });
        Mover { to: Some(to), thread: Some(thread) }
    }
    fn send(&self, l: Vec<(String, P)>) {
        if let Some(t) = &self.to {
            let _ = t.send(l);
        }
    }
    fn end(&mut self) {
        self.to = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
impl Drop for Mover {
    fn drop(&mut self) {
        self.end();
    }
}

// ------------------------------------------------------------------ Bühne

static ABORT: AtomicBool = AtomicBool::new(false);
/// Direkt über dem Desktop bleiben; sonst liegt die Bühne vor den weggeräumten Fenstern.
static LOW: AtomicBool = AtomicBool::new(true);

/// Einfügestelle über der obersten Desktop-Ebene.
fn above_desktop(me: HWND) -> HWND {
    unsafe {
        let mut h = GetTopWindow(None).unwrap_or_default();
        while !h.is_invalid() {
            if h != me && IsWindowVisible(h).as_bool() && matches!(class(h).as_str(), "Progman" | "WorkerW") {
                let mut up = GetWindow(h, GW_HWNDPREV).unwrap_or_default();
                while up == me && !up.is_invalid() {
                    up = GetWindow(up, GW_HWNDPREV).unwrap_or_default();
                }
                return if up.is_invalid() { HWND_TOP } else { up };
            }
            h = GetWindow(h, GW_HWNDNEXT).unwrap_or_default();
        }
    }
    HWND_BOTTOM
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => ABORT.store(true, Relaxed),
        WM_CLOSE | WM_DISPLAYCHANGE => ABORT.store(true, Relaxed),
        WM_WINDOWPOSCHANGING if LOW.load(Relaxed) => {
            let p = &mut *(lp.0 as *mut WINDOWPOS);
            p.hwndInsertAfter = above_desktop(h);
            p.flags &= !SWP_NOZORDER;
        }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    LRESULT(0)
}

struct Stage {
    h: HWND,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u8,
    area: R,
    /// Was gerade zu sehen ist.
    seen: Option<[i32; 4]>,
    half: bool,
}
/// Zeilen schreiben mehrere Fäden, jeder seine eigenen.
struct Pixels(*mut u8);
unsafe impl Sync for Pixels {}

fn join(a: Option<[i32; 4]>, b: Option<[i32; 4]>) -> Option<[i32; 4]> {
    match (a, b) {
        (Some(a), Some(b)) => Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]),
        (a, b) => a.or(b),
    }
}

impl Stage {
    fn new(area: R, low: bool) -> Option<Stage> {
        LOW.store(low, Relaxed);
        let (w, h) = (area.w as i32, area.h as i32);
        unsafe {
            let me = GetModuleHandleW(None).unwrap_or_default();
            const CLASS: PCWSTR = w!("DeskKeeper.Scene");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: me.into(), lpszClassName: CLASS, ..Default::default() });
            let win = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, CLASS, w!("DeskKeeper Scene"), WS_POPUP, area.x as i32, area.y as i32, w, h, None, None, me, None).ok()?;
            let head = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(None, &BITMAPINFO { bmiHeader: head, ..Default::default() }, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            let dc = CreateCompatibleDC(None);
            SelectObject(dc, bmp);
            let mut s = Stage { h: win, dc, bmp, bits: bits as *mut u8, area, seen: None, half: false };
            s.put(None);
            let _ = ShowWindow(win, SW_SHOWNA);
            s.lift();
            let _ = RegisterHotKey(win, 1, MOD_NOREPEAT, VK_ESCAPE.0 as u32);
            Some(s)
        }
    }
    fn lift(&self) {
        let after = if LOW.load(Relaxed) { above_desktop(self.h) } else { HWND_TOP };
        unsafe {
            let _ = SetWindowPos(self.h, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
    /// Auf den Bildschirm, nur soweit sich etwas geändert hat.
    fn put(&mut self, dirty: Option<[i32; 4]>) {
        let (at, size) = (POINT { x: self.area.x as i32, y: self.area.y as i32 }, SIZE { cx: self.area.w as i32, cy: self.area.h as i32 });
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let part = dirty.map(|d| RECT { left: d[0], top: d[1], right: d[2], bottom: d[3] });
        let zero = POINT::default();
        let info = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            pptDst: &at,
            psize: &size,
            hdcSrc: self.dc,
            pptSrc: &zero,
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: part.as_ref().map_or(std::ptr::null(), |p| p),
            ..Default::default()
        };
        unsafe {
            let _ = GdiFlush();
            let _ = UpdateLayeredWindowIndirect(self.h, &info);
        }
    }
    fn draw(&mut self, scene: &scene::Scene, t: f64) {
        let begun = Instant::now();
        let (w, h) = (self.area.w as i32, self.area.h as i32);
        let dc = Dc::new();
        let k = if self.half { 2 } else { 1 };
        dc.push_transform(Mat::shift(-self.area.x, -self.area.y).then(Mat::scale(1.0 / k as f64, 1.0 / k as f64)));
        scene.draw(&dc, t);
        dc.pop();
        let cut = |a: [i32; 4]| Some([(a[0] * k).max(0), (a[1] * k).max(0), (a[2] * k).min(w / k * k), (a[3] * k).min(h / k * k)]).filter(|a| a[0] < a[2] && a[1] < a[3]);
        let now = dc.area().and_then(cut);
        let Some(d) = join(self.seen, now) else { return };
        // gerade Kanten, damit sich ganze Punkte ergeben
        let d = if self.half { [d[0] & !1, d[1] & !1, (d[2] + 1 & !1).min(w & !1), (d[3] + 1 & !1).min(h & !1)] } else { d };
        if self.half {
            coarse(&dc, d, self.bits, w);
        } else {
            paint(&dc, d, self.bits, w);
        }
        self.put(Some(d));
        self.seen = now;
        // bei sehr viel Feuer mit halber Auflösung
        let ms = begun.elapsed().as_millis();
        self.half = if self.half { ms > 9 } else { ms > 45 };
    }
}
/// Rechnet das Rechteck aus und schreibt es in der Farbfolge von Windows.
fn paint(dc: &Dc, d: [i32; 4], bits: *mut u8, w: i32) {
    let out = Pixels(bits);
    let out = &out;
    dc.render(d, |y, row| unsafe {
        let to = out.0.add(((y * w + d[0]) * 4) as usize);
        for (i, c) in row.chunks_exact(4).enumerate() {
            (to.add(i * 4) as *mut [u8; 4]).write([c[2], c[1], c[0], c[3]]);
        }
    });
}
/// Wie `paint`, ein gerechneter Punkt für vier.
fn coarse(dc: &Dc, d: [i32; 4], bits: *mut u8, w: i32) {
    let out = Pixels(bits);
    let out = &out;
    dc.render(d.map(|x| x / 2), |y, row| unsafe {
        for line in 0..2 {
            let to = out.0.add((((y * 2 + line) * w + d[0]) * 4) as usize);
            for (i, c) in row.chunks_exact(4).enumerate() {
                let n = row.get(i * 4 + 4..i * 4 + 8).unwrap_or(c);
                let mid = |k: usize| ((c[k] as u16 + n[k] as u16) / 2) as u8;
                (to.add(i * 8) as *mut [u8; 8]).write([c[2], c[1], c[0], c[3], mid(2), mid(1), mid(0), mid(3)]);
            }
        }
    });
}
impl Drop for Stage {
    fn drop(&mut self) {
        unsafe {
            let _ = UnregisterHotKey(self.h, 1);
            let _ = DestroyWindow(self.h);
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bmp);
        }
    }
}

fn shell(undo: bool) {
    unsafe {
        if let Ok(s) = CoCreateInstance::<_, IShellDispatch>(&Shell, None, CLSCTX_ALL) {
            let _ = if undo { s.UndoMinimizeALL() } else { s.MinimizeAll() };
        }
    }
}
fn pump() {
    let mut m = MSG::default();
    unsafe {
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

// ------------------------------------------------------------------ Ablauf

pub fn run(args: &[String]) {
    let what = args.first().map(String::as_str).filter(|w| *w != "back");
    let front = args.iter().any(|a| a == "front");
    screens::real_pixels();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let targets: Option<Layout> = std::fs::read(targets_file()).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let _ = std::fs::remove_file(targets_file());
    store::note(&format!("scene: {} targets={}", what.unwrap_or("back"), targets.as_ref().map_or(0, BTreeMap::len)));
    if let Err(e) = ready() {
        store::note(&format!("scene refused: {e}"));
        let _ = std::fs::write(end_file(), e);
        return;
    }
    let _lock = unsafe { CreateMutexW(None, true, keeper::SCENE) };
    let end = perform(what, targets, front);
    store::note(&match &end {
        Ok(t) => format!("scene: {t}"),
        Err(e) => format!("scene failed: {e}"),
    });
    if front {
        let _ = std::fs::write(end_file(), end.unwrap_or_else(|e| e));
    }
}

fn perform(what: Option<&str>, targets: Option<Layout>, front: bool) -> Result<String, String> {
    let mut d = Desk::open()?;
    let targets = targets.map(|t| keeper::fit(&t, &d));
    let mut before = d.snapshot();
    let save = |l: &Layout, d: &Desk| {
        let mut l = l.clone();
        l.insert("::raster".into(), [d.snaps() as i32, 0]);
        store::set_pending(&l);
    };
    save(&before, &d);
    let done = |t: &str| {
        store::clear_pending();
        Ok(t.to_string())
    };
    let mut nudged = 0;
    if let Some(t) = targets.as_ref().filter(|_| what.is_none()) {
        let near = nudges(&before, t);
        if !near.is_empty() {
            let set = d.restore(&near);
            nudged = near.len();
            drop(d);
            set.inspect_err(|_| store::clear_pending())?;
            d = Desk::open()?;
            before = d.snapshot();
        }
    }
    let last = targets.as_ref().map_or_else(|| before.clone(), |t| if what.is_none() { finals(&before, t) } else { before.iter().map(|(id, q)| (id.clone(), *get(t, id).unwrap_or(q))).collect() });
    let homes: HashMap<String, P> = last.iter().map(|(id, q)| (id.clone(), d.center(*q))).collect();
    let all = screens::now();
    let Some(main) = screens::primary(&all) else {
        store::clear_pending();
        return Err(t("r.noScreen").into());
    };
    let area = self::all(all.iter().map(|s| s.bounds));
    choose(&store::choice());
    let made = catch_unwind(AssertUnwindSafe(|| build(&d, &homes, &all, main, what)));
    let Ok(scene) = made else {
        store::clear_pending();
        return Err(t("r.failed").into());
    };
    if what.is_none() && scene.duration < 0.6 {
        return done(t(if nudged > 0 { "m.restored" } else { "r.inPlace" }));
    }
    let cleared = front && !d.in_front;
    if cleared {
        shell(false);
        std::thread::sleep(Duration::from_millis(400));
    }
    // mit Raster nimmt der Explorer die Warteposition außerhalb nicht an
    d.free();
    store::note(&format!("scene runs: {:.1} s, {} icons", scene.duration, d.icons.len()));
    let aborted = catch_unwind(AssertUnwindSafe(|| show(&scene, area, &d, !cleared)));
    let cancelled = aborted.as_ref().is_ok_and(|a| *a);
    // Zerstörung abgebrochen: Ausgangslage; Zurückstellen abgebrochen: gleich ans Ziel
    let to = if aborted.is_err() || cancelled && what.is_some() { &before } else { &last };
    let mut set = d.restore(to);
    if set.is_err() {
        std::thread::sleep(Duration::from_millis(1500));
        set = Desk::open().and_then(|mut d| d.restore(to));
    }
    drop(d);
    if cleared {
        std::thread::sleep(Duration::from_millis(150));
        shell(true);
    }
    set?;
    store::clear_pending();
    if aborted.is_err() {
        return Err(t("r.crashed").into());
    }
    Ok(t(match (cancelled, what.is_some()) {
        (true, true) => "r.aborted",
        (false, true) => "r.done",
        _ => "r.placed",
    })
    .into())
}

/// Spielt bis zum Ende; wahr: abgebrochen.
fn show(scene: &scene::Scene, area: R, d: &Desk, low: bool) -> bool {
    let Some(mut stage) = Stage::new(area, low) else { return true };
    // dort warten verbrannte und getragene Symbole, unter allen Bildschirmen
    let stash = p(area.x + d.icon_size * 2.0, area.bottom() + d.icon_size * 30.0);
    let mover = Mover::new(stash, d.icon_size);
    let begun = Instant::now();
    let (mut moved, mut lifted) = (-1.0, 0.0);
    let mut at: HashMap<String, P> = HashMap::new();
    loop {
        pump();
        let t = begun.elapsed().as_secs_f64();
        if ABORT.load(Relaxed) {
            return true;
        }
        if t >= scene.duration {
            return false;
        }
        if t - lifted > 1.0 {
            lifted = t;
            if low {
                stage.lift();
            }
        }
        stage.draw(scene, t);
        if t - moved >= 1.0 / 30.0 {
            moved = t;
            let mut changed = Vec::new();
            for i in &scene.icons {
                // unterwegs zeichnet die Bühne das Symbol, das echte wartet außerhalb
                let here = scene.icon_at(&i.id, t).filter(|q| scene.resting(&i.id, *q) && !scene.drawn_only(&i.id, t) && area.contains(*q));
                let q = here.unwrap_or(stash);
                if at.get(&i.id).is_none_or(|o| (*o - q).len2() > 0.25) {
                    at.insert(i.id.clone(), q);
                    changed.push((i.id.clone(), q));
                }
            }
            if !changed.is_empty() {
                mover.send(changed);
            }
        }
        // ein Bild je Bildwechsel
        if unsafe { DwmFlush() }.is_err() {
            std::thread::sleep(Duration::from_millis(15));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_was_wirklich_woanders_liegt() {
        let l = |v: &[(&str, [i32; 2])]| v.iter().map(|(k, q)| (k.to_string(), *q)).collect::<Layout>();
        let before = l(&[("A", [0, 0]), ("b", [100, 0]), ("c", [500, 0]), ("neu", [7, 7])]);
        let to = l(&[("a", [10, 0]), ("b", [100, 0]), ("c", [900, 0]), ("weg", [1, 1])]);
        assert_eq!(nudges(&before, &to), l(&[("A", [10, 0])]));
        assert_eq!(finals(&before, &to), l(&[("A", [0, 0]), ("b", [100, 0]), ("c", [900, 0]), ("neu", [7, 7])]));
    }

    #[test]
    fn alle_szenen_bekannt() {
        for id in WEAPONS.iter().skip(2) {
            assert!(scene::ATTACKS_ALL.iter().any(|a| a == id), "{id}");
        }
        assert_eq!(WEAPONS.len(), scene::ATTACKS_ALL.len() + 2);
        assert!(HELPERS.iter().all(|h| scene::HELPERS_ALL.iter().any(|a| a == h)) && HELPERS.len() == scene::HELPERS_ALL.len());
    }

    #[test]
    fn halbe_aufloesung_deckt_dieselbe_flaeche() {
        let dc = Dc::new();
        let red = deskkeeper_scenes::dc::Brush::hex("#FF0000");
        dc.push_transform(Mat::scale(0.5, 0.5));
        dc.draw_rectangle(Some(&red), None, r(4.0, 4.0, 8.0, 8.0));
        let mut px = vec![0u8; 20 * 20 * 4];
        coarse(&dc, [0, 0, 20, 20], px.as_mut_ptr(), 20);
        let at = |x: usize, y: usize| &px[(y * 20 + x) * 4..][..4];
        assert_eq!(at(5, 5), [0, 0, 255, 255]);
        assert_eq!(at(10, 11), [0, 0, 255, 255]);
        assert_eq!(at(2, 5), [0, 0, 0, 0]);
        assert_eq!(at(13, 5), [0, 0, 0, 0]);
    }

    /// Jede Szene einmal ganz durchspielen, ohne Fenster: nichts stürzt ab, am Ende liegt alles an seinem Platz.
    #[test]
    fn jede_szene_endet_am_platz() {
        let s = p(3440.0, 1440.0);
        let icons: Vec<scene::IconInfo> = (0..33).map(|i| scene::IconInfo { id: format!("i{i}"), name: format!("Symbol {i}"), center: p(80.0 + (i / 8) as f64 * 152.0, 80.0 + (i % 8) as f64 * 122.0) }).collect();
        let homes: HashMap<String, P> = icons.iter().map(|i| (i.id.clone(), i.center)).collect();
        let screen = r(0.0, 0.0, s.x, s.y);
        for id in &WEAPONS {
            let attack = scene::ATTACKS_ALL.iter().find(|a| a == id).map(|a| a.as_str());
            let scene = scene::Scene::new(&icons, &homes, 88.0, &[screen], screen, true, 64.0, *id == "nuke", false, attack);
            let mut t = 0.0;
            while t < scene.duration {
                let dc = Dc::new();
                scene.draw(&dc, t);
                t += 0.4;
            }
            for i in &icons {
                assert_eq!(scene.icon_at(&i.id, scene.duration), Some(i.center), "{id} {}", i.id);
            }
        }
    }
}
