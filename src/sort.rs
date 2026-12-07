//! Desktop nach Kategorien ordnen: links oben System, oben Mitte Browser und Nachrichten, rechts oben Office, daneben Medien,
//! links unten Entwicklung, unten Mitte Spiele, rechts unten der Rest.

use super::geo::*;
use super::keeper;
use super::loc::{count, fill, t};
use super::screens;
use super::shell::{Desk, Icon};
use super::store::{self, Layout};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    System,
    Social,
    Office,
    Media,
    Dev,
    Games,
    Other,
}

const GAMES: &str = "steam,epic games,gog galaxy,battle net,ubisoft connect,ea app,origin,riot client,valorant,league of legends,minecraft,lunar client,roblox,stardew valley,xbox,playnite,heroic,gta,cyberpunk,fortnite,counter strike,dota,the sims,factorio,terraria,spiel,game";
const OFFICE: &str = "word,excel,powerpoint,outlook,onenote,access,publisher,visio,project,acrobat,adobe acrobat,pdf,libreoffice,onlyoffice,writer,calc,obsidian,notion";
const MEDIA: &str = "obs,obs studio,vlc,vlc media player,potplayer,kmplayer,mpc,premiere,davinci,resolve,after effects,vegas,capcut,shotcut,kdenlive,handbrake,audacity,spotify,photoshop,lightroom,gimp,irfanview,upscayl,paint net,krita,blender,illustrator,affinity,xnview,foobar2000,media player,clipchamp";
const SOCIAL: &str = "telegram,discord,whatsapp,signal,skype,teams,zoom,slack,viber,messenger,instagram,tiktok,twitter,facebook,threema,vivaldi,chrome,google chrome,firefox,edge,microsoft edge,opera,brave,tor browser";
const DEV: &str = "visual studio,code,vs code,rider,intellij,pycharm,webstorm,clion,android studio,git,github,github desktop,sourcetree,docker,postman,lm studio,ollama,db browser,sqlite,dbeaver,heidisql,putty,winscp,filezilla,terminal,powershell,python,node,unity,unreal,godot,creo,creo parametric,solidworks,autocad,fusion,inventor,catia,matlab,arduino,notepad,sublime,cursor,windsurf,claude,codex";
const SYSTEM: &str = "papierkorb,recycle bin,dieser pc,this pc,computer,systemsteuerung,control panel,einstellungen,settings,netzwerk,network,total commander,explorer,glary utilities,ccleaner,rustdesk,anydesk,teamviewer,remotedesktop,rdp,kaspersky,vpn,defender,wallpaper engine,everything,7 zip,winrar,powertoys,task manager,treiber,driver,bitwarden,keepass";
const RULES: [(Sort, &str); 6] = [(Sort::Games, GAMES), (Sort::Office, OFFICE), (Sort::Media, MEDIA), (Sort::Social, SOCIAL), (Sort::Dev, DEV), (Sort::System, SYSTEM)];
const FOLDERS: [&str; 8] = ["::{645FF040", "::{20D04FE0", "::{5399E694", "::{26EE0668", "::{21EC2020", "::{F02C1A0D", "::{59031A47", "::{018D5C66"];

fn words(t: &str) -> String {
    let l: String = t.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    format!(" {} ", l.split_whitespace().collect::<Vec<_>>().join(" "))
}
fn begins(id: &str, head: &str) -> bool {
    id.get(..head.len()).is_some_and(|h| h.eq_ignore_ascii_case(head))
}
pub fn of(id: &str, name: &str) -> Sort {
    if FOLDERS.iter().any(|f| begins(id, f)) || id.to_lowercase().ends_with(".rdp") {
        return Sort::System;
    }
    let file = if id.starts_with("::") { "".into() } else { std::path::Path::new(id).file_stem().unwrap_or_default().to_string_lossy() };
    let t = words(&format!("{name} {file}"));
    RULES.iter().find(|r| r.1.split(',').any(|w| t.contains(&format!(" {w} ")))).map_or(Sort::Other, |r| r.0)
}

/// Rasterfelder des Hauptbildschirms: erste Lage, Abstand, Anzahl.
struct Grid<'a> {
    at: [i32; 2],
    step: [i32; 2],
    cols: i32,
    rows: i32,
    center: &'a dyn Fn([i32; 2]) -> P,
}
impl Grid<'_> {
    fn new<'a>(work: R, step: [i32; 2], now: &[[i32; 2]], center: &'a dyn Fn([i32; 2]) -> P) -> Grid<'a> {
        let phase = |i: usize| {
            let mut l: Vec<i32> = now.iter().map(|q| q[i].rem_euclid(step[i])).collect();
            l.sort();
            l.get(l.len() / 2).copied().unwrap_or(0)
        };
        let o = [phase(0), phase(1)];
        let (sx, sy) = (step[0] as f64, step[1] as f64);
        let xs: Vec<i32> = (-80..320).map(|k| o[0] + k * step[0]).filter(|x| {
            let c = center([*x, o[1]]).x;
            c - sx * 0.45 >= work.x && c + sx * 0.45 <= work.right()
        }).collect();
        let ys: Vec<i32> = (-80..320).map(|k| o[1] + k * step[1]).filter(|y| {
            let c = center([o[0], *y]).y;
            c - sy * 0.25 >= work.y && c + sy * 0.7 <= work.bottom()
        }).collect();
        Grid { at: [xs.first().copied().unwrap_or(o[0]), ys.first().copied().unwrap_or(o[1])], step, cols: xs.len().max(1) as i32, rows: ys.len().max(1) as i32, center }
    }
    fn cell(&self, c: i32, l: i32) -> P {
        (self.center)([self.at[0] + c * self.step[0], self.at[1] + l * self.step[1]])
    }
}

/// Papierkorb und „Dieser PC“ zuerst, dann die übrigen Systemordner.
fn first(i: &Icon) -> u8 {
    let n = words(&i.name);
    if begins(&i.id, FOLDERS[0]) {
        0
    } else if begins(&i.id, FOLDERS[1]) || n.contains(" dieser pc ") || n.contains(" this pc ") {
        1
    } else if i.id.starts_with("::") {
        2
    } else {
        3
    }
}

struct Table<'a> {
    g: &'a Grid<'a>,
    taken: HashSet<(i32, i32)>,
    out: BTreeMap<String, P>,
    half: i32,
}
impl Table<'_> {
    fn put(&mut self, id: &str, cell: (i32, i32)) -> bool {
        let free = self.taken.insert(cell);
        if free {
            self.out.insert(id.into(), self.g.cell(cell.0, cell.1));
        }
        free
    }
    /// Spaltenweise aus einer Ecke heraus; liefert, wie viele Spalten belegt sind.
    fn corner(&mut self, list: &[&Icon], start: i32, dir: i32, top: bool) -> i32 {
        let (mut used, mut col, mut row) = (0, start, 0);
        for i in list {
            loop {
                if col < 0 || col >= self.g.cols {
                    return used;
                }
                let cell = (col, if top { row } else { self.g.rows - 1 - row });
                let here = col;
                row += 1;
                if row >= self.half {
                    row = 0;
                    col += dir;
                }
                if self.put(&i.id, cell) {
                    used = used.max((here - start).abs() + 1);
                    break;
                }
            }
        }
        used
    }
    /// Zeilenweise um die Mitte, höchstens acht nebeneinander.
    fn middle(&mut self, list: &[&Icon], top: bool) {
        let wide = (list.len() as i32).clamp(1, 8);
        let start = (self.g.cols / 2 - wide / 2).max(0);
        let cells = (0..self.half).flat_map(|l| (0..wide).map(move |k| (k, l)));
        let mut rest = list.iter();
        let mut next = rest.next();
        for (k, l) in cells {
            let Some(i) = next else { return };
            if self.put(&i.id, ((start + k).min(self.g.cols - 1), if top { l } else { self.g.rows - 1 - l })) {
                next = rest.next();
            }
        }
    }
}

fn plan(icons: &[Icon], g: &Grid, blocked: Option<R>) -> BTreeMap<String, P> {
    let mut t = Table { g, taken: HashSet::new(), out: BTreeMap::new(), half: ((g.rows - 1) / 2).max(1) };
    if let Some(b) = blocked {
        let (sx, sy) = (g.step[0] as f64, g.step[1] as f64);
        for c in 0..g.cols {
            for l in 0..g.rows {
                let q = g.cell(c, l);
                if q.x - sx * 0.45 < b.right() && q.x + sx * 0.45 > b.x && q.y - sy * 0.3 < b.bottom() && q.y + sy * 0.6 > b.y {
                    t.taken.insert((c, l));
                }
            }
        }
    }
    let take = |s: Sort| {
        let mut l: Vec<&Icon> = icons.iter().filter(|i| of(&i.id, &i.name) == s).collect();
        l.sort_by_key(|i| (first(i), i.name.to_lowercase()));
        l
    };
    t.corner(&take(Sort::System), 0, 1, true);
    let office = t.corner(&take(Sort::Office), g.cols - 1, -1, true);
    t.corner(&take(Sort::Media), g.cols - 1 - office - (office > 0) as i32, -1, true);
    t.corner(&take(Sort::Dev), 0, 1, false);
    t.corner(&take(Sort::Other), g.cols - 1, -1, false);
    t.middle(&take(Sort::Social), true);
    t.middle(&take(Sort::Games), false);
    for i in icons {
        if t.out.contains_key(&i.id) {
            continue;
        }
        let _ = (0..g.cols).flat_map(|c| (0..g.rows).map(move |l| (c, l))).find(|c| t.put(&i.id, *c));
    }
    t.out
}

/// Neue Lage aller Symbole und wie viele sich bewegen; andere Bildschirme bleiben, wie sie sind.
pub fn prepare(d: &Desk, blocked: Option<R>) -> (Layout, usize) {
    let all = screens::now();
    let mut l = d.snapshot();
    let Some(main) = screens::primary(&all) else { return (l, 0) };
    let mine: Vec<Icon> = d.icons.iter().filter(|i| main.bounds.contains(i.center)).cloned().collect();
    let now: Vec<[i32; 2]> = mine.iter().map(|i| l[&i.id]).collect();
    let center = |q| d.center(q);
    let g = Grid::new(main.area(), [d.step.x.round() as i32, d.step.y.round() as i32], &now, &center);
    let mut n = 0;
    for (id, c) in plan(&mine, &g, blocked) {
        let q = d.item(c);
        n += (l.get(&id) != Some(&q)) as usize;
        l.insert(id, q);
    }
    (l, n)
}

/// Ordnen; vorher entsteht ein Schnappschuss.
/// Wahr: der Helfer räumt auf.
pub fn run() -> Result<(String, bool), String> {
    let key = store::key();
    let mut d = Desk::open()?;
    if d.auto() {
        return Err(t("r.autoArrange").into());
    }
    store::set_snap(&key, &d.snapshot());
    let (l, n) = prepare(&d, None);
    if n == 0 {
        return Ok((t("r.inPlace").into(), false));
    }
    let scene = store::options().restore_mode == "robot";
    if scene {
        super::stage::ready()?;
        drop(d);
        super::stage::play(None, Some(&l), true);
    } else {
        d.restore(&l)?;
    }
    store::set_profile(&key, &l);
    keeper::remember(&key, &l);
    Ok((fill("m.sorted", count(n, "icons")), scene))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kategorien() {
        assert_eq!(of("::{645FF040-5081-101B-9F08-00AA002F954E}", "Papierkorb"), Sort::System);
        assert_eq!(of(r"C:\x\Steam.lnk", "Steam"), Sort::Games);
        assert_eq!(of(r"C:\x\Google Chrome.lnk", "Google Chrome"), Sort::Social);
        assert_eq!(of(r"C:\x\Word.lnk", "Word"), Sort::Office);
        // ganze Wörter: „Codex“ ist Entwicklung, „Passwort“ nicht Word
        assert_eq!(of(r"C:\x\Codex.lnk", "Codex"), Sort::Dev);
        assert_eq!(of(r"C:\x\Passwort.txt", "Passwort"), Sort::Other);
        assert_eq!(of(r"C:\x\Büro.rdp", "Büro"), Sort::System);
    }

    #[test]
    fn jeder_bekommt_ein_eigenes_feld() {
        let center = |q: [i32; 2]| p(q[0] as f64 + 50.0, q[1] as f64 + 30.0);
        let g = Grid::new(r(0.0, 0.0, 1920.0, 1040.0), [100, 100], &[[0, 0], [100, 0]], &center);
        assert_eq!((g.cols, g.rows), (19, 10));
        let names = ["Papierkorb", "Dieser PC", "Steam", "Word", "VLC", "Chrome", "Git", "Brief", "Foto", "Excel", "Docker", "Firefox"];
        let icons: Vec<Icon> = names.iter().map(|n| Icon { id: format!(r"C:\{n}.lnk"), name: n.to_string(), center: p(0.0, 0.0) }).collect();
        let out = plan(&icons, &g, Some(r(0.0, 0.0, 250.0, 400.0)));
        assert_eq!(out.len(), names.len());
        let spots: HashSet<(i32, i32)> = out.values().map(|q| (q.x as i32, q.y as i32)).collect();
        assert_eq!(spots.len(), names.len());
        // links oben ist für die Anzeigen frei
        assert!(out.values().all(|q| q.x > 250.0 || q.y > 400.0));
        assert!(out[r"C:\Word.lnk"].x > 1800.0 && out[r"C:\Word.lnk"].y < 400.0 - 0.0 + 100.0);
        assert!(out[r"C:\Git.lnk"].y > 500.0);
    }
}
