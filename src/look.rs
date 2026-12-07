//! Erscheinungsbild wie Windows 10 oder 11, hell oder dunkel, mit der Akzentfarbe des Systems.

use eframe::egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId};
use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::*;

#[derive(Clone)]
pub struct Look {
    pub win10: bool,
    pub dark: bool,
    pub bg: Color32,
    pub nav: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub stroke: Color32,
    pub selected: Color32,
    pub hover: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub tertiary: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_text: Color32,
    pub accent_soft: Color32,
    pub button: Color32,
    pub button_hover: Color32,
    pub button_stroke: Color32,
    pub toggle_off: Color32,
    pub knob_off: Color32,
    pub knob_on: Color32,
    pub thumb: Color32,
    pub thumb_hover: Color32,
    pub tip: Color32,
    pub tip_line: Color32,
    pub radius: f32,
    pub button_radius: f32,
}

pub fn number(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as *mut _), Some(&mut n)) }.is_ok().then_some(v)
}
pub fn system_dark() -> bool {
    number(w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), w!("AppsUseLightTheme")) == Some(0)
}
fn accent() -> Color32 {
    // rückwärts abgelegt: Deckkraft, Blau, Grün, Rot
    number(w!("Software\\Microsoft\\Windows\\DWM"), w!("AccentColor")).map_or(Color32::from_rgb(0x00, 0x78, 0xD4), |v| Color32::from_rgb(v as u8, (v >> 8) as u8, (v >> 16) as u8))
}
fn build() -> u32 {
    let (mut text, mut n) = ([0u16; 32], 64u32);
    let got = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), w!("CurrentBuildNumber"), RRF_RT_REG_SZ, None, Some(text.as_mut_ptr().cast()), Some(&mut n)) };
    if got.is_err() {
        return 0;
    }
    String::from_utf16_lossy(&text).trim_end_matches('\0').parse().unwrap_or(0)
}
fn ten() -> bool {
    match std::env::var("DESKKEEPER_LOOK").as_deref() {
        Ok("win10") => true,
        Ok("win11") => false,
        _ => build() < 22000,
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}
/// Durchscheinend, wie Windows mischt.
pub fn glass(c: Color32, a: u8) -> Color32 {
    let m = |x: u8| (x as u32 * a as u32 / 255) as u8;
    Color32::from_rgba_premultiplied(m(c.r()), m(c.g()), m(c.b()), a)
}
pub const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl Look {
    /// `theme`: system, dark oder light.
    pub fn new(theme: &str) -> Look {
        let theme = std::env::var("DESKKEEPER_THEME").unwrap_or_else(|_| theme.into());
        let dark = match theme.as_str() {
            "dark" => true,
            "light" => false,
            _ => system_dark(),
        };
        let win10 = ten();
        let base = if crate::demo::on() { hex(0x0078D4) } else { accent() };
        // im dunklen Design hellt Windows 11 die Akzentfarbe auf, im hellen dunkelt es sie ab
        let shown = match (win10, dark) {
            (true, _) => base,
            (_, true) => mix(base, Color32::WHITE, 0.45),
            _ => mix(base, Color32::BLACK, 0.12),
        };
        let bright = (0.2126 * shown.r() as f32 + 0.7152 * shown.g() as f32 + 0.0722 * shown.b() as f32) / 255.0 > 0.55;
        let pick = |d10, d11, l10, l11| hex(if dark { if win10 { d10 } else { d11 } } else if win10 { l10 } else { l11 });
        let one = |d, l| hex(if dark { d } else { l });
        Look {
            win10,
            dark,
            bg: pick(0x000000, 0x202020, 0xFFFFFF, 0xF3F3F3),
            nav: pick(0x1F1F1F, 0x1C1C1C, 0xF2F2F2, 0xEEEEEE),
            card: pick(0x1F1F1F, 0x2B2B2B, 0xF2F2F2, 0xFBFBFB),
            card_hover: pick(0x2B2B2B, 0x323232, 0xE6E6E6, 0xF6F6F6),
            stroke: pick(0x333333, 0x1D1D1D, 0xE6E6E6, 0xE5E5E5),
            selected: pick(0x333333, 0x2D2D2D, 0xDADADA, 0xEAEAEA),
            hover: pick(0x2B2B2B, 0x2A2A2A, 0xE6E6E6, 0xEDEDED),
            text: one(0xFFFFFF, 0x1B1B1B),
            secondary: one(0xC8C8C8, 0x5D5D5D),
            tertiary: one(0x9D9D9D, 0x6E6E6E),
            accent: shown,
            accent_hover: mix(shown, if dark { Color32::BLACK } else { Color32::WHITE }, 0.1),
            accent_text: if bright { Color32::BLACK } else { Color32::WHITE },
            accent_soft: glass(shown, 0x40),
            button: pick(0x333333, 0x2D2D2D, 0xCCCCCC, 0xFBFBFB),
            button_hover: pick(0x454545, 0x383838, 0xB8B8B8, 0xF1F1F1),
            button_stroke: pick(0x333333, 0x3A3A3A, 0xCCCCCC, 0xE0E0E0),
            toggle_off: one(0x9D9D9D, 0x5D5D5D),
            knob_off: pick(0xFFFFFF, 0xCFCFCF, 0x5D5D5D, 0x5D5D5D),
            knob_on: pick(0xFFFFFF, 0x000000, 0xFFFFFF, 0xFFFFFF),
            thumb: one(0x5A5A5A, 0xA0A0A0),
            thumb_hover: one(0x8A8A8A, 0x707070),
            tip: one(0x2C2C2C, 0xF9F9F9),
            tip_line: one(0x3E3E3E, 0xE0E0E0),
            radius: if win10 { 0.0 } else { 8.0 },
            button_radius: if win10 { 0.0 } else { 4.0 },
        }
    }
    /// Leichter Schleier über dem Grund: hell im dunklen Design, dunkel im hellen.
    pub fn veil(&self, a: u8) -> Color32 {
        if self.dark {
            glass(Color32::WHITE, a)
        } else {
            Color32::from_black_alpha(a)
        }
    }
    pub fn fonts(&self, ctx: &Context) {
        let dir = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()) + "\\Fonts\\";
        let mut f = FontDefinitions::empty();
        let mut add = |name: &str, files: &[&str]| {
            let mut list = Vec::new();
            for file in files {
                if let Ok(b) = std::fs::read(dir.clone() + file) {
                    f.font_data.insert(file.to_string(), FontData::from_owned(b));
                    list.push(file.to_string());
                }
            }
            f.families.insert(FontFamily::Name(name.into()), list.clone());
            if name == "plain" {
                f.families.insert(FontFamily::Proportional, list.clone());
                f.families.insert(FontFamily::Monospace, list);
            }
        };
        add("plain", &["segoeui.ttf", "seguisym.ttf", "arial.ttf"]);
        add("bold", &["seguisb.ttf", "segoeui.ttf", "seguisym.ttf"]);
        add("title", if self.win10 { &["segoeuil.ttf", "segoeui.ttf"] } else { &["seguisb.ttf", "segoeui.ttf"] });
        add("icons", if self.win10 { &["segmdl2.ttf", "SegoeIcons.ttf"] } else { &["SegoeIcons.ttf", "segmdl2.ttf"] });
        ctx.set_fonts(f);
    }
}

pub fn plain(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("plain".into()))
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
pub fn title(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("title".into()))
}
pub fn symbol(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}
