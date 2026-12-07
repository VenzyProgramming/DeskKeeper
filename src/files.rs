//! Dateien: sicher ersetzen, Öffnen- und Speichern-Dialog.

use std::path::{Path, PathBuf};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;

/// Schreibt neben das Ziel und tauscht erst dann, damit nie eine halbe Datei zurückbleibt.
pub fn replace(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = target.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let temp = dir.join(format!(".{}-{}.tmp", std::process::id(), std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos())));
    let done = std::fs::File::create(&temp)
        .and_then(|mut f| {
            std::io::Write::write_all(&mut f, bytes)?;
            f.sync_all()
        })
        .and_then(|_| std::fs::rename(&temp, target));
    if done.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    done.map_err(|e| e.to_string())
}

/// %LOCALAPPDATA%
pub fn local() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default()
}

/// Dialog für Anordnungen; der Faden braucht COM.
pub fn ask(save: bool, name: &str, owner: isize) -> Option<PathBuf> {
    unsafe {
        let class = if save { FileSaveDialog } else { FileOpenDialog };
        let d: IFileDialog = CoCreateInstance(&class, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("DeskKeeper"), pszSpec: w!("*.deskkeeper") }]).ok()?;
        let _ = d.SetDefaultExtension(w!("deskkeeper"));
        if !name.is_empty() {
            let _ = d.SetFileName(&HSTRING::from(name));
        }
        let _ = d.SetOptions(d.GetOptions().ok()? | FOS_FORCEFILESYSTEM);
        d.Show(HWND(owner as *mut _)).ok()?;
        let p = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = PCWSTR(p.0).to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(p.0 as *const _));
        path
    }
}
