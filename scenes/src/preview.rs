//! Vorschaubilder: Flugzeug oder Tier groß, Szenenbild, Helfer.

use crate::scenes::*;

const DESK: R = R { x: 0.0, y: 0.0, w: 1600.0, h: 900.0 };
const NAMES: [&str; 8] = ["Проекты", "Заметки", "Корзина", "Картинки", "Документы", "Музыка", "Игры", "Загрузки"];

/// Ein gedachter Schreibtisch.
pub fn icons() -> Vec<IconInfo> {
    let one = |id: String, name: usize, x: f64, y: f64| IconInfo { id, name: NAMES[name % 8].into(), center: m::p(x, y) };
    (0..21)
        .map(|i| one(format!("p{i}"), i, 60.0 + (i / 7) as f64 * 96.0, 70.0 + (i % 7) as f64 * 112.0))
        .chain((0..6).map(|i| one(format!("q{i}"), i + 2, 1500.0 - (i / 3) as f64 * 96.0, 70.0 + (i % 3) as f64 * 112.0)))
        .collect()
}
static WALL: LazyLock<Brush> = LazyLock::new(|| {
    let a = 35f64.to_radians();
    Brush::linear(m::p(0.0, 0.0), m::p(a.cos(), a.sin()), vec![(Color::hex("#243B55"), 0.0), (Color::hex("#5A3A4E"), 1.0)])
});
static FOLDER: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#E7B47B"));
static LABEL: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#70FFFFFF"));
static TRAIL: LazyLock<Brush> = LazyLock::new(|| Brush::hex("#EEF0F2"));

fn folder(dc: &Dc, c: P, k: f64) {
    dc.draw_rounded_rectangle(Some(&FOLDER), None, m::r(c.x - 24.0 * k, c.y - 24.0 * k, 48.0 * k, 40.0 * k), 6.0 * k, 6.0 * k);
    dc.draw_rounded_rectangle(Some(&LABEL), None, m::r(c.x - 26.0 * k, c.y + 22.0 * k, 52.0 * k, 8.0 * k), 4.0 * k, 4.0 * k);
}

/// Das Fluggerät der Szene, schräg nach rechts oben; falsch: keines bekannt.
fn hero(dc: &Dc, scene: &str, c: P, h: f64, width: f64) -> bool {
    let at = |model: f64, share: f64| model * (width * share / 900.0);
    let (z, o) = (0.35, 0.3);
    match scene {
        "jericho" => Art::missile(dc, c, m::v(h.cos(), h.sin()), 1.0, true, z, at(65.0, 0.24), o),
        ATTACKS_TU160 => Art::bomber(dc, c, h, 20.0, false, 0.5, at(8.6, 0.6), o),
        ATTACKS_TU22 => Planes::tu22(dc, c, h, at(8.2, 0.66), z, 20.0, 0.0, 0.0),
        ATTACKS_SU34 => Planes::su34(dc, c, h, at(7.5, 0.56), z, o),
        ATTACKS_KA52 => Planes::ka52(dc, c, h, at(9.0, 0.42), 0.25, o, true),
        ATTACKS_TU95 => Planes::tu95(dc, c, h, at(8.2, 0.52), z, o),
        ATTACKS_IL76 => Planes::il76(dc, c, h, at(8.2, 0.52), z, false),
        ATTACKS_AC130 => Planes::ac130(dc, c, h, at(6.6, 0.5), z, o, Default::default(), 0.0),
        ATTACKS_SHAHED => Planes::shahed(dc, c, h, at(9.0, 0.38), 0.2, o, 0.0),
        ATTACKS_A10 => Planes::a10(dc, c, h, at(8.4, 0.56), 0.3, o, 2),
        ATTACKS_SU25 => Planes::su25(dc, c, h, at(9.0, 0.52), 0.3, o, 1.0),
        ATTACKS_F35 => Planes::f35(dc, c, h, at(8.4, 0.52), z, o, 0.0),
        ATTACKS_SU57 => Planes::su57(dc, c, h, at(8.4, 0.58), z, o, 0.0),
        ATTACKS_B2 => Planes::b2(dc, c, h, at(9.0, 0.36), 0.4, o),
        ATTACKS_HUNTER => Planes::s70(dc, c, h, at(8.6, 0.5) * 0.85, z, o, 0.0),
        ATTACKS_SU35 => Planes::su35(dc, c, h, at(8.4, 0.6), z, o, 0.0),
        ATTACKS_MQ9 => Planes::mq9(dc, c, h, at(9.0, 0.3), z, o, 4),
        ATTACKS_SR71 => Planes::sr71(dc, c, h, at(8.4, 0.62), z, o, 0.5),
        ATTACKS_MI_G31 => Planes::mi_g31(dc, c, h, at(8.4, 0.6), z, o, true, 0.5),
        ATTACKS_CAT => CAT.hero(dc, "pounce", 1, c, width * 0.5),
        ATTACKS_PUG => PUG.hero(dc, "idle", 0, c, width * 0.42),
        ATTACKS_SHEPHERD => SHEPHERD.hero(dc, "run", 1, c, width * 0.6),
        _ => return false,
    }
    true
}

/// Bild einer Szene, 16 : 9.
pub fn scene(scene: &str, width: i32) -> Image {
    let height = (width as f64 * 9.0 / 16.0).round() as i32;
    let (w, h) = (width as f64, height as f64);
    let dc = Dc::new();
    dc.draw_rectangle(Some(&WALL), None, m::r(0.0, 0.0, w, h));
    let heading = -0.55f64;
    let known = match scene {
        ATTACKS_DUEL => {
            // Su-57 hinten links jagt die F-35A vorn rechts
            let (uf, us) = (8.4 * (w * 0.34 / 900.0), 8.4 * (w * 0.40 / 900.0));
            let (f35, su57) = (m::p(w * 0.68, h * 0.36), m::p(w * 0.34, h * 0.68));
            let dir = m::v(heading.cos(), heading.sin());
            let (from, to) = (su57 + dir * (w * 0.12), f35 - dir * (w * 0.16));
            backdrop(&dc, w);
            dc.draw_line(&Soft::fade_pen(&TRAIL, w * 0.012, 0.45), from, to);
            dc.draw_line(&Soft::fade_pen(&TRAIL, w * 0.005, 0.8), from, to);
            Planes::maverick(&dc, to, heading, uf * 0.8);
            Planes::su57(&dc, su57, heading, us, 0.35, 0.3, 0.0);
            Planes::f35(&dc, f35, heading, uf, 0.35, 0.3, 0.0);
            true
        }
        _ => {
            let probe = Dc::new();
            let yes = hero(&probe, scene, m::p(0.0, 0.0), 0.0, 10.0);
            if yes {
                backdrop(&dc, w);
                hero(&dc, scene, m::p(w * 0.55, h * 0.47), heading, w);
            }
            yes
        }
    };
    if !known {
        let t = moment(scene);
        let s = stage(scene);
        dc.push_transform(Mat::scale(w / DESK.w, w / DESK.w));
        paint(&dc, &s, t);
        dc.pop();
    }
    dc.image(width, height)
}
fn backdrop(dc: &Dc, w: f64) {
    let k = w / DESK.w;
    dc.push_opacity(0.55);
    for i in icons() {
        folder(dc, m::p(i.center.x * k, i.center.y * k), k);
    }
    dc.pop();
}
/// Die Szene auf dem gedachten Schreibtisch.
pub fn stage(kind: &str) -> Scene {
    let icons = icons();
    let homes = icons.iter().map(|i| (i.id.clone(), i.center)).collect();
    Scene::new(&icons, &homes, 48.0, &[DESK], DESK, true, 64.0, kind == "nuke", false, ATTACKS_ALL.iter().find(|a| *a == kind).map(|a| a.as_str()))
}
/// Wann die Szene am meisten zeigt.
fn moment(kind: &str) -> f64 {
    let s = stage(kind);
    let first = |n: usize| {
        let mut l: Vec<f64> = s.raid.iter().map(|r| r.1).collect();
        l.sort_by(f64::total_cmp);
        l.get(n.min(l.len().saturating_sub(1))).copied().unwrap_or(2.0)
    };
    match kind {
        "nuke" => SCENE_IMPACT + 1.3,
        ATTACKS_VACUUM => first(2) - 0.15,
        ATTACKS_GRAVITY => 2.9,
        _ => SCENE_IMPACT + 0.35,
    }
}
/// Schreibtisch und Szene zu einem Zeitpunkt.
pub fn paint(dc: &Dc, s: &Scene, t: f64) {
    dc.draw_rectangle(Some(&WALL), None, DESK);
    for i in &s.icons {
        if let Some(c) = s.icon_at(&i.id, t) {
            folder(dc, c, 1.0);
        }
    }
    s.draw(dc, t);
}
/// DUM-E mit Anhänger in einer Lackierung.
pub fn skin(id: &str, w: i32, h: i32) -> Image {
    let (fw, fh) = (w as f64, h as f64);
    let keep = ART_CURRENT.get();
    if let Some(s) = ART_SKINS.iter().find(|s| s.id == id) {
        ART_CURRENT.set(s.clone());
    }
    let at = m::p(100.0, 100.0);
    let icons = [IconInfo { id: "a".into(), name: String::new(), center: at }];
    let home = HashMap::from([("a".to_string(), at)]);
    let area = m::r(0.0, 0.0, fw, fh);
    let robot = Robot::new(&icons, &|_: &str| at, &home, true, 0.0, fh * 0.34, &[area], area, &["a".to_string()]);
    let dc = Dc::new();
    dc.draw_rectangle(Some(&WALL), None, area);
    robot.draw_portrait(&dc, m::p(fw * 0.52, fh * 0.5), -0.4, 0.35, 1.0, 0.5, 0.2);
    ART_CURRENT.set(keep);
    dc.image(w, h)
}
/// Ein Helfer von oben.
pub fn helper(kind: &str, w: i32, h: i32) -> Image {
    if kind == HELPERS_DUME {
        return skin(&ART_CURRENT.get().id, w, h);
    }
    let (fw, fh) = (w as f64, h as f64);
    let dc = Dc::new();
    dc.draw_rectangle(Some(&WALL), None, m::r(0.0, 0.0, fw, fh));
    let size = fh
        * match kind {
            HELPERS_CRANE => 0.2,
            HELPERS_CHINOOK => 0.27,
            HELPERS_MI26 => 0.16,
            _ => 0.3,
        };
    let at = if kind == HELPERS_CRANE { m::p(fw * 0.42, fh * 0.6) } else { m::p(fw * 0.5, fh * 0.5) };
    Helpers::draw_portrait(&dc, kind, at, size);
    dc.image(w, h)
}
