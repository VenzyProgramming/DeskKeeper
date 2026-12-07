//! Die echten Symbole des Desktops über die Ansicht des Explorers. Der Faden braucht COM.

use super::geo::*;
use super::loc::{fill, t};
use super::store::{self, Layout};
use std::collections::HashMap;
use std::sync::Mutex;
use windows::core::{w, Interface, PWSTR, VARIANT};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const NO_ICONS: u32 = 0x1000;
pub const ARRANGE: u32 = 0x1;
pub const SNAP: u32 = 0x4;
const POSITION: u32 = 0x80;

#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    /// Pfad oder Kennung eines Systemordners.
    pub id: String,
    pub name: String,
    /// Mitte des Symbolbilds in Bildpunkten.
    pub center: P,
}

pub struct Desk {
    view: IFolderView,
    more: Option<IFolderView2>,
    items: HashMap<String, *mut ITEMIDLIST>,
    pub icons: Vec<Icon>,
    pub icon_size: f64,
    /// Rasterabstand.
    pub step: V,
    pub origin: P,
    /// Von der Lage eines Eintrags bis zur Mitte seines Bilds.
    anchor: V,
    flags: u32,
    freed: bool,
    list: HWND,
    pub in_front: bool,
}

/// Gemessene Abstände je Raster und Symbolgröße; `None`: ließ sich nicht messen.
static ANCHORS: Mutex<Vec<((i32, i32, i32), Option<V>)>> = Mutex::new(Vec::new());

fn text(s: windows::core::Result<PWSTR>) -> String {
    let Ok(s) = s else { return String::new() };
    let t = unsafe { s.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(s.0 as _)) };
    t
}
pub fn class(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) } as usize;
    String::from_utf16_lossy(&b[..n])
}

impl Desk {
    pub fn open() -> Result<Desk, String> {
        unsafe { Desk::read() }.map_err(|e| match e.code().0 {
            0 => t("r.desktopLoading").into(),
            c => fill("r.explorer", format!("{c:08X}")),
        })
    }
    unsafe fn read() -> windows::core::Result<Desk> {
        let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let mut h = 0;
        let desk = windows.FindWindowSW(&VARIANT::from(0i32), &VARIANT::default(), SWC_DESKTOP, &mut h, SWFO_NEEDDISPATCH)?;
        let browser: IShellBrowser = desk.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let shown = browser.QueryActiveShellView()?;
        let view: IFolderView = shown.cast()?;
        let pane = shown.GetWindow()?;
        let list = FindWindowExW(pane, HWND::default(), w!("SysListView32"), None).unwrap_or(pane);
        let mut corner = POINT::default();
        let _ = ClientToScreen(list, &mut corner);
        let mut room = POINT::default();
        view.GetSpacing(&mut room)?;
        let icon_size = if room.x > 0 { (room.x as f64 * 0.58).clamp(16.0, 160.0) } else { 48.0 };
        let more: Option<IFolderView2> = view.cast().ok();
        let flags = more.as_ref().and_then(|m| m.GetCurrentFolderFlags().ok());
        let front = GetForegroundWindow();
        let in_front = front == GetAncestor(pane, GA_ROOT) || matches!(class(front).as_str(), "Progman" | "WorkerW");
        let mut d = Desk {
            more: more.filter(|_| flags.is_some()),
            items: HashMap::new(),
            icons: Vec::new(),
            icon_size,
            step: if room.x > 0 { v(room.x as f64, room.y as f64) } else { v(76.0, 76.0) },
            origin: p(corner.x as f64, corner.y as f64),
            anchor: v(if room.x > 0 { room.x as f64 / 2.0 } else { 38.0 }, 2.0 + icon_size / 2.0),
            flags: flags.unwrap_or(0),
            freed: false,
            list,
            in_front,
            view,
        };
        for i in 0..d.view.ItemCount(SVGIO_ALLVIEW)?.min(4000) {
            let Ok(item) = d.view.Item(i) else { continue };
            let id = text(SHGetNameFromIDList(item, SIGDN_DESKTOPABSOLUTEPARSING));
            let at = d.view.GetItemPosition(item);
            let (Ok(at), false) = (at, id.is_empty() || d.items.contains_key(&id)) else {
                CoTaskMemFree(Some(item as _));
                continue;
            };
            let name = text(SHGetNameFromIDList(item, SIGDN_NORMALDISPLAY));
            d.items.insert(id.clone(), item);
            d.icons.push(Icon { name: if name.is_empty() { id.clone() } else { name }, id, center: d.center([at.x, at.y]) });
        }
        d.measure((room.x, room.y));
        Ok(d)
    }

    /// Wo das Bild im Eintrag sitzt, hängt von Raster, Größe und Beschriftung ab; die Bedienhilfen von Windows wissen es.
    unsafe fn measure(&mut self, room: (i32, i32)) {
        let px = self.view_size();
        let key = (room.0, room.1, px);
        let known = ANCHORS.lock().unwrap().iter().find(|a| a.0 == key).map(|a| a.1);
        let found = known.unwrap_or_else(|| {
            let a = self.look(px).ok().flatten();
            ANCHORS.lock().unwrap().push((key, a));
            a
        });
        if let Some(a) = found {
            let shift = a - self.anchor;
            self.anchor = a;
            self.icons.iter_mut().for_each(|i| i.center += shift);
        }
    }
    unsafe fn look(&self, px: i32) -> windows::core::Result<Option<V>> {
        let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let list = ui.ElementFromHandle(self.list)?.FindAll(TreeScope_Children, &ui.CreateTrueCondition()?)?;
        let (mut dx, mut dy) = (Vec::new(), Vec::new());
        for i in 0..list.Length()? {
            if dx.len() >= 12 {
                break;
            }
            let e = list.GetElement(i)?;
            let (name, b) = (e.CurrentName()?.to_string(), e.CurrentBoundingRectangle()?);
            let mut same = self.icons.iter().filter(|x| x.name == name);
            let (Some(icon), None, true) = (same.next(), same.next(), b.right - b.left >= 8) else { continue };
            let Ok(at) = self.view.GetItemPosition(self.items[&icon.id]) else { continue };
            let (wide, high) = ((b.right - b.left) as f64, (b.bottom - b.top) as f64);
            // meldet Windows nur das Bild, ist dessen Mitte gemeint; sonst sitzt es oben mittig
            let y = b.top as f64 + if wide <= px as f64 * 1.25 { high / 2.0 } else { ((wide - px as f64) * 0.12).max(2.0) + px as f64 / 2.0 };
            dx.push(b.left as f64 + wide / 2.0 - (at.x as f64 + self.origin.x));
            dy.push(y - (at.y as f64 + self.origin.y));
        }
        if dx.len() < 2 {
            return Ok(None);
        }
        dx.sort_by(f64::total_cmp);
        dy.sort_by(f64::total_cmp);
        let m = v(dx[dx.len() / 2], dy[dy.len() / 2]);
        Ok(Some(m).filter(|m| m.x.abs() <= 400.0 && m.y.abs() <= 400.0))
    }

    /// Mitte eines Eintrags auf dem Bildschirm.
    pub fn center(&self, at: [i32; 2]) -> P {
        p(at[0] as f64, at[1] as f64) + self.origin.v() + self.anchor
    }
    pub fn item(&self, center: P) -> [i32; 2] {
        let q = center - self.anchor - self.origin.v();
        [q.x.round() as i32, q.y.round() as i32]
    }
    pub fn auto(&self) -> bool {
        self.flags & ARRANGE != 0
    }
    pub fn snaps(&self) -> bool {
        self.flags & SNAP != 0
    }
    pub fn snapshot(&self) -> Layout {
        self.icons.iter().map(|i| (i.id.clone(), self.item(i.center))).collect()
    }
    pub fn now(&self, id: &str) -> Option<P> {
        let at = unsafe { self.view.GetItemPosition(*self.items.get(id)?) }.ok()?;
        Some(self.center([at.x, at.y]))
    }

    pub fn flags(&self) -> u32 {
        self.more.as_ref().and_then(|m| unsafe { m.GetCurrentFolderFlags() }.ok()).unwrap_or(0)
    }
    pub fn set_flag(&self, mask: u32, on: bool) {
        if let Some(m) = &self.more {
            let _ = unsafe { m.SetCurrentFolderFlags(mask, if on { mask } else { 0 }) };
        }
    }
    pub fn view_size(&self) -> i32 {
        let (mut mode, mut size) = (FOLDERVIEWMODE::default(), 48);
        let got = self.more.as_ref().map(|m| unsafe { m.GetViewModeAndIconSize(&mut mode, &mut size) });
        if matches!(got, Some(Ok(()))) { size } else { 48 }
    }
    pub fn set_view_size(&self, px: i32) {
        let (mut mode, mut size) = (FOLDERVIEWMODE::default(), 48);
        if let Some(m) = &self.more {
            unsafe {
                if m.GetViewModeAndIconSize(&mut mode, &mut size).is_ok() {
                    let _ = m.SetViewModeAndIconSize(mode, px);
                }
            }
        }
    }

    /// Während einer Szene ohne Raster, sonst springen die Symbole; beim Schließen kommt es zurück.
    pub fn free(&mut self) {
        if self.snaps() && !self.freed {
            self.set_flag(SNAP, false);
            self.freed = true;
        }
    }
    fn put(&self, all: impl Iterator<Item = (String, [i32; 2])>) -> Result<usize, String> {
        let (mut ids, mut at) = (Vec::new(), Vec::new());
        for (id, q) in all {
            let item = self.items.get(&id).or_else(|| self.items.iter().find(|i| i.0.eq_ignore_ascii_case(&id)).map(|i| i.1));
            if let Some(i) = item {
                ids.push(*i as *const ITEMIDLIST);
                at.push(POINT { x: q[0], y: q[1] });
            }
        }
        if !ids.is_empty() {
            unsafe { self.view.SelectAndPositionItems(ids.len() as u32, ids.as_ptr(), Some(at.as_ptr()), POSITION) }.map_err(|e| fill("r.explorer", format!("{:08X}", e.code().0)))?;
        }
        Ok(ids.len())
    }
    /// Mittelpunkte setzen, gesammelt in einem Aufruf.
    pub fn shift(&self, all: &[(String, P)]) {
        let _ = self.put(all.iter().map(|(id, c)| (id.clone(), self.item(*c))));
    }
    /// Zurückstellen. Eingerastet wird erst beim Einschalten des Rasters, deshalb geht es kurz aus und an.
    pub fn restore(&mut self, saved: &Layout) -> Result<usize, String> {
        let placed = self.put(saved.iter().map(|(id, q)| (id.clone(), *q)))?;
        if self.more.is_some() && store::options().keep_grid {
            let before = self.flags();
            self.set_flag(SNAP, false);
            self.set_flag(SNAP, true);
            if before & SNAP == 0 {
                self.set_flag(SNAP, false);
            } else {
                self.freed = false;
            }
        }
        Ok(placed)
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        if self.freed {
            self.set_flag(SNAP, true);
        }
        for i in self.items.values() {
            unsafe { CoTaskMemFree(Some(*i as _)) };
        }
    }
}
