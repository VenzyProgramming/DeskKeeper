//! DeskKeeper merkt sich die Desktopsymbole je Bildschirmanordnung und stellt sie zurück.
//!
//! Drei Rollen in einem Programm: der Hintergrund mit dem Symbol im Infobereich und dem Hüter (ohne Angabe),
//! das Fenster auf Abruf (`--window`) und eine Szene auf dem Desktop (`--scene`).

#![cfg_attr(not(test), windows_subsystem = "windows")]

mod controls;
mod demo;
mod files;
mod icons;
mod keeper;
mod loc;
mod look;
mod screens;
mod shell;
mod sort;
mod stage;
mod store;
mod texts;
mod tray;
mod ui;
mod view;

mod geo {
    //! Punkte, Vektoren und Rechtecke.
    pub use deskkeeper_scenes::geo::*;
}

/// Dasselbe Programm in einer anderen Rolle.
pub fn spawn(args: &[&str]) {
    let Ok(me) = std::env::current_exe() else { return };
    match std::process::Command::new(me).args(args.iter().filter(|a| !a.is_empty())).spawn() {
        Ok(p) => unsafe {
            // das neue Fenster darf nach vorn
            let _ = windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(p.id());
        },
        Err(e) => store::note(&e.to_string()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let role = args.first().map(String::as_str).unwrap_or_default();
    if role == "--pictures" {
        demo::turn_on();
    }
    if !demo::on() {
        std::panic::set_hook(Box::new(|e| store::note(&format!("error: {e}"))));
    }
    loc::choose(&demo::language().unwrap_or_else(|| store::options().language));
    match role {
        "--pictures" => ui::pictures(args.get(1).map(String::as_str).unwrap_or(".")),
        "--scene" => stage::run(&args[1..]),
        "--window" => ui::run(),
        _ if demo::on() => ui::run(),
        _ => tray::run(args.iter().any(|a| a == "--tray"), args.iter().any(|a| a == "--autostart")),
    }
}
