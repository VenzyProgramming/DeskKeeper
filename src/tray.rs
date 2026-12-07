//! Der Hintergrund: Symbol im Infobereich, Hüter, Fenster auf Abruf.

use crate::keeper;
use crate::loc::{self, t};
use crate::{look, store};
use std::mem::size_of;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows::core::{w, HSTRING, PCSTR, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("DeskKeeper.Tray");
const ICON: u32 = WM_APP;
const QUIT: u32 = WM_APP + 1;
/// Explorer neu gestartet: das Symbol muss wieder hin.
static TASKBAR: AtomicU32 = AtomicU32::new(0);

pub const ICO: &[u8] = include_bytes!("../assets/deskkeeper.ico");
/// Bild aus der Symboldatei, das der Größe am nächsten kommt.
pub fn picture(size: i32) -> &'static [u8] {
    let u16_at = |i: usize| u16::from_le_bytes([ICO[i], ICO[i + 1]]) as usize;
    let u32_at = |i: usize| u16_at(i) | u16_at(i + 2) << 16;
    let entry = (0..u16_at(4)).map(|i| 6 + 16 * i).min_by_key(|at| {
        let w = if ICO[*at] == 0 { 256 } else { ICO[*at] as i32 };
        // lieber verkleinern als vergrößern
        if w >= size { w - size } else { (size - w) * 4 }
    });
    entry.map_or(&[], |at| &ICO[u32_at(at + 12)..u32_at(at + 12) + u32_at(at + 8)])
}

// ------------------------------------------------------------------ Start mit Windows

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("DeskKeeper");
pub fn autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, None, None, None) }.is_ok()
}
pub fn set_autostart(on: bool) {
    let Ok(me) = std::env::current_exe() else { return };
    unsafe {
        if on {
            let line: Vec<u16> = format!("\"{}\" --tray --autostart\0", me.display()).encode_utf16().collect();
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(line.as_ptr().cast()), line.len() as u32 * 2);
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
        }
    }
}

// ------------------------------------------------------------------ Fenster

pub fn find_window() -> Option<HWND> {
    // die Klasse heißt bei jedem Fenster dieser Bibliothek so
    unsafe { FindWindowW(w!("Window Class"), NAME) }.ok().filter(|h| !h.is_invalid())
}
pub fn raise(h: HWND) {
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
    }
}
fn show() {
    match find_window() {
        Some(h) => raise(h),
        None => crate::spawn(&["--window"]),
    }
}
/// Vom Fenster aus: auch den Hintergrund beenden.
pub fn quit() {
    unsafe {
        if let Ok(h) = FindWindowW(CLASS, None) {
            let _ = PostMessageW(h, QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

// ------------------------------------------------------------------ Infobereich

unsafe fn entry(h: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, ..Default::default() }
}
unsafe fn add(h: HWND) {
    let n = GetSystemMetrics(SM_CXSMICON);
    let mut e = entry(h);
    e.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    e.uCallbackMessage = ICON;
    e.hIcon = CreateIconFromResourceEx(picture(n), true, 0x30000, n, n, LR_DEFAULTCOLOR).unwrap_or_default();
    "DeskKeeper".encode_utf16().zip(e.szTip.iter_mut()).for_each(|(c, to)| *to = c);
    // beim Anmelden ist die Taskleiste manchmal noch nicht so weit
    if !Shell_NotifyIconW(NIM_ADD, &e).as_bool() {
        SetTimer(h, 1, 3000, None);
    } else {
        let _ = KillTimer(h, 1);
    }
    let _ = DestroyIcon(e.hIcon);
}

/// Menüs dunkel, wenn Windows dunkel ist.
unsafe fn dark_menus() {
    type Mode = unsafe extern "system" fn(i32) -> i32;
    if let Ok(m) = LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) {
        if let Some(f) = GetProcAddress(m, PCSTR(135 as _)) {
            std::mem::transmute::<_, Mode>(f)(if look::system_dark() { 2 } else { 3 });
        }
        if let Some(f) = GetProcAddress(m, PCSTR(136 as _)) {
            f();
        }
    }
}

unsafe fn menu(h: HWND) {
    let o = store::options();
    loc::choose(&o.language);
    dark_menus();
    let Ok(m) = CreatePopupMenu() else { return };
    let put = |id: usize, key: &str, on: bool| {
        let _ = AppendMenuW(m, if on { MF_STRING | MF_CHECKED } else { MF_STRING }, id, &HSTRING::from(t(key)));
    };
    let line = || drop(AppendMenuW(m, MF_SEPARATOR, 0, None));
    put(1, "tray.open", false);
    put(2, "tray.save", false);
    put(3, "tray.restore", false);
    line();
    put(4, "s.watch", o.watch);
    put(5, "s.autostart", autostart());
    line();
    put(6, "tray.exit", false);
    let _ = SetMenuDefaultItem(m, 1, 0);
    let mut at = POINT::default();
    let _ = GetCursorPos(&mut at);
    // sonst bliebe das Menü beim Klick daneben stehen
    let _ = SetForegroundWindow(h);
    let picked = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, at.x, at.y, 0, h, None);
    let _ = PostMessageW(h, WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(m);
    match picked.0 {
        1 => show(),
        2 => keeper::tell(keeper::SAVE),
        3 => keeper::tell(keeper::RESTORE),
        4 => store::change(|o| o.watch = !o.watch),
        5 => set_autostart(!autostart()),
        6 => leave(h),
        _ => {}
    }
}
unsafe fn leave(h: HWND) {
    keeper::leave();
    if let Some(w) = find_window() {
        let _ = PostMessageW(w, WM_CLOSE, WPARAM(0), LPARAM(0));
    }
    let _ = DestroyWindow(h);
}

unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        ICON => match l.0 as u32 {
            WM_LBUTTONUP => show(),
            WM_RBUTTONUP => menu(h),
            _ => {}
        },
        QUIT => leave(h),
        WM_TIMER => add(h),
        WM_DESTROY => {
            let _ = Shell_NotifyIconW(NIM_DELETE, &entry(h));
            PostQuitMessage(0);
        }
        m if m != 0 && m == TASKBAR.load(Relaxed) => add(h),
        _ => return DefWindowProcW(h, msg, w, l),
    }
    LRESULT(0)
}

/// `quiet`: ohne Fenster. `login`: von Windows gestartet.
pub fn run(quiet: bool, login: bool) {
    unsafe {
        let Ok(_one) = CreateMutexW(None, true, w!("DeskKeeper.Einzeln")) else { return };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !quiet {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                if let Ok(e) = OpenEventW(EVENT_MODIFY_STATE, false, w!("DeskKeeper.Zeigen")) {
                    let _ = SetEvent(e);
                }
            }
            return;
        }
        if let Ok(e) = CreateEventW(None, false, false, w!("DeskKeeper.Zeigen")) {
            let e = e.0 as isize;
            std::thread::spawn(move || {
                while WaitForSingleObject(HANDLE(e as *mut _), INFINITE) == WAIT_OBJECT_0 {
                    show();
                }
            });
        }
        crate::screens::real_pixels();
        keeper::serve(login);
        TASKBAR.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
        let me = GetModuleHandleW(None).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: me.into(), lpszClassName: CLASS, ..Default::default() });
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, CLASS, w!(""), WS_POPUP, 0, 0, 0, 0, None, None, me, None) else { return };
        add(h);
        if !quiet && !store::options().start_minimized {
            show();
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_in_jeder_groesse() {
        for n in [16, 20, 24, 32, 48, 64, 256] {
            assert!(picture(n).starts_with(b"\x89PNG"), "{n}");
        }
    }
}
