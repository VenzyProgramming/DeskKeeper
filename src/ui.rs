//! Das Fenster: Bildschirme, Szene, Werkzeuge, Einstellungen.

use crate::controls::*;
use crate::geo::{self, P};
use crate::loc::{self, count, fill, t};
use crate::look::{bold, plain, symbol, title, Look};
use crate::screens::{self, Screen};
use crate::shell::{self, Desk};
use crate::stage::{self, HELPERS, WEAPONS};
use crate::store::{self, Choice, Layout as Places, Options, Snap};
use crate::view::{self, View};
use crate::{demo, files, keeper, sort, tray};
use deskkeeper_scenes::{preview, scenes as scene};
use eframe::egui::*;
use std::collections::HashMap;
use std::mem::size_of_val;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, UNIX_EPOCH};
use windows::core::w;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::{IShellDispatch, Shell};

/// Ein Symbol der gezeigten Anordnung.
#[derive(Clone)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub at: P,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Flags {
    pub shown: bool,
    pub grid: bool,
    pub arrange: bool,
    pub size: i32,
}
#[derive(Clone, Default)]
pub struct Data {
    /// Jetzige Anordnung und die gezeigte.
    pub key: String,
    pub picked: String,
    pub screens: Vec<Screen>,
    pub items: Vec<Item>,
    pub px: f64,
    /// Schlüssel, Anzahl der Symbole, zuletzt gespeichert.
    pub known: Vec<(String, usize, f64)>,
    pub snaps: Vec<Snap>,
    pub icons: usize,
    pub saved: bool,
    pub flags: Flags,
    pub autostart: bool,
    pub options: Options,
}

fn load(picked: Option<String>) -> Data {
    let now = screens::now();
    let key = store::key_of(&now);
    let mut known: Vec<(String, usize, f64)> = store::known(&key).into_iter().map(|k| (k.key, k.count, k.saved.duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()))).collect();
    known.sort_by(|a, b| (b.0 == key).cmp(&(a.0 == key)).then(b.2.total_cmp(&a.2)));
    let picked = picked.filter(|p| known.iter().any(|k| k.0 == *p)).unwrap_or_else(|| key.clone());
    let shown = if picked == key { now } else { store::screens_of(&picked) };
    let d = Desk::open().ok();
    let mut items = Vec::new();
    if let Some(d) = &d {
        let corner = geo::all(shown.iter().map(|s| s.bounds)).corner();
        let name = |id: &str| d.icons.iter().find(|i| i.id.eq_ignore_ascii_case(id)).map(|i| i.name.clone()).unwrap_or_else(|| if id.starts_with("::") { String::new() } else { Path::new(id).file_stem().unwrap_or_default().to_string_lossy().into_owned() });
        if picked == key {
            items = d.icons.iter().map(|i| Item { id: i.id.clone(), name: i.name.clone(), at: i.center }).collect();
        } else {
            items = store::auto(&picked).unwrap_or_default().iter().map(|(id, q)| Item { id: id.clone(), name: name(id), at: d.center(*q) + (corner - d.origin) }).collect();
        }
    }
    let flags = d.as_ref().map_or(Flags::default(), |d| {
        let f = d.flags();
        Flags { shown: f & shell::NO_ICONS == 0, grid: f & shell::SNAP != 0, arrange: f & shell::ARRANGE != 0, size: d.view_size() }
    });
    Data {
        icons: d.as_ref().map_or(0, |d| d.icons.len()),
        px: d.as_ref().map_or(68.0, |d| d.icon_size),
        saved: store::profile(&key).is_some(),
        snaps: store::snaps(&picked),
        autostart: tray::autostart(),
        options: store::options(),
        key,
        picked,
        screens: shown,
        items,
        known,
        flags,
    }
}

/// Was eine Aktion ergab: Meldung; wahr: eine Szene hat begonnen.
type End = Result<(String, bool), String>;
type Work = std::boxed::Box<dyn FnOnce() -> End + Send>;
enum Job {
    Load(Option<String>),
    Do(Work),
}
enum News {
    Data(std::boxed::Box<Data>),
    Done(End),
}

/// Zurückstellen, sofort oder mit dem Helfer.
fn back(l: &Places) -> End {
    if store::options().restore_mode == "robot" {
        stage::ready()?;
        stage::play(None, Some(l), true);
        return Ok((String::new(), true));
    }
    keeper::quick(l);
    Ok((t("m.restored").into(), false))
}
fn minimize_all() {
    unsafe {
        if let Ok(s) = CoCreateInstance::<_, IShellDispatch>(&Shell, None, CLSCTX_ALL) {
            let _ = s.MinimizeAll();
        }
    }
}
const DONE: End = Ok((String::new(), false));

/// Alles, was den Explorer fragt, in einem Faden.
fn worker(ctx: &Context) -> (mpsc::Sender<Job>, mpsc::Receiver<News>) {
    let (to, jobs) = mpsc::channel::<Job>();
    let (say, news) = mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        screens::real_pixels();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        for j in jobs {
            let n = match j {
                Job::Load(k) => News::Data(std::boxed::Box::new(load(k))),
                Job::Do(f) => News::Done(f()),
            };
            if say.send(n).is_err() {
                break;
            }
            ctx.request_repaint();
        }
    });
    (to, news)
}

/// Vorschaubilder der Kacheln, eins nach dem andern.
struct Pictures {
    ask: mpsc::Sender<(String, String)>,
    got: mpsc::Receiver<(String, ColorImage)>,
    all: HashMap<String, TextureHandle>,
    asked: bool,
}
impl Pictures {
    fn new(ctx: &Context) -> Pictures {
        let (ask, questions) = mpsc::channel::<(String, String)>();
        let (say, got) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for (key, skin) in questions {
                let (kind, id) = key.split_once(':').unwrap_or(("", &key));
                if let Some(s) = scene::ART_SKINS.iter().find(|s| s.id == skin) {
                    scene::ART_CURRENT.set(s.clone());
                }
                let made = std::panic::catch_unwind(|| match kind {
                    "w" => preview::scene(id, 400),
                    "s" => preview::skin(id, 240, 180),
                    _ => preview::helper(id, 480, 270),
                });
                let Ok(i) = made else { continue };
                if say.send((key, view::picture(&i))).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Pictures { ask, got, all: HashMap::new(), asked: false }
    }
    fn want(&mut self, skin: &str) {
        if std::mem::replace(&mut self.asked, true) {
            return;
        }
        let keys = WEAPONS.iter().map(|w| format!("w:{w}")).chain(scene::ART_SKINS.iter().map(|s| format!("s:{}", s.id))).chain(HELPERS.iter().map(|h| format!("h:{h}")));
        keys.for_each(|k| drop(self.ask.send((k, skin.into()))));
    }
    fn complete(&self) -> bool {
        self.all.len() == WEAPONS.len() + HELPERS.len() + scene::ART_SKINS.len()
    }
    fn collect(&mut self, ctx: &Context) {
        while let Ok((k, i)) = self.got.try_recv() {
            let t = ctx.load_texture(&k, i, TextureOptions::LINEAR);
            self.all.insert(k, t);
        }
    }
}

/// Bilder für die Anleitung: Ordner, Schritt, Bilder seit dem Schritt.
struct Album {
    dir: PathBuf,
    step: usize,
    frames: usize,
}

struct App {
    look: Look,
    theme: (String, bool),
    page: usize,
    data: Data,
    choice: Choice,
    status: String,
    to: mpsc::Sender<Job>,
    news: mpsc::Receiver<News>,
    read: Option<Instant>,
    waiting: bool,
    /// Seit wann eine Szene läuft.
    scene: Option<Instant>,
    pictures: Pictures,
    view: View,
    legend: bool,
    album: Option<Album>,
    hwnd: isize,
    place: Option<Rect>,
    version: &'static str,
}

const PAGES: [(&str, char); 4] = [("screens", '\u{E7F4}'), ("scene", '\u{E768}'), ("tools", '\u{E90F}'), ("settings", '\u{E713}')];
const NAV: f32 = 272.0;

impl App {
    fn new(cc: &eframe::CreationContext, album: Option<PathBuf>) -> App {
        let (to, news) = worker(&cc.egui_ctx);
        let demo = demo::on();
        let options = if demo { Options::default() } else { store::options() };
        let look = Look::new(&options.theme);
        look.fonts(&cc.egui_ctx);
        let data = if demo { demo::data() } else { Data { options, ..Default::default() } };
        let mut app = App {
            theme: (data.options.theme.clone(), crate::look::system_dark()),
            look,
            page: 0,
            choice: if demo { Choice { weapon: "tu160".into(), skin: "kuka".into(), helper: "dume".into() } } else { store::choice() },
            data,
            status: String::new(),
            to,
            news,
            read: None,
            waiting: false,
            scene: None,
            pictures: Pictures::new(&cc.egui_ctx),
            view: View::new(&cc.egui_ctx),
            legend: false,
            album: album.map(|dir| Album { dir, step: 0, frames: 0 }),
            hwnd: 0,
            place: None,
            version: env!("CARGO_PKG_VERSION"),
        };
        app.dress(&cc.egui_ctx);
        if app.album.is_some() {
            cc.egui_ctx.set_zoom_factor(1.5);
        }
        app
    }

    /// Farben des Designs einstellen.
    fn dress(&mut self, ctx: &Context) {
        let l = &self.look;
        ctx.set_theme(if l.dark { Theme::Dark } else { Theme::Light });
        ctx.style_mut(|s| {
            let v = &mut s.visuals;
            v.panel_fill = l.bg;
            v.window_fill = l.tip;
            v.window_stroke = Stroke::new(1.0_f32, l.tip_line);
            v.window_rounding = l.radius.into();
            v.menu_rounding = l.radius.into();
            v.popup_shadow = Shadow { offset: vec2(0.0, 4.0), blur: 14.0, spread: 0.0, color: Color32::from_black_alpha(60) };
            v.extreme_bg_color = Color32::TRANSPARENT;
            v.widgets.noninteractive.fg_stroke.color = l.text;
            v.widgets.inactive.fg_stroke.color = l.thumb;
            v.widgets.hovered.fg_stroke.color = l.thumb_hover;
            v.widgets.active.fg_stroke.color = l.thumb_hover;
            s.spacing.item_spacing = vec2(0.0, 0.0);
            s.spacing.scroll = style::ScrollStyle { bar_width: 8.0, floating_width: 3.0, ..style::ScrollStyle::floating() };
            s.interaction.tooltip_delay = 0.4;
        });
        self.caption();
    }
    /// Titelleiste in den Farben des Fensters.
    fn caption(&self) {
        if self.hwnd == 0 {
            return;
        }
        let h = HWND(self.hwnd as *mut _);
        let of = |c: Color32| c.r() as u32 | (c.g() as u32) << 8 | (c.b() as u32) << 16;
        let (dark, bg, ink) = (self.look.dark as i32, of(self.look.bg), of(self.look.text));
        unsafe {
            let _ = DwmSetWindowAttribute(h, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as _, size_of_val(&dark) as u32);
            if !self.look.win10 {
                let _ = DwmSetWindowAttribute(h, DWMWA_CAPTION_COLOR, &bg as *const _ as _, size_of_val(&bg) as u32);
                let _ = DwmSetWindowAttribute(h, DWMWA_TEXT_COLOR, &ink as *const _ as _, size_of_val(&ink) as u32);
            }
        }
    }

    fn act(&mut self, f: impl FnOnce() -> End + Send + 'static) {
        if !demo::on() && !self.busy() {
            self.waiting = true;
            let _ = self.to.send(Job::Do(std::boxed::Box::new(f)));
        }
    }
    fn busy(&self) -> bool {
        self.waiting || self.scene.is_some()
    }
    fn reload(&mut self) {
        if !demo::on() {
            self.read = Some(Instant::now());
            let _ = self.to.send(Job::Load(Some(self.data.picked.clone()).filter(|k| !k.is_empty())));
        }
    }
    fn go(&mut self, page: usize) {
        self.page = page;
        self.legend = false;
        self.reload();
    }

    fn hear(&mut self) {
        while let Ok(n) = self.news.try_recv() {
            match n {
                News::Data(d) => {
                    // inzwischen anders gewählt: gleich kommt die richtige Antwort
                    if self.data.picked.is_empty() || d.picked == self.data.picked || d.key != self.data.key {
                        if self.status.is_empty() && !d.key.is_empty() {
                            self.status = format!("{} · {}", store::describe(&d.key), count(d.icons, "icons"));
                        }
                        self.data = *d;
                    }
                }
                News::Done(end) => {
                    self.waiting = false;
                    match end {
                        Ok((_, true)) => {
                            self.status = if self.page == 1 { String::new() } else { t("m.restoring").into() };
                            self.scene = Some(Instant::now());
                        }
                        Ok((t, _)) if t.is_empty() => {}
                        Ok((t, _)) | Err(t) => self.status = t,
                    }
                    self.reload();
                }
            }
        }
        if let Some(since) = self.scene {
            let end = stage::ended();
            if end.is_some() || since.elapsed() > Duration::from_secs(5) && !keeper::scene_busy() {
                self.status = end.unwrap_or_default();
                self.scene = None;
                self.reload();
            }
        }
    }

    // -------------------------------------------------------------- Rahmen

    fn nav(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.look.clone();
        ui.painter().rect_filled(r, 0.0, l.nav);
        put(ui, pos2(r.left() + 20.0, r.top() + 31.0), "DeskKeeper", bold(15.0), l.text, 230.0);
        put(ui, pos2(r.left() + 20.0, r.top() + 50.0), self.version, plain(12.0), l.tertiary, 230.0);
        let pad = if l.win10 { 0.0 } else { 10.0 };
        for (i, (key, glyph)) in PAGES.iter().enumerate() {
            let y = if i == 3 { r.bottom() - 14.0 - 38.0 } else { r.top() + 78.0 + i as f32 * 42.0 };
            let b = Rect::from_min_size(pos2(r.left() + pad, y), vec2(r.width() - 2.0 * pad, 38.0));
            let resp = ui.interact(b, ui.id().with(("nav", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let on = self.page == i;
            resp.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, on, t(key)));
            let round = if l.win10 { 0.0 } else { 5.0 };
            if on || resp.hovered() {
                ui.painter().rect_filled(b, round, if on { l.selected } else { l.hover });
            }
            if on {
                let (w, h) = if l.win10 { (4.0, 38.0) } else { (3.0, 16.0) };
                ui.painter().rect_filled(Rect::from_min_size(pos2(b.left(), b.center().y - h / 2.0), vec2(w, h)), if l.win10 { 0.0 } else { 1.5 }, l.accent);
            }
            if resp.has_focus() {
                ui.painter().rect_stroke(b, round, Stroke::new(2.0_f32, l.text));
            }
            ui.painter().text(pos2(b.left() + 24.0, b.center().y), Align2::CENTER_CENTER, glyph, symbol(16.0), l.text);
            put(ui, pos2(b.left() + 46.0, b.center().y), t(key), plain(14.0), l.text, b.width() - 56.0);
            if resp.clicked() {
                self.go(i);
            }
        }
        if !self.status.is_empty() {
            let g = ui.painter().layout(self.status.clone(), plain(12.0), l.tertiary, r.width() - 40.0);
            ui.painter().galley(pos2(r.left() + 22.0, r.bottom() - 14.0 - 38.0 - 14.0 - g.size().y), g, l.tertiary);
        }
    }

    fn head(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.look.clone();
        put(ui, pos2(r.left(), r.center().y), t(PAGES[self.page].0), title(28.0), l.text, 420.0);
        let mut b = right(ui, r, "head");
        let free = !self.busy() && self.data.icons > 0;
        match self.page {
            0 => {
                if button(&mut b, &l, t("restore"), false, !self.busy() && self.data.saved, 120.0) {
                    self.act(|| back(&store::profile(&store::key()).ok_or(t("nothing"))?));
                }
                if button(&mut b, &l, t("save"), false, free, 120.0) {
                    self.act(|| {
                        let now = Desk::open()?.snapshot();
                        store::set_snap(&store::key(), &now);
                        Ok((fill("m.saved", now.len()), false))
                    });
                }
            }
            1 => {
                if button(&mut b, &l, t("start"), true, free, 120.0) {
                    let what = self.weapon().to_string();
                    self.act(move || {
                        stage::ready()?;
                        stage::play(Some(&what), store::profile(&store::key()).as_ref(), true);
                        Ok((String::new(), true))
                    });
                }
            }
            _ => {}
        }
    }
    fn weapon(&self) -> &'static str {
        WEAPONS.into_iter().find(|w| *w == self.choice.weapon).unwrap_or("jericho")
    }

    // -------------------------------------------------------------- Bildschirme

    fn screens_page(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.look.clone();
        let (top, low) = r.split_top_bottom_at_y(r.bottom() - 250.0);
        let top = top.with_max_y(top.bottom() - 14.0);
        card(ui, &l, top, false);
        self.view.show(ui, &l, &self.data, top.shrink2(vec2(10.0, 12.0)));
        let spot = Rect::from_min_size(pos2(top.right() - 44.0, top.top() + 10.0), vec2(34.0, 34.0));
        let info = icon_button(&mut child(ui, spot, "info"), &l, '\u{E946}', t("info"));
        if self.legend {
            let shown = self.legend_card(ui.ctx(), pos2(spot.left() - 8.0, spot.top()));
            if ui.input(|i| i.key_pressed(Key::Escape)) || shown.clicked_elsewhere() && !info.clicked() {
                self.legend = false;
            }
        }
        if info.clicked() {
            self.legend = !self.legend;
        }
        let half = (low.width() - 14.0) / 2.0;
        self.layouts(ui, low.with_max_x(low.left() + half));
        self.snaps(ui, low.with_min_x(low.right() - half));
    }

    /// Alle Geräte der gezeigten Anordnung.
    fn legend_card(&self, ctx: &Context, right_top: Pos2) -> Response {
        let l = &self.look;
        let mut list: Vec<&Screen> = self.data.screens.iter().collect();
        list.sort_by_key(|s| s.number);
        let shadow = Shadow { offset: vec2(0.0, 4.0), blur: 18.0, spread: 0.0, color: Color32::from_black_alpha(90) };
        Area::new(Id::new("legend"))
            .order(Order::Foreground)
            .fixed_pos(right_top)
            .pivot(Align2::RIGHT_TOP)
            .show(ctx, |ui| {
                Frame::none().fill(l.card).stroke(Stroke::new(1.0_f32, l.button_stroke)).rounding(l.radius).inner_margin(Margin { left: 14.0, right: 16.0, top: 12.0, bottom: 10.0 }).shadow(shadow).show(ui, |ui| {
                    let g = line(ui, t("info"), bold(13.0), l.text, 300.0);
                    ui.label(g);
                    ui.add_space(8.0);
                    for s in list {
                        let name = line(ui, &s.label(), plain(13.0), l.text, 420.0);
                        let more = line(ui, t("primary"), plain(12.0), l.tertiary, 300.0);
                        let h = name.size().y + if s.primary { more.size().y } else { 0.0 };
                        let (b, _) = ui.allocate_exact_size(vec2(32.0 + name.size().x.max(more.size().x), h.max(22.0)), Sense::hover());
                        let dot = Rect::from_min_size(b.min, vec2(22.0, 22.0));
                        ui.painter().rect_filled(dot, if l.win10 { 0.0 } else { 11.0 }, if s.primary { l.accent } else { l.veil(0x28) });
                        ui.painter().text(dot.center(), Align2::CENTER_CENTER, s.number, bold(12.0), if s.primary { l.accent_text } else { l.text });
                        let y = if s.primary { b.top() } else { dot.center().y - name.size().y / 2.0 };
                        let below = y + name.size().y;
                        ui.painter().galley(pos2(b.left() + 32.0, y), name, l.text);
                        if s.primary {
                            ui.painter().galley(pos2(b.left() + 32.0, below), more, l.tertiary);
                        }
                        ui.add_space(6.0);
                    }
                });
            })
            .response
    }

    fn list(ui: &mut Ui, l: &Look, r: Rect, name: &str, n: usize, empty: &str, rows: impl FnOnce(&mut Ui)) {
        let w = put(ui, pos2(r.left() + 2.0, r.top() + 10.0), name, bold(14.0), l.text, r.width() - 40.0);
        put(ui, pos2(r.left() + w + 10.0, r.top() + 10.5), &n.to_string(), plain(13.0), l.tertiary, 40.0);
        let mut c = child(ui, r.with_min_y(r.top() + 28.0), name);
        ScrollArea::vertical().id_salt(name).auto_shrink(false).show(&mut c, |ui| {
            ui.set_width(r.width());
            if n == 0 {
                let (b, _) = ui.allocate_exact_size(vec2(r.width(), 54.0), Sense::hover());
                card(ui, l, b.shrink2(vec2(0.5, 0.5)), false);
                put(ui, pos2(b.left() + 18.0, b.center().y), empty, plain(14.0), l.tertiary, b.width() - 36.0);
            }
            rows(ui);
            ui.add_space(12.0);
        });
    }

    fn layouts(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.look.clone();
        let mut pick = None;
        let data = &self.data;
        App::list(ui, &l, r, t("layoutsTitle"), data.known.len(), t("nothing"), |ui| {
            for (i, (key, n, saved)) in data.known.iter().enumerate() {
                let (b, resp) = ui.allocate_exact_size(vec2(r.width(), 58.0), Sense::click());
                ui.add_space(if l.win10 { 2.0 } else { 3.0 });
                let (on, now) = (*key == data.picked, *key == data.key);
                let text = store::describe(key);
                resp.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, on, &text));
                let edge = if resp.has_focus() { Stroke::new(2.0_f32, l.text) } else { Stroke::new(1.0_f32, if on { l.button_stroke } else { l.stroke }) };
                ui.painter().rect(b.shrink(0.5), l.radius, if on || resp.hovered() { l.card_hover } else { l.card }, edge);
                view::sketch(ui.painter(), &l, Rect::from_center_size(pos2(b.left() + 32.0, b.center().y), vec2(40.0, 26.0)), key, now);
                let mut end = b.right() - 16.0;
                if now {
                    let g = line(ui, t("current"), plain(12.0), l.text, 120.0);
                    let tag = Rect::from_min_max(pos2(end - g.size().x - 16.0, b.center().y - 12.0), pos2(end, b.center().y + 12.0));
                    ui.painter().rect_filled(tag, if l.win10 { 0.0 } else { 4.0 }, l.accent_soft);
                    ui.painter().galley(tag.center() - g.size() / 2.0, g, l.text);
                    end = tag.left() - 10.0;
                }
                let x = b.left() + 66.0;
                put(ui, pos2(x, b.center().y - 9.0), &text, plain(14.0), l.text, end - x);
                put(ui, pos2(x, b.center().y + 10.0), &format!("{} · {}", count(*n, "icons"), loc::ago(*saved)), plain(12.0), l.tertiary, end - x);
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    pick = Some(data.known[i].0.clone());
                }
            }
        });
        if let Some(k) = pick {
            self.data.picked = k;
            self.view.focus = None;
            self.reload();
        }
    }

    fn snaps(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.look.clone();
        let (mut put_back, mut remove) = (None, None);
        let (data, free) = (&self.data, !self.busy());
        App::list(ui, &l, r, t("snapsTitle"), data.snaps.len(), t("noSnaps"), |ui| {
            for (i, s) in data.snaps.iter().enumerate() {
                let (b, _) = ui.allocate_exact_size(vec2(r.width(), 58.0), Sense::hover());
                ui.add_space(if l.win10 { 2.0 } else { 3.0 });
                card(ui, &l, b.shrink(0.5), false);
                ui.painter().text(pos2(b.left() + 26.0, b.center().y), Align2::CENTER_CENTER, if s.auto { '\u{E823}' } else { '\u{E722}' }, symbol(16.0), l.text);
                let mut c = right(ui, b.with_max_x(b.right() - 12.0), ("snap", i));
                c.spacing_mut().item_spacing.x = 6.0;
                if icon_button(&mut c, &l, '\u{E74D}', t("remove")).clicked() {
                    remove = Some(s.file.clone());
                }
                if button(&mut c, &l, t("restore"), false, free, 0.0) {
                    put_back = Some(s.file.clone());
                }
                let x = b.left() + 50.0;
                let room = c.min_rect().left() - x - 8.0;
                let unix = loc::of_stamp(&s.stamp);
                put(ui, pos2(x, b.center().y - 9.0), &loc::date(unix), plain(14.0), l.text, room);
                let words = count(s.count, "icons") + &if s.auto { format!(" · {}", t("auto")) } else { String::new() };
                put(ui, pos2(x, b.center().y + 10.0), &words, plain(12.0), l.tertiary, room);
            }
        });
        if let Some(f) = put_back {
            let from = self.data.picked.clone();
            self.act(move || back(&keeper::translate(&from, store::snap_layout(&f).ok_or(t("m.badFile"))?)));
        }
        if let Some(f) = remove.filter(|_| !demo::on()) {
            store::remove_snap(&f);
            self.data.snaps.retain(|s| s.file != f);
        }
    }

    // -------------------------------------------------------------- Szene

    fn scene_page(&mut self, ui: &mut Ui) {
        let l = self.look.clone();
        self.pictures.want(&self.choice.skin);
        self.pictures.collect(ui.ctx());
        let named = |head: &str, ids: &[&str]| ids.iter().map(|id| (id.to_string(), t(&format!("{head}.{id}")).to_string())).collect::<Vec<_>>();
        let skins: Vec<(String, String)> = scene::ART_SKINS.iter().map(|s| (s.id.clone(), if s.id == "graphit" { t("skin.graphit").into() } else { s.name.clone() })).collect();
        let all = &self.pictures.all;
        let of = |kind: char| move |id: &str| all.get(&format!("{kind}:{id}")).map(|t| t.id());
        heading(ui, &l, t("destruction"), true);
        let weapon = tiles(ui, &l, &of('w'), &named("w", &WEAPONS), self.weapon(), 4, 16.0 / 9.0);
        heading(ui, &l, t("robot"), false);
        let skin = tiles(ui, &l, &of('s'), &skins, &self.choice.skin, skins.len(), 4.0 / 3.0);
        heading(ui, &l, t("helper"), false);
        let helper = tiles(ui, &l, &of('h'), &named("h", &HELPERS), &self.choice.helper, 3, 16.0 / 9.0);
        ui.add_space(24.0);
        if weapon.is_none() && skin.is_none() && helper.is_none() {
            return;
        }
        if let Some(id) = weapon {
            self.choice.weapon = id;
        }
        if let Some(id) = skin {
            self.choice.skin = id;
            let _ = self.pictures.ask.send(("h:dume".into(), self.choice.skin.clone()));
        }
        if let Some(id) = helper {
            self.choice.helper = id;
        }
        if !demo::on() {
            store::set_choice(&self.choice);
        }
    }

    // -------------------------------------------------------------- Werkzeuge

    fn tools_page(&mut self, ui: &mut Ui) {
        let l = self.look.clone();
        let mut f = self.data.flags;
        let free = !self.busy();
        heading(ui, &l, t("t.windows"), true);
        row(ui, &l, '\u{E73F}', t("t.minimize"), |ui| {
            if button(ui, &l, t("t.do"), false, free, 120.0) {
                self.act(|| {
                    minimize_all();
                    DONE
                });
            }
        });
        heading(ui, &l, t("t.desktop"), false);
        let mut todo = None;
        row(ui, &l, '\u{E7B3}', t("t.hide"), |ui| {
            if switch(ui, &l, t("t.hide"), &mut f.shown) {
                todo = Some((shell::NO_ICONS, !f.shown));
            }
        });
        row(ui, &l, '\u{E8E9}', t("t.size"), |ui| {
            let now = if f.size <= 36 { 0 } else if f.size >= 80 { 2 } else { 1 };
            if let Some(n) = segments(ui, &l, &[t("t.small"), t("t.medium"), t("t.large")], now) {
                f.size = [32, 48, 96][n];
            }
        });
        row(ui, &l, '\u{E80A}', t("t.grid"), |ui| {
            if switch(ui, &l, t("t.grid"), &mut f.grid) {
                todo = Some((shell::SNAP, f.grid));
            }
        });
        row(ui, &l, '\u{E8CB}', t("t.arrange"), |ui| {
            if switch(ui, &l, t("t.arrange"), &mut f.arrange) {
                todo = Some((shell::ARRANGE, f.arrange));
            }
        });
        self.options(|o| row(ui, &l, '\u{E80A}', t("t.keepGrid"), |ui| _ = switch(ui, &l, t("t.keepGrid"), &mut o.keep_grid)));
        row(ui, &l, '\u{E8CB}', t("t.sort"), |ui| {
            if button(ui, &l, t("t.sortGo"), false, free, 120.0) {
                self.act(sort::run);
            }
        });
        heading(ui, &l, t("t.file"), false);
        let owner = self.hwnd;
        row(ui, &l, '\u{E74E}', t("t.export"), |ui| {
            if button(ui, &l, t("t.choose"), false, free, 120.0) {
                self.act(move || {
                    let now = Desk::open()?.snapshot();
                    let stamp = loc::stamp(loc::now());
                    let name = format!("DeskKeeper {}-{}-{}", &stamp[..4], &stamp[4..6], &stamp[6..8]);
                    let Some(to) = files::ask(true, &name, owner) else { return DONE };
                    store::export(&to, &store::key(), &now)?;
                    Ok((fill("m.exported", to.file_name().unwrap_or_default().to_string_lossy()), false))
                });
            }
        });
        row(ui, &l, '\u{E8E5}', t("t.import"), |ui| {
            if button(ui, &l, t("t.choose"), false, free, 120.0) {
                self.act(move || match files::ask(false, "", owner) {
                    Some(from) => back(&store::import(&from)?),
                    None => DONE,
                });
            }
        });
        if let Some((mask, on)) = todo {
            self.act(move || {
                Desk::open()?.set_flag(mask, on);
                DONE
            });
        }
        if f.size != self.data.flags.size {
            let px = f.size;
            self.act(move || {
                Desk::open()?.set_view_size(px);
                DONE
            });
        }
        self.data.flags = f;
        ui.add_space(24.0);
    }

    // -------------------------------------------------------------- Einstellungen

    /// Ändert Einstellungen; gespeichert wird nur, was sich geändert hat.
    fn options(&mut self, f: impl FnOnce(&mut Options)) {
        let before = self.data.options.clone();
        f(&mut self.data.options);
        let now = &self.data.options;
        if *now != before && !demo::on() {
            store::change(|o| {
                // der Hintergrund schreibt auch: nur die eigenen Änderungen übernehmen
                macro_rules! take { ($($x:ident)*) => { $(if now.$x != before.$x { o.$x = now.$x.clone(); })* } }
                take!(watch restore_mode restore_at_login restore_at_start auto_snapshot_minutes save_on_shutdown save_on_user_switch save_on_exit keep_grid start_minimized close_to_tray remember_window theme language);
            });
        }
    }

    fn settings_page(&mut self, ui: &mut Ui) {
        let l = self.look.clone();
        let mut autostart = self.data.autostart;
        self.options(|o| {
            let flip = |ui: &mut Ui, glyph: char, key: &str, on: &mut bool| row(ui, &l, glyph, t(key), |ui| _ = switch(ui, &l, t(key), on));
            let pick = |ui: &mut Ui, glyph: char, key: &str, labels: &[&str], values: &[&str], now: &mut String| {
                row(ui, &l, glyph, t(key), |ui| {
                    if let Some(n) = segments(ui, &l, labels, values.iter().position(|v| v == now).unwrap_or(0)) {
                        *now = values[n].into();
                    }
                })
            };
            heading(ui, &l, t("s.restore"), true);
            flip(ui, '\u{E895}', "s.watch", &mut o.watch);
            pick(ui, '\u{E777}', "s.mode", &[t("s.instant"), t("s.withRobot")], &["instant", "robot"], &mut o.restore_mode);
            flip(ui, '\u{E7E8}', "s.atLogin", &mut o.restore_at_login);
            flip(ui, '\u{E768}', "s.atStart", &mut o.restore_at_start);
            heading(ui, &l, t("s.saving"), false);
            let mut minutes = o.auto_snapshot_minutes.to_string();
            let every = [5, 15, 60].map(|n| fill("s.min", n));
            pick(ui, '\u{E722}', "s.autosnap", &[t("s.off"), &every[0], &every[1], &every[2]], &["0", "5", "15", "60"], &mut minutes);
            o.auto_snapshot_minutes = minutes.parse().unwrap_or(0);
            flip(ui, '\u{E7E8}', "s.onShutdown", &mut o.save_on_shutdown);
            flip(ui, '\u{E748}', "s.onSwitch", &mut o.save_on_user_switch);
            flip(ui, '\u{E8BB}', "s.onExit", &mut o.save_on_exit);
            heading(ui, &l, t("s.program"), false);
            flip(ui, '\u{E7B5}', "s.autostart", &mut autostart);
            flip(ui, '\u{E921}', "s.minimized", &mut o.start_minimized);
            flip(ui, '\u{E8A7}', "s.toTray", &mut o.close_to_tray);
            flip(ui, '\u{E737}', "s.window", &mut o.remember_window);
            pick(ui, '\u{E790}', "s.theme", &[t("s.system"), t("s.dark"), t("s.light")], &["system", "dark", "light"], &mut o.theme);
            pick(ui, '\u{E775}', "s.language", &[t("s.automatic"), "Deutsch", "English", "Русский"], &["auto", "de", "en", "ru"], &mut o.language);
        });
        if autostart != self.data.autostart && !demo::on() {
            tray::set_autostart(autostart);
            self.data.autostart = autostart;
        }
        ui.add_space(24.0);
    }

    // -------------------------------------------------------------- Bilder für die Anleitung

    fn album(&mut self, ctx: &Context) {
        let Some(a) = &mut self.album else { return };
        ctx.request_repaint();
        a.frames += 1;
        std::thread::sleep(Duration::from_millis(16));
        let names = ["displays", "legend", "zoom-hover", "devices", "scene", "scene-helpers", "tools", "settings"];
        if a.frames == 1 {
            match a.step {
                1 => self.legend = true,
                2 => {
                    self.legend = false;
                    self.view.focus = Some("wide".into());
                    self.view.point = Some(6);
                }
                3 => {
                    (self.view.focus, self.view.point) = (None, None);
                    (self.data.screens, self.data.items) = demo::many();
                }
                4 | 5 => self.page = 1,
                6 => self.page = 2,
                7 => self.page = 3,
                8 => ctx.send_viewport_cmd(ViewportCommand::Close),
                _ => {}
            }
            return;
        }
        if a.step >= names.len() {
            return;
        }
        // die Vorschaubilder brauchen einen Moment
        if (4..6).contains(&a.step) && !self.pictures.complete() {
            a.frames = 2;
        } else if a.frames == 30 {
            ctx.send_viewport_cmd(ViewportCommand::Screenshot);
        }
        let shot = ctx.input(|i| i.events.iter().find_map(|e| if let Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
        if let Some(img) = shot {
            let file = std::fs::File::create(a.dir.join(format!("{}.png", names[a.step])));
            let mut e = png::Encoder::new(std::io::BufWriter::new(file.unwrap()), img.size[0] as u32, img.size[1] as u32);
            e.set_color(png::ColorType::Rgb);
            e.set_compression(png::Compression::Best);
            let rgb: Vec<u8> = img.pixels.iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
            e.write_header().and_then(|mut w| w.write_image_data(&rgb)).unwrap();
            (a.step, a.frames) = (a.step + 1, 0);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if self.hwnd == 0 {
            if let Some(h) = own_window() {
                self.hwnd = h;
                self.caption();
            }
        }
        self.hear();
        // Design oder Sprache geändert
        let theme = (self.data.options.theme.clone(), crate::look::system_dark());
        if theme != self.theme {
            self.look = Look::new(&theme.0);
            self.theme = theme;
            self.dress(ctx);
        }
        if !demo::on() {
            let before = loc::lang();
            loc::choose(&self.data.options.language);
            if before != loc::lang() {
                self.status.clear();
            }
        }
        if self.read.is_none_or(|r| r.elapsed() > Duration::from_secs(3)) {
            self.reload();
        }
        ctx.request_repaint_after(Duration::from_millis(if self.scene.is_some() { 200 } else { 700 }));
        CentralPanel::default().frame(Frame::none().fill(self.look.bg)).show(ctx, |ui| {
            let full = ui.max_rect();
            self.nav(ui, full.with_max_x(full.left() + NAV));
            let r = Rect::from_min_max(pos2(full.left() + NAV + 36.0, full.top() + 24.0), pos2(full.right() - 36.0, full.bottom()));
            self.head(ui, r.with_max_y(r.top() + 38.0));
            let body = r.with_min_y(r.top() + 56.0);
            if self.page == 0 {
                return self.screens_page(ui, body);
            }
            let mut c = child(ui, body.with_max_x(body.right() + 24.0), self.page);
            let last = self.album.as_ref().is_some_and(|a| a.step == 5);
            let area = ScrollArea::vertical().id_salt(("page", self.page)).auto_shrink(false);
            area.show(&mut c, |ui| {
                // rechts bleibt Platz für den Rollbalken
                ui.set_width(body.width());
                match self.page {
                    1 => self.scene_page(ui),
                    2 => self.tools_page(ui),
                    _ => self.settings_page(ui),
                }
                if last {
                    ui.scroll_to_cursor(Some(Align::BOTTOM));
                }
            });
        });
        ctx.input(|i| {
            let v = i.viewport();
            if v.minimized != Some(true) && v.maximized != Some(true) {
                if let (Some(o), Some(inner)) = (v.outer_rect, v.inner_rect) {
                    self.place = Some(Rect::from_min_size(o.min, inner.size()));
                }
            }
        });
        self.album(ctx);
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if demo::on() {
            return;
        }
        let o = store::options();
        if let Some(r) = self.place.filter(|_| o.remember_window) {
            store::change(|o| o.window = Some([r.left(), r.top(), r.width(), r.height()].map(f64::from)));
        }
        if !o.close_to_tray {
            tray::quit();
        }
    }
}

fn own_window() -> Option<isize> {
    let h = tray::find_window()?;
    let mut pid = 0;
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(h, Some(&mut pid)) };
    (pid == std::process::id()).then_some(h.0 as isize)
}

/// Liegt die gemerkte Stelle noch auf einem Bildschirm?
fn on_screen(w: [f64; 4]) -> bool {
    let all = screens::now();
    let k = screens::primary(&all).map_or(1.0, |s| s.dpi as f64 / 96.0);
    w[2] >= 400.0 && w[3] >= 300.0 && all.iter().any(|s| s.area().contains(geo::p((w[0] + 60.0) * k, (w[1] + 14.0) * k)))
}

fn window(viewport: ViewportBuilder, centered: bool, vsync: bool, album: Option<PathBuf>) -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(tray::picture(64)).ok();
    let viewport = match icon {
        Some(i) => viewport.with_icon(i),
        None => viewport,
    };
    let options = eframe::NativeOptions { viewport: viewport.with_title("DeskKeeper"), multisampling: 4, centered, vsync, persist_window: false, ..Default::default() };
    eframe::run_native("DeskKeeper", options, std::boxed::Box::new(move |cc| Ok(std::boxed::Box::new(App::new(cc, album)))))
}

pub fn run() {
    let _one = unsafe { CreateMutexW(None, true, w!("DeskKeeper.Fenster")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if let Some(h) = tray::find_window() {
            tray::raise(h);
        }
        return;
    }
    let o = store::options();
    let place = o.window.filter(|w| o.remember_window && !demo::on() && on_screen(*w));
    let mut v = ViewportBuilder::default().with_inner_size([1180.0, 790.0]).with_min_inner_size([980.0, 680.0]);
    if let Some([x, y, w, h]) = place.map(|w| w.map(|n| n as f32)) {
        v = v.with_position([x, y]).with_inner_size([w, h]);
    }
    if let Err(e) = window(v, place.is_none(), true, None) {
        use windows::core::HSTRING;
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING};
        store::note(&format!("window: {e}"));
        unsafe { MessageBoxW(None, &HSTRING::from(t("m.noGl")), w!("DeskKeeper"), MB_ICONWARNING) };
    }
}

/// Bilder der Oberfläche mit erfundenen Daten, ohne sichtbares Fenster.
pub fn pictures(dir: &str) {
    let dir = PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&dir);
    let v = ViewportBuilder::default().with_inner_size([1770.0, 1185.0]).with_position([-20000.0, -20000.0]).with_active(false).with_taskbar(false);
    let _ = window(v, false, false, Some(dir));
}
