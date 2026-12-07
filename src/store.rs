//! Gespeicherte Anordnungen unter %LOCALAPPDATA%\DeskKeeper.

use super::geo::*;
use super::keeper;
use super::screens::{self, Kind, Screen};
use crate::files;
use crate::loc::{count, t};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use windows::Win32::System::SystemInformation::GetLocalTime;

/// Symbol → Lage in der Ansicht des Explorers.
pub type Layout = BTreeMap<String, [i32; 2]>;
/// Nachschlagen ohne Rücksicht auf Groß- und Kleinschreibung.
pub fn get<'a, T>(l: &'a BTreeMap<String, T>, id: &str) -> Option<&'a T> {
    l.get(id).or_else(|| l.iter().find(|e| e.0.eq_ignore_ascii_case(id)).map(|e| e.1))
}

/// Wo ein Symbol liegt, unabhängig von der Anordnung der Bildschirme.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Place {
    pub monitor: String,
    pub dx: f64,
    pub dy: f64,
    pub fx: f64,
    pub fy: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default)]
    pub dpi: i32,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Options {
    pub watch: bool,
    /// instant oder robot
    pub restore_mode: String,
    pub restore_at_login: bool,
    pub restore_at_start: bool,
    pub auto_snapshot_minutes: i64,
    pub save_on_shutdown: bool,
    pub save_on_user_switch: bool,
    pub save_on_exit: bool,
    pub keep_grid: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub remember_window: bool,
    /// system, dark oder light
    pub theme: String,
    /// auto, de, en oder ru
    pub language: String,
    /// Lage des Fensters: links, oben, breit, hoch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<[f64; 4]>,
    #[serde(flatten)]
    pub rest: serde_json::Map<String, Value>,
}
impl Default for Options {
    fn default() -> Self {
        Options {
            watch: true,
            restore_mode: "instant".into(),
            restore_at_login: true,
            restore_at_start: true,
            auto_snapshot_minutes: 0,
            save_on_shutdown: true,
            save_on_user_switch: true,
            save_on_exit: true,
            keep_grid: true,
            start_minimized: false,
            close_to_tray: true,
            remember_window: true,
            theme: "system".into(),
            language: "auto".into(),
            window: None,
            rest: Default::default(),
        }
    }
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Choice {
    pub weapon: String,
    pub skin: String,
    pub helper: String,
}
impl Default for Choice {
    fn default() -> Self {
        Choice { weapon: "jericho".into(), skin: "graphit".into(), helper: "dume".into() }
    }
}

pub fn folder() -> PathBuf {
    files::local().join("DeskKeeper")
}
fn profiles() -> PathBuf {
    folder().join("profile")
}
fn hash(key: &str) -> String {
    Sha256::digest(key.as_bytes()).iter().take(8).map(|b| format!("{b:02X}")).collect()
}
fn load<T: DeserializeOwned>(f: &Path) -> Option<T> {
    let t = std::fs::read_to_string(f).ok()?;
    serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()
}
fn save<T: Serialize>(f: &Path, what: &T) {
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(b) = serde_json::to_vec(what) {
        if let Err(e) = files::replace(f, &b) {
            note(&e);
        }
    }
}
/// Ablauf mitschreiben.
pub fn note(text: &str) {
    use std::io::Write;
    let t = unsafe { GetLocalTime() };
    let _ = std::fs::create_dir_all(folder());
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(folder().join("protokoll.txt")) {
        let _ = write!(f, "{:04}-{:02}-{:02}T{:02}:{:02}:{:02} {text}\r\n", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    }
}

pub fn options() -> Options {
    load(&folder().join("einstellungen.json")).unwrap_or_default()
}
pub fn set_options(o: &Options) {
    save(&folder().join("einstellungen.json"), o);
}
/// Eine Einstellung ändern, ohne die übrigen anzufassen.
pub fn change(f: impl FnOnce(&mut Options)) {
    let mut o = options();
    f(&mut o);
    set_options(&o);
}
pub fn choice() -> Choice {
    load(&folder().join("auswahl.json")).unwrap_or_default()
}
pub fn set_choice(c: &Choice) {
    save(&folder().join("auswahl.json"), c);
}

// ------------------------------------------------------------------ Schlüssel einer Anordnung

#[derive(Clone, PartialEq, Debug)]
pub struct Part {
    pub hardware: String,
    pub bounds: [i32; 4],
    pub primary: bool,
    pub dpi: i32,
}
impl Part {
    fn text(&self) -> String {
        let [x, y, w, h] = self.bounds;
        let at = if self.hardware.is_empty() { String::new() } else { format!("{}@", self.hardware) };
        format!("{at}{x},{y},{w},{h},{},{}", self.primary as u8, self.dpi)
    }
    pub fn rect(&self) -> R {
        let [x, y, w, h] = self.bounds.map(f64::from);
        r(x, y, w, h)
    }
}
fn compose(parts: &[Part]) -> String {
    let mut l: Vec<String> = parts.iter().map(Part::text).collect();
    l.sort();
    l.join(";")
}
pub fn key_of(all: &[Screen]) -> String {
    let b = |s: &Screen| [s.bounds.x as i32, s.bounds.y as i32, s.bounds.w as i32, s.bounds.h as i32];
    compose(&all.iter().map(|s| Part { hardware: s.hardware.clone(), bounds: b(s), primary: s.primary, dpi: s.dpi }).collect::<Vec<_>>())
}
pub fn key() -> String {
    key_of(&screens::now())
}
pub fn split(key: &str) -> Vec<Part> {
    key.split(';')
        .filter_map(|t| {
            let (hardware, rest) = t.rsplit_once('@').unwrap_or(("", t));
            let f: Vec<&str> = rest.split(',').collect();
            let n = |i: usize| f.get(i)?.parse::<i32>().ok();
            Some(Part { hardware: hardware.into(), bounds: [n(0)?, n(1)?, n(2)?, n(3)?], primary: *f.get(4)? == "1", dpi: n(5).unwrap_or(96) })
        })
        .collect()
}
fn sorted(key: &str) -> Vec<Part> {
    let mut l = split(key);
    l.sort_by_key(|q| (!q.primary, q.bounds[0]));
    l
}
pub fn describe(key: &str) -> String {
    let l = sorted(key);
    let mut s = count(l.len(), "screens");
    for q in &l {
        s += &format!(" · {}×{}", q.bounds[2], q.bounds[3]);
        if q.dpi != 96 {
            s += &format!(" ({} %)", q.dpi * 100 / 96);
        }
    }
    s
}

/// Dieselben Bildschirme, nur mit verfälschter Skalierung gemessen.
fn twin(a: &str, real: &str) -> bool {
    let (a, b) = (sorted(a), sorted(real));
    if a.is_empty() || a.len() != b.len() || a.iter().any(|q| q.dpi != a[0].dpi) {
        return false;
    }
    let close = |x: &Part, y: &Part| {
        let f = x.dpi as f64 / y.dpi.max(1) as f64;
        let other = !x.hardware.is_empty() && !y.hardware.is_empty() && x.hardware != y.hardware;
        x.primary == y.primary && !other && (x.bounds[2] as f64 - y.bounds[2] as f64 * f).abs() <= 2.0 && (x.bounds[3] as f64 - y.bounds[3] as f64 * f).abs() <= 2.0
    };
    a.iter().zip(&b).all(|(x, y)| close(x, y)) && a.iter().zip(&b).any(|(x, y)| x.dpi != y.dpi)
}
/// Anordnungen aus der Zeit ohne Gerätekennung auf die neuen Schlüssel umstellen.
pub fn migrate() {
    let mut keys = index();
    let mut moved = false;
    for i in 0..keys.len() {
        let parts = split(&keys[i]);
        if parts.is_empty() || parts.iter().any(|q| !q.hardware.is_empty()) {
            continue;
        }
        let saved: Vec<Value> = load(&file(&keys[i], "-bildschirme")).unwrap_or_default();
        let device = |q: &Part| {
            let same = |m: &&Value| ["X", "Y", "W", "H"].iter().zip(q.bounds).all(|(k, n)| m[*k].as_f64().is_some_and(|v| v as i32 == n));
            saved.iter().find(same)?["Id"].as_str().filter(|id| id.starts_with(r"\\?\")).map(|id| Part { hardware: id.into(), ..q.clone() })
        };
        let Some(full) = parts.iter().map(device).collect::<Option<Vec<_>>>() else { continue };
        let new = compose(&full);
        if keys.contains(&new) {
            continue;
        }
        let (old_hash, new_hash) = (hash(&keys[i]), hash(&new));
        for f in ours(&keys[i]) {
            let name = f.file_name().unwrap_or_default().to_string_lossy().replacen(&old_hash, &new_hash, 1);
            let to = profiles().join(name);
            if !to.exists() {
                let _ = std::fs::rename(&f, to);
            }
        }
        keys[i] = new;
        moved = true;
    }
    if moved {
        save(&profiles().join("anordnungen.json"), &keys);
    }
}

/// Anordnung als Datei zum Mitnehmen.
pub fn export(to: &Path, key: &str, l: &Layout) -> Result<(), String> {
    let all: Vec<Value> = screens_of(key).iter().map(meta).collect();
    let text = serde_json::to_vec_pretty(&json!({ "App": "DeskKeeper", "Key": key, "Screens": all, "Icons": l })).map_err(|e| e.to_string())?;
    files::replace(to, &text)
}
pub fn import(from: &Path) -> Result<Layout, String> {
    let all: Option<Value> = load(from);
    let icons = all.filter(|v| v["App"] == "DeskKeeper").and_then(|v| serde_json::from_value::<Layout>(v["Icons"].clone()).ok());
    icons.filter(|l| !l.is_empty()).ok_or_else(|| t("m.badFile").into())
}

/// Verfälschte Anordnungen beiseitelegen; nichts wird gelöscht.
pub fn quarantine(current: &str) -> usize {
    let mut keys = index();
    let odd: Vec<String> = keys.iter().filter(|k| *k != current && twin(k, current)).cloned().collect();
    for k in &odd {
        let bin = profiles().join("quarantaene-dpi");
        let _ = std::fs::create_dir_all(&bin);
        for f in ours(k) {
            let _ = std::fs::rename(&f, bin.join(f.file_name().unwrap_or_default()));
        }
        keys.retain(|x| x != k);
    }
    if !odd.is_empty() {
        save(&profiles().join("anordnungen.json"), &keys);
    }
    odd.len()
}
fn ours(key: &str) -> Vec<PathBuf> {
    let h = hash(key);
    let all = std::fs::read_dir(profiles()).into_iter().flatten().flatten();
    all.map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&h))).collect()
}
fn index() -> Vec<String> {
    load(&profiles().join("anordnungen.json")).unwrap_or_default()
}

// ------------------------------------------------------------------ Stände

fn file(key: &str, what: &str) -> PathBuf {
    profiles().join(format!("{}{what}.json", hash(key)))
}
fn read(f: &Path) -> Option<Layout> {
    let all: BTreeMap<String, Vec<i32>> = load(f)?;
    Some(all.into_iter().filter_map(|(k, v)| Some((k, v.try_into().ok()?))).collect())
}
/// Schlüssel aus der Zeit ohne Skalierung.
fn legacy(key: &str) -> String {
    let t = |q: &Part| format!("{},{},{},{},{}", q.bounds[0], q.bounds[1], q.bounds[2], q.bounds[3], q.primary as u8);
    split(key).iter().map(t).collect::<Vec<_>>().join(";")
}
/// Von Hand gemerkter Stand.
pub fn profile(key: &str) -> Option<Layout> {
    read(&file(key, "")).or_else(|| read(&file(&legacy(key), "")))
}
/// Laufend mitgeführter Stand.
pub fn auto(key: &str) -> Option<Layout> {
    read(&file(key, "-auto")).or_else(|| profile(key))
}
pub fn set_profile(key: &str, l: &Layout) {
    save(&file(key, ""), l);
    remember(key);
}
pub fn set_auto(key: &str, l: &Layout) {
    save(&file(key, "-auto"), l);
    remember(key);
}
fn remember(key: &str) {
    let now = screens::now();
    if key == key_of(&now) {
        save(&file(key, "-bildschirme"), &now.iter().map(meta).collect::<Vec<_>>());
    }
    let mut keys = index();
    if !keys.iter().any(|k| k == key) {
        keys.push(key.into());
        save(&profiles().join("anordnungen.json"), &keys);
    }
}
fn meta(s: &Screen) -> Value {
    json!({ "Id": s.id, "Number": s.number, "Maker": s.maker, "X": s.bounds.x, "Y": s.bounds.y, "W": s.bounds.w, "H": s.bounds.h, "Primary": s.primary,
        "Kind": s.kind as u8, "Model": s.model, "Diagonal": s.diagonal, "Dpi": s.dpi })
}
/// Geräte einer Anordnung.
pub fn screens_of(key: &str) -> Vec<Screen> {
    let parts = split(key);
    let saved: Vec<Value> = load(&file(key, "-bildschirme")).unwrap_or_default();
    if !saved.is_empty() {
        return saved
            .iter()
            .map(|m| {
                let n = |k: &str| m[k].as_f64().unwrap_or(0.0);
                let t = |k: &str| m[k].as_str().unwrap_or_default().to_string();
                let bounds = r(n("X"), n("Y"), n("W"), n("H"));
                let dpi = Some(n("Dpi") as i32).filter(|d| *d > 0).or_else(|| parts.iter().find(|q| q.rect() == bounds).map(|q| q.dpi)).unwrap_or(0);
                Screen { id: t("Id"), bounds, primary: m["Primary"] == true, number: n("Number") as i64, maker: t("Maker"), model: t("Model"), kind: Kind::from(n("Kind") as i64), diagonal: n("Diagonal"), dpi, ..Default::default() }
            })
            .collect();
    }
    let now = screens::now();
    if key == key_of(&now) {
        return now;
    }
    let of = |(i, q): (usize, Part)| Screen { bounds: q.rect(), id: q.hardware, primary: q.primary, number: i as i64 + 1, dpi: q.dpi, ..Default::default() };
    sorted(key).into_iter().enumerate().map(of).collect()
}

pub struct Known {
    pub key: String,
    pub count: usize,
    pub saved: SystemTime,
}
pub fn known(now: &str) -> Vec<Known> {
    let mut keys = index();
    if !keys.iter().any(|k| k == now) {
        keys.push(now.into());
    }
    keys.into_iter()
        .filter_map(|k| {
            let f = [file(&k, "-auto"), file(&k, ""), file(&legacy(&k), "")].into_iter().find(|f| f.is_file())?;
            Some(Known { count: read(&f)?.len(), saved: f.metadata().ok()?.modified().ok()?, key: k })
        })
        .collect()
}

// ------------------------------------------------------------------ Plätze je Gerät

pub type Places = BTreeMap<String, Place>;
pub fn set_places(key: &str, l: &Places) {
    save(&file(key, "-plaetze"), l);
}
/// Alle gemerkten Plätze mit den Geräten ihrer Anordnung, jüngste zuerst.
pub fn places() -> Vec<(Places, HashSet<String>)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(profiles()).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let (Some(stem), Some(l)) = (name.strip_suffix("-plaetze.json"), load::<Places>(&e.path())) else { continue };
        let devices: Vec<Value> = load(&profiles().join(format!("{stem}-bildschirme.json"))).unwrap_or_default();
        let mut set: HashSet<String> = devices.iter().filter_map(|d| Some(d["Id"].as_str()?.into())).collect();
        if set.is_empty() {
            set = l.values().map(|q| q.monitor.clone()).collect();
        }
        out.push((e.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH), l, set));
    }
    out.sort_by_key(|o| std::cmp::Reverse(o.0));
    out.into_iter().map(|o| (o.1, o.2)).collect()
}

// ------------------------------------------------------------------ Schnappschüsse

fn stamp() -> String {
    let t = unsafe { GetLocalTime() };
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}
#[derive(Clone, Debug)]
pub struct Snap {
    pub file: PathBuf,
    /// JJJJMMTT-hhmmss
    pub stamp: String,
    pub count: usize,
    pub auto: bool,
}
pub fn snaps(key: &str) -> Vec<Snap> {
    let head = format!("{}-snap-", hash(key));
    let mut l: Vec<Snap> = ours(key)
        .into_iter()
        .filter_map(|f| {
            let name = f.file_stem()?.to_string_lossy().into_owned();
            let rest = name.strip_prefix(&head)?;
            let stamp = rest.trim_end_matches("-auto").to_string();
            Some(Snap { auto: rest.ends_with("-auto"), count: read(&f)?.len(), stamp, file: f })
        })
        .collect();
    l.sort_by(|a, b| b.stamp.cmp(&a.stamp));
    l
}
pub fn snap_layout(f: &Path) -> Option<Layout> {
    read(f)
}
pub fn set_snap(key: &str, l: &Layout) {
    save(&file(key, &format!("-snap-{}", stamp())), l);
    set_profile(key, l);
}
/// Von selbst angelegt: nur wenn sich etwas geändert hat, höchstens zwanzig je Anordnung.
pub fn auto_snap(key: &str, l: &Layout) -> bool {
    if snaps(key).first().and_then(|s| read(&s.file)).is_some_and(|last| !keeper::differs(&last, l)) {
        return false;
    }
    save(&file(key, &format!("-snap-{}-auto", stamp())), l);
    for old in snaps(key).iter().filter(|s| s.auto).skip(20) {
        remove_snap(&old.file);
    }
    true
}
/// In den eigenen Papierkorb; über hundert fallen die ältesten heraus.
pub fn remove_snap(f: &Path) {
    let bin = profiles().join("papierkorb");
    let _ = std::fs::create_dir_all(&bin);
    let _ = std::fs::rename(f, bin.join(f.file_name().unwrap_or_default()));
    let all = std::fs::read_dir(&bin).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json"));
    let mut l: Vec<_> = all.filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p))).collect();
    l.sort_by_key(|e| std::cmp::Reverse(e.0));
    for e in l.iter().skip(100) {
        let _ = std::fs::remove_file(&e.1);
    }
}

// ------------------------------------------------------------------ Sicherung während einer Szene

fn pending_file() -> PathBuf {
    folder().join("laufende-szene.json")
}
pub fn pending() -> bool {
    pending_file().exists()
}
/// Sekunden seit der Sicherung.
pub fn pending_age() -> u64 {
    pending_file().metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(0, |d| d.as_secs())
}
pub fn set_pending(l: &Layout) {
    save(&pending_file(), l);
}
pub fn load_pending() -> Option<Layout> {
    read(&pending_file())
}
pub fn clear_pending() {
    let _ = std::fs::remove_file(pending_file());
}

// ------------------------------------------------------------------ Geräte merken

pub fn remember_devices(all: &[Screen]) {
    let f = profiles().join("geraete.json");
    let mut known: serde_json::Map<String, Value> = load(&f).unwrap_or_default();
    let mut changed = false;
    for s in all.iter().filter(|s| !s.hardware.is_empty()) {
        let seen = json!(format!("{}x{}@{}", s.bounds.w as i32, s.bounds.h as i32, s.dpi));
        let e = known.entry(s.hardware.clone()).or_insert_with(|| json!({ "Name": s.model, "NativeWidth": s.native.0, "NativeHeight": s.native.1, "Seen": [] }));
        if let Some(l) = e["Seen"].as_array_mut().filter(|l| !l.contains(&seen)) {
            l.push(seen);
            changed = true;
        }
    }
    if changed {
        save(&f, &known);
    }
}
