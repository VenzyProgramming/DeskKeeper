//! Bedienelemente wie in den Windows-Einstellungen.

use crate::loc::t;
use crate::look::*;
use eframe::egui::*;
use std::sync::Arc;

/// Einzeilig, notfalls mit Auslassungspunkten.
pub fn line(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = text::LayoutJob::simple_singleline(text.into(), font, color);
    job.wrap = text::TextWrapping { max_width: width.max(1.0), max_rows: 1, break_anywhere: true, ..Default::default() };
    ui.fonts(|f| f.layout_job(job))
}
/// `at`: links, Mitte der Höhe. Liefert die Breite.
pub fn put(ui: &Ui, at: Pos2, text: &str, font: FontId, color: Color32, width: f32) -> f32 {
    let g = line(ui, text, font, color, width);
    let size = g.size();
    ui.painter().galley(pos2(at.x, at.y - size.y / 2.0), g, color);
    size.x
}
pub fn child(ui: &mut Ui, r: Rect, id: impl std::hash::Hash) -> Ui {
    ui.new_child(UiBuilder::new().max_rect(r).id_salt(id))
}
/// Reihe am rechten Rand, von rechts nach links.
pub fn right(ui: &mut Ui, r: Rect, id: impl std::hash::Hash) -> Ui {
    let mut u = ui.new_child(UiBuilder::new().max_rect(r).id_salt(id).layout(Layout::right_to_left(Align::Center)));
    u.spacing_mut().item_spacing.x = 8.0;
    u
}

fn ring(ui: &Ui, l: &Look, r: Rect, resp: &Response, round: f32) {
    if resp.has_focus() {
        ui.painter().rect_stroke(r.expand(2.5), round + 2.0, Stroke::new(2.0_f32, l.text));
    }
}
fn dim(c: Color32, enabled: bool) -> Color32 {
    if enabled { c } else { c.gamma_multiply(0.4) }
}
fn hand(resp: Response, enabled: bool) -> Response {
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

fn press(ui: &mut Ui, l: &Look, size: Vec2, accent: bool, enabled: bool, name: &str, paint: impl FnOnce(&Ui, Rect, Color32)) -> Response {
    let (r, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    let hot = enabled && (resp.hovered() || resp.has_focus());
    let (fill, edge, ink) = match (accent, hot) {
        (true, false) => (l.accent, l.accent, l.accent_text),
        (true, true) => (l.accent_hover, l.accent_hover, l.accent_text),
        (false, false) => (l.button, l.button_stroke, l.text),
        (false, true) => (l.button_hover, l.button_stroke, l.text),
    };
    ui.painter().rect(r, l.button_radius, dim(fill, enabled), Stroke::new(1.0_f32, dim(edge, enabled)));
    paint(ui, r, dim(ink, enabled));
    ring(ui, l, r, &resp, l.button_radius);
    hand(resp, enabled)
}
pub fn button(ui: &mut Ui, l: &Look, label: &str, accent: bool, enabled: bool, min: f32) -> bool {
    let g = line(ui, label, plain(14.0), l.text, 400.0);
    let size = vec2((g.size().x + 36.0).max(min), 34.0);
    press(ui, l, size, accent, enabled, label, |ui, r, ink| {
        ui.painter().galley_with_override_text_color(r.center() - g.size() / 2.0, g.clone(), ink);
    })
    .clicked()
}
pub fn icon_button(ui: &mut Ui, l: &Look, glyph: char, name: &str) -> Response {
    press(ui, l, vec2(34.0, 34.0), false, true, name, |ui, r, ink| {
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, symbol(14.0), ink);
    })
    .on_hover_text(name)
}

/// Schalter mit „Ein“ oder „Aus“ links davon. Wahr: eben umgelegt.
pub fn switch(ui: &mut Ui, l: &Look, name: &str, on: &mut bool) -> bool {
    let size = vec2(if l.win10 { 44.0 } else { 40.0 }, 20.0);
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let turned = resp.clicked();
    if turned {
        *on = !*on;
    }
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, *on, name));
    let k = ui.ctx().animate_bool_with_time(resp.id, *on, 0.12);
    let hot = resp.hovered() || resp.has_focus();
    let p = ui.painter();
    if *on {
        let c = if hot { l.accent_hover } else { l.accent };
        p.rect_filled(r, 10.0, c);
    } else {
        p.rect(r.shrink(0.5), 10.0, if hot { l.veil(0x10) } else { Color32::TRANSPARENT }, Stroke::new(if l.win10 { 2.0_f32 } else { 1.0 }, l.toggle_off));
    }
    let radius = if l.win10 { 5.0 } else { 6.0 + k + if hot { 0.5 } else { 0.0 } };
    let x = lerp((r.left() + 10.0)..=(r.right() - 10.0), k);
    p.circle_filled(pos2(x, r.center().y), radius, if *on { l.knob_on } else { l.knob_off });
    ring(ui, l, r, &resp, 10.0);
    hand(resp, true);
    ui.add_space(4.0);
    let g = line(ui, t(if *on { "on" } else { "off" }), plain(14.0), l.secondary, 80.0);
    let (b, _) = ui.allocate_exact_size(vec2(44.0, 20.0), Sense::hover());
    ui.painter().galley(pos2(b.right() - g.size().x, b.center().y - g.size().y / 2.0), g, l.secondary);
    turned
}

/// Wenige Werte als Knopfgruppe; liefert, was eben gewählt wurde.
pub fn segments(ui: &mut Ui, l: &Look, labels: &[&str], chosen: usize) -> Option<usize> {
    let all: Vec<_> = labels.iter().map(|s| line(ui, s, plain(13.0), l.text, 200.0)).collect();
    let wide: Vec<f32> = all.iter().map(|g| (g.size().x + 28.0).max(72.0)).collect();
    let (r, _) = ui.allocate_exact_size(vec2(wide.iter().sum(), 32.0), Sense::hover());
    let mut hit = None;
    let mut x = r.left();
    let n = all.len();
    for (i, g) in all.into_iter().enumerate() {
        let b = Rect::from_min_size(pos2(x, r.top()), vec2(wide[i], r.height()));
        x += wide[i];
        let resp = ui.interact(b, ui.id().with(("segment", labels[i], i)), Sense::click());
        let on = i == chosen;
        resp.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, labels[i]));
        let (a, z) = (if i == 0 { l.button_radius } else { 0.0 }, if i + 1 == n { l.button_radius } else { 0.0 });
        let round = Rounding { nw: a, sw: a, ne: z, se: z };
        let (fill, edge, ink) = match (on, resp.hovered()) {
            (true, _) => (l.accent, l.accent, l.accent_text),
            (_, true) => (l.button_hover, l.button_stroke, l.text),
            _ => (l.button, l.button_stroke, l.text),
        };
        ui.painter().rect(b, round, fill, Stroke::new(1.0_f32, edge));
        ui.painter().galley_with_override_text_color(b.center() - g.size() / 2.0, g, ink);
        ring(ui, l, b, &resp, l.button_radius);
        if hand(resp, true).clicked() && !on {
            hit = Some(i);
        }
    }
    hit
}

pub fn card(ui: &Ui, l: &Look, r: Rect, hot: bool) {
    ui.painter().rect(r, l.radius, if hot { l.card_hover } else { l.card }, Stroke::new(1.0_f32, l.stroke));
}
/// Überschrift über einer Gruppe; liefert nichts, belegt nur Platz.
pub fn heading(ui: &mut Ui, l: &Look, title: &str, first: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), if first { 28.0 } else { 52.0 }), Sense::hover());
    put(ui, pos2(r.left() + 2.0, r.bottom() - 17.0), title, bold(14.0), l.text, r.width());
}
/// Einstellungszeile: Symbol, Titel, rechts das Bedienelement.
pub fn row(ui: &mut Ui, l: &Look, glyph: char, title: &str, control: impl FnOnce(&mut Ui)) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 62.0), Sense::hover());
    ui.add_space(if l.win10 { 2.0 } else { 3.0 });
    if !ui.is_rect_visible(r) {
        return;
    }
    card(ui, l, r, resp.contains_pointer());
    ui.painter().text(pos2(r.left() + 29.0, r.center().y), Align2::CENTER_CENTER, glyph, symbol(18.0), l.text);
    let mut c = right(ui, r.with_max_x(r.right() - 18.0), title);
    control(&mut c);
    let room = c.min_rect().left() - r.left() - 56.0 - 16.0;
    put(ui, pos2(r.left() + 56.0, r.center().y), title, plain(14.0), l.text, room);
}

/// Auswahl aus Bildern; liefert, was angeklickt wurde.
pub fn tiles(ui: &mut Ui, l: &Look, picture: &dyn Fn(&str) -> Option<TextureId>, list: &[(String, String)], chosen: &str, columns: usize, aspect: f32) -> Option<String> {
    let mut hit = None;
    let (pad, gap) = (16.0, 10.0);
    let wide = ui.available_width();
    let w = (wide - 2.0 * pad - gap * (columns - 1) as f32) / columns as f32;
    let h = (w - 12.0) / aspect + 44.0;
    let rows = list.len().div_ceil(columns);
    let (all, _) = ui.allocate_exact_size(vec2(wide, 2.0 * pad + rows as f32 * (h + gap) - gap), Sense::hover());
    card(ui, l, all, false);
    for (i, (id, name)) in list.iter().enumerate() {
        let r = Rect::from_min_size(all.min + vec2(pad + (i % columns) as f32 * (w + gap), pad + (i / columns) as f32 * (h + gap)), vec2(w, h));
        let resp = ui.interact(r, ui.id().with(("tile", id)), Sense::click());
        if !ui.is_rect_visible(r) {
            continue;
        }
        let on = id == chosen;
        resp.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, name));
        let hot = resp.hovered() || resp.has_focus();
        ui.painter().rect(r.shrink(1.0), l.radius, if hot { l.card_hover } else { Color32::TRANSPARENT }, Stroke::new(2.0_f32, if on { l.accent } else { Color32::TRANSPARENT }));
        let b = Rect::from_min_size(r.min + vec2(6.0, 6.0), vec2(w - 12.0, (w - 12.0) / aspect));
        let mut s = epaint::RectShape::filled(b, (l.radius - 3.0).max(0.0), l.selected);
        if let Some(t) = picture(id) {
            s.fill = Color32::WHITE;
            s.fill_texture_id = t;
            s.uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        }
        ui.painter().add(s);
        let g = line(ui, name, plain(13.0), if on { l.text } else { l.secondary }, w - 12.0);
        ui.painter().galley(pos2(r.center().x - g.size().x / 2.0, (b.bottom() + r.bottom() - g.size().y) / 2.0), g.clone(), l.text);
        let resp = hand(resp, true);
        let resp = if g.elided { resp.on_hover_text(name) } else { resp };
        if resp.clicked() {
            hit = Some(id.clone());
        }
    }
    hit
}
