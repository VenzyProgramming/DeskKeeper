//! Die Bildschirme als Geräte, maßstäblich und mit ihren Symbolen.

use crate::controls::line;
use crate::geo::{self, P, R};
use crate::icons::Icons;
use crate::loc::t;
use crate::look::{bold, glass, hex, plain, Look};
use crate::screens::Kind;
use crate::ui::Data;
use crate::{demo, store};
use deskkeeper_scenes::dc::{Brush, Color, Dc, Image, Mat};
use eframe::egui::*;

pub fn picture(i: &Image) -> ColorImage {
    let (w, h) = i.size();
    ColorImage { size: [w as usize, h as usize], pixels: i.data().chunks_exact(4).map(|c| Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3])).collect() }
}

/// Gedachtes Hintergrundbild der gezeichneten Bildschirme.
fn wallpaper() -> ColorImage {
    let dc = Dc::new();
    let (w, h) = (720.0, 405.0);
    let a = 30f64.to_radians();
    let ground = Brush::linear(geo::p(0.0, 0.0), geo::p(a.cos(), a.sin()), vec![(Color::hex("#0B163A"), 0.0), (Color::hex("#1A103E"), 1.0)]);
    dc.draw_rectangle(Some(&ground), None, geo::r(0.0, 0.0, w, h));
    let petals = [(0.55, 0.33, 0.34, 0.16, "#C02E7BFF", "#002E7BFF", -28.0), (0.62, 0.30, 0.22, 0.09, "#D07AC4FF", "#007AC4FF", -40.0), (0.46, 0.38, 0.26, 0.10, "#A08E4DFF", "#008E4DFF", 18.0), (0.58, 0.36, 0.08, 0.05, "#E0E6F3FF", "#00E6F3FF", -30.0), (0.18, 0.48, 0.30, 0.14, "#603A2EA8", "#003A2EA8", 8.0)];
    for (x, y, rx, ry, from, to, turn) in petals {
        let b = Brush::radial(vec![(Color::hex(from), 0.0), (Color::hex(to), 1.0)]);
        dc.push_transform(Mat::turn_at(turn, x * w, y * w));
        dc.draw_ellipse(Some(&b), None, geo::p(x * w, y * w), rx * w, ry * w);
        dc.pop();
    }
    picture(&dc.image(w as i32, h as i32))
}

pub struct View {
    wall: TextureHandle,
    icons: Icons,
    /// Gerät in der Großansicht.
    pub focus: Option<String>,
    /// Für ein Bild: Mauszeiger auf diesem Symbol.
    pub point: Option<usize>,
}

fn cursor() -> Option<P> {
    let mut q = windows::Win32::Foundation::POINT::default();
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut q) }.ok()?;
    Some(geo::p(q.x as f64, q.y as f64))
}

const CASE: Color32 = hex(0x17171A);
const GREEN: Color32 = hex(0x3FB950);

impl View {
    pub fn new(ctx: &Context) -> View {
        View { wall: ctx.load_texture("wallpaper", wallpaper(), TextureOptions::LINEAR), icons: Icons::new(ctx), focus: None, point: None }
    }

    /// Ein Klick zeigt ein Gerät groß.
    pub fn show(&mut self, ui: &mut Ui, l: &Look, data: &Data, view: Rect) {
        self.icons.collect(ui.ctx());
        if data.screens.is_empty() {
            return;
        }
        let resp = ui.interact(view, ui.id().with("devices"), Sense::click());
        let p = ui.painter().with_clip_rect(view.expand(6.0));
        let all = geo::all(data.screens.iter().map(|s| s.bounds));
        let laptop = data.screens.iter().any(|s| s.kind == Kind::Laptop);
        let fit = |area: R, pad: Vec2, low: f32| {
            let room = view.size() - 2.0 * pad - vec2(0.0, low);
            let s = (room.x / area.w as f32).min(room.y / area.h as f32);
            let size = vec2(area.w as f32, area.h as f32) * s;
            (s, view.min + pad + (room - size) / 2.0 - vec2(area.x as f32, area.y as f32) * s)
        };
        let cursor = cursor().filter(|_| !demo::on() && data.picked == data.key);
        let mut spots: Vec<(usize, Rect)> = Vec::new();
        let mut icons: Vec<(usize, usize, Rect)> = Vec::new();
        let mut order: Vec<usize> = (0..data.screens.len()).collect();
        order.sort_by_key(|i| data.screens[*i].primary);
        let mouse = resp.hover_pos();
        for n in order {
            let s = &data.screens[n];
            let zoomed = self.focus.as_ref() == Some(&s.id);
            if self.focus.is_some() && !zoomed {
                continue;
            }
            let (k, o) = if zoomed { fit(s.bounds, vec2(14.0, 14.0), 0.0) } else { fit(all, vec2(14.0, 12.0), if laptop { 16.0 } else { 0.0 }) };
            let to = |q: P| o + vec2(q.x as f32, q.y as f32) * k;
            let full = Rect::from_min_max(to(s.bounds.corner()), to(geo::p(s.bounds.right(), s.bounds.bottom())));
            let small = full.width().min(full.height());
            let (f, rad) = match s.kind {
                Kind::Phone => (0.055, 0.11),
                Kind::Tablet => (0.06, 0.05),
                Kind::Tv => (0.014, 0.004),
                Kind::Laptop => (0.03, 0.012),
                _ => (0.022, 0.008),
            };
            let frame = (small * f).clamp(2.0, if matches!(s.kind, Kind::Phone | Kind::Tablet) { 14.0 } else { 7.0 });
            let round = (small * rad).clamp(1.5, 26.0);
            let r = full.shrink((frame + 6.0) / 2.0);
            spots.push((n, r));
            let mut outer = r.expand(frame);
            if s.kind == Kind::Tv {
                outer.max.y += frame * 1.6;
            }
            let edge = Stroke::new(0.8_f32, glass(Color32::WHITE, 0x2B));
            p.rect_filled(outer.translate(vec2(2.0, 4.0)), round + frame, Color32::from_black_alpha(if l.dark { 70 } else { 40 }));
            if s.kind == Kind::Laptop {
                let lip = (outer.height() * 0.05).max(3.0);
                let base = Rect::from_min_size(pos2(outer.left() - outer.width() * 0.05, outer.bottom() - 1.0), vec2(outer.width() * 1.1, lip));
                p.rect(base, lip / 2.0, if l.dark { hex(0x3A3B40) } else { hex(0x8E9299) }, edge);
                p.rect_filled(Rect::from_min_size(pos2(base.left() + base.width() * 0.42, base.top()), vec2(base.width() * 0.16, lip * 0.45)), lip * 0.2, CASE);
            }
            p.rect(outer, round + frame, CASE, edge);
            if matches!(s.kind, Kind::Wireless | Kind::Virtual) {
                let e = outer.expand(3.0);
                let path = [e.left_top(), e.right_top(), e.right_bottom(), e.left_bottom(), e.left_top()];
                p.extend(Shape::dashed_line(&path, Stroke::new(1.0_f32, l.veil(0x66)), 5.0, 4.0));
            }
            // jedes Gerät zeigt das ganze Bild, zugeschnitten
            let mut shot = epaint::RectShape::filled(r, round, Color32::WHITE);
            shot.fill_texture_id = self.wall.id();
            let ratio = (r.width() / r.height()) / (16.0 / 9.0);
            let (w, h) = if ratio >= 1.0 { (1.0, 1.0 / ratio) } else { (ratio, 1.0) };
            shot.uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(w, h));
            p.add(shot);
            let inside = p.with_clip_rect(r.intersect(view.expand(6.0)));
            let cell = (data.px as f32 * k).clamp(2.4, 64.0);
            for (i, it) in data.items.iter().enumerate().filter(|i| s.bounds.contains(i.1.at)) {
                let c = to(it.at);
                let b = Rect::from_center_size(c, Vec2::splat(cell));
                let touch = b.expand((cell * 0.2).max(2.0));
                icons.push((i, n, touch));
                if mouse.is_some_and(|m| touch.contains(m)) || self.point == Some(i) {
                    inside.rect(b.expand(cell * 0.25 + 1.5), 3.0, glass(Color32::WHITE, 0x40), Stroke::new(1.0_f32, glass(Color32::WHITE, 0x90)));
                }
                if !demo::icon(&inside, b, &it.id) {
                    match self.icons.get(&it.id).filter(|_| cell >= 6.0) {
                        Some(t) => drop(inside.image(t.id(), b, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE)),
                        None => drop(inside.rect_filled(Rect::from_center_size(c, vec2(cell, cell * 0.8)), cell * 0.18, hex(0xE4CB96))),
                    }
                }
                if cell >= 22.0 && !it.name.is_empty() {
                    let mut job = text::LayoutJob::simple(it.name.clone(), plain((cell * 0.24).clamp(8.0, 12.0)), Color32::WHITE, cell * 1.8);
                    job.wrap.max_rows = 2;
                    job.halign = Align::Center;
                    let g = ui.fonts(|f| f.layout_job(job));
                    let at = pos2(c.x, b.bottom() + 1.0);
                    inside.galley_with_override_text_color(at + vec2(0.8, 0.8), g.clone(), Color32::from_black_alpha(160));
                    inside.galley(at, g, Color32::WHITE);
                }
            }
            if s.primary {
                let th = (r.height() * 0.055).max(4.0);
                let bar = r.with_min_y(r.bottom() - th);
                let low = Rounding { sw: round, se: round, ..Rounding::ZERO };
                p.rect_filled(bar, low, glass(hex(0x1C1C22), 0xD8));
                let (ic, n) = (th * 0.52, 6);
                for i in 0..n {
                    let c = pos2(bar.center().x + (i as f32 - (n - 1) as f32 / 2.0) * ic * 1.55, bar.center().y);
                    p.rect_filled(Rect::from_center_size(c, Vec2::splat(ic)), ic * 0.22, if i == 0 { l.accent } else { glass(Color32::WHITE, 0xB0) });
                }
                p.rect_stroke(outer.expand(3.5), round + frame + 4.0, Stroke::new(2.0_f32, l.accent));
            }
            match s.kind {
                Kind::Phone => {
                    let h = (r.width() * 0.055).max(2.5);
                    p.rect_filled(Rect::from_center_size(pos2(r.center().x, r.top() + h * 1.3), vec2(r.width() * 0.24, h)), h / 2.0, Color32::BLACK);
                }
                Kind::Tablet | Kind::Laptop => drop(p.circle_filled(pos2(r.center().x, r.top() - frame / 2.0), (frame * 0.22).max(1.0), hex(0x3A4458))),
                Kind::Tv => drop(p.circle_filled(pos2(outer.right() - frame * 2.5, outer.bottom() - frame * 0.9), (frame * 0.25).max(0.8), hex(0xE5534B))),
                _ => {}
            }
            if !zoomed && s.number > 0 {
                let size = (r.height() * 0.4).min(r.width() * 0.3).clamp(14.0, 64.0);
                p.text(r.center() + vec2(1.5, 2.0), Align2::CENTER_CENTER, s.number, bold(size), Color32::from_black_alpha(120));
                p.text(r.center(), Align2::CENTER_CENTER, s.number, bold(size), Color32::WHITE);
            }
            if cursor.is_some_and(|c| s.bounds.contains(c)) && r.width() > 110.0 {
                let g = p.layout_no_wrap(t("active").into(), plain(11.0), Color32::WHITE);
                let pill = Rect::from_min_size(pos2(r.right() - g.size().x - 34.0, r.top() + 8.0), vec2(g.size().x + 26.0, 20.0));
                p.rect(pill, 10.0, glass(hex(0x10141C), 0xD0), Stroke::new(1.0_f32, glass(GREEN, 0x73)));
                p.circle_filled(pos2(pill.left() + 10.0, pill.center().y), 3.5, GREEN);
                p.galley(pos2(pill.left() + 18.0, pill.center().y - g.size().y / 2.0), g, Color32::WHITE);
            }
        }
        let under = mouse.and_then(|m| icons.iter().rev().find(|i| i.2.contains(m))).or_else(|| icons.iter().find(|i| self.point == Some(i.0)));
        if let Some((i, n, b)) = under {
            let (it, s) = (&data.items[*i], &data.screens[*n]);
            let title = line(ui, if it.name.is_empty() { "—" } else { &it.name }, bold(13.0), l.text, 260.0);
            let words = format!("{} {} · x {:.0} · y {:.0}", s.kind.name(), s.number, it.at.x - s.bounds.x, it.at.y - s.bounds.y);
            let sub = p.layout_no_wrap(words, plain(11.5), l.secondary);
            let size = vec2(title.size().x.max(sub.size().x) + 22.0, title.size().y + sub.size().y + 16.0);
            let x = (b.center().x - size.x / 2.0).clamp(view.left(), (view.right() - size.x).max(view.left()));
            let y = if b.top() - size.y - 6.0 < view.top() { b.bottom() + 6.0 } else { b.top() - size.y - 6.0 };
            let r = Rect::from_min_size(pos2(x, y), size);
            p.rect(r, l.radius, l.tip, Stroke::new(1.0_f32, l.tip_line));
            let h = title.size().y;
            p.galley(r.min + vec2(11.0, 7.0), title, l.text);
            p.galley(r.min + vec2(11.0, 9.0 + h), sub, l.secondary);
        }
        let hit = mouse.and_then(|m| spots.iter().rev().find(|s| s.1.contains(m)));
        if hit.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            self.focus = if self.focus.is_some() { None } else { hit.map(|h| data.screens[h.0].id.clone()) };
        }
    }
}

/// Kleine Skizze einer Anordnung.
pub fn sketch(p: &Painter, l: &Look, r: Rect, key: &str, now: bool) {
    let parts = store::split(key);
    if parts.is_empty() {
        return;
    }
    let all = geo::all(parts.iter().map(|q| q.rect()));
    let s = (r.width() / all.w as f32).min(r.height() / all.h as f32);
    let o = r.center() - vec2(all.w as f32, all.h as f32) * s / 2.0;
    for q in &parts {
        let b = q.rect();
        let at = o + vec2((b.x - all.x) as f32, (b.y - all.y) as f32) * s;
        let size = vec2((b.w as f32 * s - 1.5).max(4.0), (b.h as f32 * s - 1.5).max(4.0));
        let fill = match (q.primary, now) {
            (true, true) => l.accent,
            (true, false) => l.accent_soft,
            _ => l.veil(0x28),
        };
        p.rect(Rect::from_min_size(at, size), if l.win10 { 0.0 } else { 2.0 }, fill, Stroke::new(0.8_f32, l.veil(0x40)));
    }
}
