//! Angeschlossene Bildschirme: Gerät, Lage in echten Bildpunkten, Skalierung.

use super::geo::*;
use super::loc::{self, t};
use super::store::Place;
use std::collections::BTreeMap;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_DIGITIZER};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
#[repr(u8)]
pub enum Kind {
    #[default]
    Monitor,
    Laptop,
    Tablet,
    Phone,
    Tv,
    Wireless,
    Virtual,
}
impl Kind {
    pub fn from(n: i64) -> Kind {
        use Kind::*;
        [Monitor, Laptop, Tablet, Phone, Tv, Wireless, Virtual].get(n as usize).copied().unwrap_or_default()
    }
    pub fn name(self) -> &'static str {
        t(["kind.Monitor", "kind.Laptop", "kind.Tablet", "kind.Phone", "kind.TV", "kind.Wireless", "kind.Virtual"][self as usize])
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Screen {
    /// Bleibt gleich, auch wenn das Gerät umgesteckt wird.
    pub id: String,
    pub hardware: String,
    pub bounds: R,
    /// Ohne Taskleiste; leer, wenn unbekannt.
    pub work: R,
    pub primary: bool,
    pub dpi: i32,
    pub number: i64,
    pub maker: String,
    pub model: String,
    pub kind: Kind,
    /// Zoll, 0 = unbekannt.
    pub diagonal: f64,
    pub native: (i32, i32),
}
impl Screen {
    pub fn area(&self) -> R {
        if self.work.is_empty() {
            self.bounds
        } else {
            self.work
        }
    }
    pub fn label(&self) -> String {
        let model = if !self.model.is_empty() {
            &self.model
        } else if self.maker != BUILT_IN {
            &self.maker
        } else {
            ""
        };
        let mut s = self.kind.name().to_string();
        if !model.is_empty() {
            s += &format!(" · {model}");
        }
        s += &format!(" · {:.0}×{:.0}", self.bounds.w, self.bounds.h);
        if self.diagonal > 0.0 {
            s += &format!(" · {}″", format!("{:.1}", self.diagonal).trim_end_matches(".0").replace('.', if loc::lang() == 1 { "." } else { "," }));
        }
        s
    }
}

/// So steht ein eingebauter Bildschirm in den gespeicherten Daten.
const BUILT_IN: &str = "Встроенный";

/// Echte Bildpunkte für alles, was dieser Faden abfragt.
pub fn real_pixels() {
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

struct Target {
    gdi: String,
    bounds: R,
    path: String,
    name: String,
    tech: i32,
    native: (i32, i32),
}
fn wide(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|c| *c == 0).unwrap_or(s.len())])
}
fn header<T>(kind: DISPLAYCONFIG_DEVICE_INFO_TYPE, adapter: windows::Win32::Foundation::LUID, id: u32) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
    DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: kind, size: size_of::<T>() as u32, adapterId: adapter, id }
}

/// Anzeigewege nach Ausgang; beim Duplizieren hängen zwei Geräte an einem, ihre Kennungen verbindet ein „+“.
fn targets() -> Vec<Target> {
    let mut by: BTreeMap<String, Vec<Target>> = BTreeMap::new();
    unsafe {
        let (mut np, mut nm) = (0, 0);
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm).is_err() {
            return Vec::new();
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut np, paths.as_mut_ptr(), &mut nm, modes.as_mut_ptr(), None).is_err() {
            return Vec::new();
        }
        for w in &paths[..np as usize] {
            let (sa, si, ta, ti) = (w.sourceInfo.adapterId, w.sourceInfo.id, w.targetInfo.adapterId, w.targetInfo.id);
            let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME { header: header::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, sa, si), ..Default::default() };
            let mut target = DISPLAYCONFIG_TARGET_DEVICE_NAME { header: header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, ta, ti), ..Default::default() };
            let mut best = DISPLAYCONFIG_TARGET_PREFERRED_MODE { header: header::<DISPLAYCONFIG_TARGET_PREFERRED_MODE>(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_PREFERRED_MODE, ta, ti), ..Default::default() };
            if DisplayConfigGetDeviceInfo(&mut source.header) != 0 || DisplayConfigGetDeviceInfo(&mut target.header) != 0 {
                continue;
            }
            let path = wide(&target.monitorDevicePath);
            if path.is_empty() {
                continue;
            }
            let native = if DisplayConfigGetDeviceInfo(&mut best.header) == 0 { (best.width as i32, best.height as i32) } else { (0, 0) };
            let mode = modes[..nm as usize].get(w.sourceInfo.Anonymous.modeInfoIdx as usize).filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE);
            let bounds = mode.map_or(R::default(), |m| {
                let s = m.Anonymous.sourceMode;
                r(s.position.x as f64, s.position.y as f64, s.width as f64, s.height as f64)
            });
            let gdi = wide(&source.viewGdiDeviceName);
            by.entry(gdi.to_lowercase()).or_default().push(Target { gdi, bounds, path, name: wide(&target.monitorFriendlyDeviceName).trim().into(), tech: target.outputTechnology.0, native });
        }
    }
    by.into_values()
        .map(|mut l| {
            l.sort_by(|a, b| a.path.cmp(&b.path));
            let join = |f: fn(&Target) -> &str, with: &str| l.iter().map(f).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(with);
            Target {
                bounds: l.iter().map(|t| t.bounds).find(|b| !b.is_empty()).unwrap_or_default(),
                path: join(|t| &t.path, "+"),
                name: join(|t| &t.name, " + "),
                tech: l[0].tech,
                native: (l.iter().map(|t| t.native.0).min().unwrap_or(0), l.iter().map(|t| t.native.1).min().unwrap_or(0)),
                gdi: l[0].gdi.clone(),
            }
        })
        .collect()
}

unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
    let mut i = MONITORINFOEXW::default();
    i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(m, &mut i.monitorInfo).as_bool() {
        let (mut x, mut y) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        (*(l.0 as *mut Vec<(MONITORINFOEXW, u32)>)).push((i, x.max(1)));
    }
    BOOL(1)
}

/// Alle Bildschirme, jetzt.
pub fn now() -> Vec<Screen> {
    real_pixels();
    let mut raw: Vec<(MONITORINFOEXW, u32)> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut raw as *mut _ as isize));
    }
    let ways = targets();
    let touch = unsafe { GetSystemMetrics(SM_DIGITIZER) } & 5 != 0;
    let of = |q: RECT| r(q.left as f64, q.top as f64, (q.right - q.left) as f64, (q.bottom - q.top) as f64);
    let mut list: Vec<Screen> = raw
        .iter()
        .map(|(i, dpi)| {
            let gdi = wide(&i.szDevice);
            let (mut bounds, mut work) = (of(i.monitorInfo.rcMonitor), of(i.monitorInfo.rcWork));
            // der Anzeigemodus nennt immer echte Bildpunkte
            let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            if unsafe { EnumDisplaySettingsW(PCWSTR(i.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut mode) }.as_bool() && mode.dmPelsWidth > 0 && mode.dmPelsHeight > 0 {
                let at = unsafe { mode.Anonymous1.Anonymous2.dmPosition };
                let real = r(at.x as f64, at.y as f64, mode.dmPelsWidth as f64, mode.dmPelsHeight as f64);
                if real != bounds && !bounds.is_empty() {
                    let (fx, fy) = (real.w / bounds.w, real.h / bounds.h);
                    work = r(real.x + (work.x - bounds.x) * fx, real.y + (work.y - bounds.y) * fy, work.w * fx, work.h * fy);
                    bounds = real;
                }
            }
            // beim Duplizieren heißen Ausgang und Bildschirm verschieden, dann zählt die Lage
            let way = ways
                .iter()
                .find(|t| t.gdi.eq_ignore_ascii_case(&gdi))
                .or_else(|| ways.iter().find(|t| !t.bounds.is_empty() && (t.bounds.x - bounds.x).abs() < 1.0 && (t.bounds.y - bounds.y).abs() < 1.0))
                .or_else(|| ways.first().filter(|_| ways.len() == 1 && raw.len() == 1));
            let hardware = way.map_or(String::new(), |t| t.path.clone());
            let device = if hardware.is_empty() { attached(&i.szDevice) } else { Some(hardware.clone()) };
            let diagonal = way.map_or(0.0, |t| inches(&t.path));
            let digits = gdi.len() - gdi.trim_end_matches(|c: char| c.is_ascii_digit()).len();
            Screen {
                maker: device.as_deref().map(maker).unwrap_or_default(),
                id: device.unwrap_or_else(|| format!("{gdi}|{}x{}", bounds.w as i32, bounds.h as i32)),
                model: way.map_or(String::new(), |t| t.name.clone()),
                kind: classify(way.map_or(0, |t| t.tech), diagonal, bounds, touch),
                native: way.map_or((0, 0), |t| t.native),
                number: gdi[gdi.len() - digits..].parse().unwrap_or(0),
                primary: i.monitorInfo.dwFlags & 1 != 0,
                dpi: *dpi as i32,
                hardware,
                bounds,
                work,
                diagonal,
            }
        })
        .collect();
    // Nummern fortlaufend ab 1
    let mut order: Vec<usize> = (0..list.len()).collect();
    order.sort_by(|a, b| list[*a].number.cmp(&list[*b].number).then(list[*a].bounds.x.total_cmp(&list[*b].bounds.x)));
    for (n, i) in order.into_iter().enumerate() {
        list[i].number = n as i64 + 1;
    }
    for i in 0..list.len() {
        let id = list[i].id.clone();
        let same: Vec<usize> = (0..list.len()).filter(|j| list[*j].id == id).collect();
        if same.len() > 1 {
            same.iter().enumerate().for_each(|(n, j)| list[*j].id = format!("{id}#{n}"));
        }
    }
    list
}
pub fn primary(all: &[Screen]) -> Option<&Screen> {
    all.iter().find(|s| s.primary).or(all.first())
}

fn attached(gdi: &[u16]) -> Option<String> {
    for i in 0..64 {
        let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        if !unsafe { EnumDisplayDevicesW(PCWSTR(gdi.as_ptr()), i, &mut d, 1) }.as_bool() {
            return None;
        }
        let id = wide(&d.DeviceID);
        if d.StateFlags & 1 != 0 && !id.is_empty() {
            return Some(id);
        }
    }
    None
}

fn classify(tech: i32, inches: f64, b: R, touch: bool) -> Kind {
    let upright = b.h > b.w;
    match tech as u32 {
        0x8000_0000 | 11 | 13 => {
            if touch && (inches > 0.0 && inches <= 13.6 || upright) {
                Kind::Tablet
            } else {
                Kind::Laptop
            }
        }
        t @ 15..=17 => match inches {
            d if d > 0.0 && d < 7.6 => Kind::Phone,
            d if (7.6..=13.6).contains(&d) => Kind::Tablet,
            d if d <= 0.0 && upright => {
                if b.h / b.w.max(1.0) > 1.7 {
                    Kind::Phone
                } else {
                    Kind::Tablet
                }
            }
            _ if t == 15 => Kind::Wireless,
            _ => Kind::Virtual,
        },
        5 if inches >= 39.0 => Kind::Tv,
        _ => Kind::Monitor,
    }
}

/// Bildgröße, wie das Gerät sie meldet.
fn inches(path: &str) -> f64 {
    let parts: Vec<&str> = path.split('#').collect();
    let (Some(a), Some(b)) = (parts.get(1), parts.get(2)) else { return 0.0 };
    let key = HSTRING::from(format!(r"SYSTEM\CurrentControlSet\Enum\DISPLAY\{a}\{b}\Device Parameters"));
    let mut raw = [0u8; 1024];
    let mut size = raw.len() as u32;
    let got = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &key, windows::core::w!("EDID"), RRF_RT_REG_BINARY, None, Some(raw.as_mut_ptr().cast()), Some(&mut size)) };
    if got.is_err() || size < 23 || raw[21] == 0 || raw[22] == 0 {
        return 0.0;
    }
    (raw[21] as f64).hypot(raw[22] as f64) / 2.54
}

pub fn maker(device: &str) -> String {
    let code: String = device.split('#').nth(1).filter(|c| c.len() >= 3).map(|c| c.chars().take(3).collect::<String>().to_uppercase()).unwrap_or_default();
    match code.as_str() {
        "GSM" => "LG",
        "SAM" | "SEC" => "Samsung",
        "DEL" => "Dell",
        "AUS" => "ASUS",
        "ACR" => "Acer",
        "BNQ" => "BenQ",
        "HWP" | "HPN" => "HP",
        "LEN" => "Lenovo",
        "PHL" => "Philips",
        "GBT" => "Gigabyte",
        "VSC" => "ViewSonic",
        "IVM" => "iiyama",
        "EIZ" | "ENC" => "EIZO",
        "SNY" => "Sony",
        "HSD" | "HKC" => "HKC",
        "XMI" => "Xiaomi",
        "HUA" | "HWV" => "Huawei",
        "MEI" => "Panasonic",
        "BOE" | "AUO" | "CMN" | "LGD" | "SDC" | "SHP" | "IVO" | "CSO" | "NCP" | "CEC" => BUILT_IN,
        _ => return code,
    }
    .into()
}

// ------------------------------------------------------------------ Plätze

/// Auf welchem Gerät ein Symbol liegt und wo dort.
pub fn place(center: P, all: &[Screen]) -> Option<Place> {
    let s = all.iter().find(|s| s.bounds.contains(center)).or_else(|| all.iter().min_by(|a, b| a.bounds.away(center).total_cmp(&b.bounds.away(center))))?;
    let d = center - s.bounds.corner();
    Some(Place { monitor: s.id.clone(), dx: d.x, dy: d.y, fx: d.x / s.bounds.w, fy: d.y / s.bounds.h, w: s.bounds.w, h: s.bounds.h, dpi: s.dpi })
}

/// Umgekehrt, wenn das Gerät angeschlossen ist; in anderer Auflösung anteilig.
pub fn locate(q: &Place, all: &[Screen], margin: f64) -> Option<P> {
    let b = all.iter().find(|s| s.id == q.monitor)?.bounds;
    let same = (b.w - q.w).abs() < 1.0 && (b.h - q.h).abs() < 1.0;
    let (x, y) = if same { (q.dx, q.dy) } else { (q.fx * b.w, q.fy * b.h) };
    Some(p(b.x + hold(x, margin, b.w - margin), b.y + hold(y, margin, b.h - margin)))
}

/// Symbole eines fehlenden Bildschirms auf einen anderen: Nachbarn bleiben beisammen, jede Gruppe richtet sich
/// an der Kante aus, der sie am nächsten lag.
pub fn mirror(items: &[(String, Place)], s: &Screen, step: V) -> Vec<(String, P)> {
    let (b, area) = (s.bounds, s.area());
    let margin = step.x.min(step.y) * 0.45;
    let mut out = Vec::new();
    let mut sources: Vec<&str> = items.iter().map(|i| i.1.monitor.as_str()).collect();
    sources.sort();
    sources.dedup();
    for source in sources {
        let list: Vec<&(String, Place)> = items.iter().filter(|i| i.1.monitor == source).collect();
        let first = &list[0].1;
        let known = |d: i32| if d > 0 { d as f64 } else { 96.0 };
        let k = known(s.dpi) / known(first.dpi);
        let (w, h) = (if first.w > 0.0 { first.w } else { b.w / k }, if first.h > 0.0 { first.h } else { b.h / k });
        let (nx, ny) = (step.x / k * 1.6, step.y / k * 1.6);
        let mut group: Vec<usize> = (0..list.len()).collect();
        for i in 0..list.len() {
            for j in i + 1..list.len() {
                if (list[i].1.dx - list[j].1.dx).abs() <= nx && (list[i].1.dy - list[j].1.dy).abs() <= ny {
                    let (a, z) = (group[i], group[j]);
                    group.iter_mut().filter(|g| **g == a).for_each(|g| *g = z);
                }
            }
        }
        for g in 0..list.len() {
            let members: Vec<_> = (0..list.len()).filter(|i| group[*i] == g).map(|i| list[i]).collect();
            if members.is_empty() {
                continue;
            }
            let span = |f: fn(&Place) -> f64| members.iter().map(|m| f(&m.1)).fold((f64::MAX, f64::MIN), |a, x| (a.0.min(x), a.1.max(x)));
            let mx = axis(span(|q| q.dx), w, b.x, b.right(), k);
            let my = axis(span(|q| q.dy), h, b.y, b.bottom(), k);
            for (id, q) in members.iter().map(|m| (&m.0, &m.1)) {
                out.push((id.clone(), p(hold(mx(q.dx), area.x + margin, area.right() - margin), hold(my(q.dy), area.y + margin, area.bottom() - margin))));
            }
        }
    }
    out
}
fn axis((min, max): (f64, f64), size: f64, start: f64, end: f64, k: f64) -> impl Fn(f64) -> f64 {
    let (a, z, m) = (min, size - max, ((min + max) / 2.0 - size / 2.0).abs());
    move |d| {
        if a <= z && a <= m {
            start + d * k
        } else if z <= m {
            end - (size - d) * k
        } else {
            (start + end) / 2.0 + (d - size / 2.0) * k
        }
    }
}
