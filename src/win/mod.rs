//! Windows: finestre, messaggi, tasti, icona accanto all'orologio. Tutto il resto del programma non sa su quale sistema gira.
//! Le stesse funzioni, con gli stessi nomi, ci sono in `linux/mod.rs`.
pub mod audio;
pub mod canvas;
pub mod frames;
pub mod gpu;
pub mod image;
pub mod music;
pub mod ping;
pub mod power;
pub mod sensors;
pub mod startup;
pub mod web;
/// I caratteri della versione Linux, da confrontare con quelli di DirectWrite.
#[cfg(test)]
#[path = "../linux/font.rs"]
#[allow(dead_code)]
mod font;
#[cfg(test)]
#[path = "../linux/dates.rs"]
mod dates;

use crate::{config::*, gfx::{Gfx, Res}, idle, lang::{self, tr, K}, ui::{self, Act}, *};
use std::{os::windows::fs::MetadataExt, path::Path};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Dwm::*, Gdi::*};
use windows::Win32::{Globalization::GetDateFormatEx, Storage::FileSystem::FileTimeToLocalFileTime, System::Time::FileTimeToSystemTime};
use windows::Win32::System::{DataExchange::*, LibraryLoader::*, Memory::*, Ole::CF_DIB, SystemInformation::GetLocalTime, Threading::*};
use windows::Win32::UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*};
pub use windows::core::Result;
pub use windows::Win32::Foundation::{POINT as Point, RECT as Rect, SYSTEMTIME as Time};
pub use windows_numerics::Vector2;

/// Finestra e schermo.
pub type Win = HWND;
pub type Screen = HMONITOR;

const WM_TRAY: u32 = WM_APP + 1;
const WM_OPEN: u32 = WM_APP + 2;
const WM_GRAB: u32 = WM_APP + 3;
const WM_NEWS: u32 = WM_APP + 4;
const WM_RESTART: u32 = WM_APP + 5;
const CLASS: PCWSTR = w!("HudOverlay");
/// Programmi a schermo intero che non sono giochi.
pub const NOT_GAMES: &[&str] = &["hud", "explorer", "dwm", "chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "vlc", "mpv", "mpc-hc64", "powerpnt", "code", "devenv",
    "discord", "obs64", "steam", "steamwebhelper", "epicgameslauncher", "searchhost", "startmenuexperiencehost", "shellexperiencehost", "lockapp", "windowsterminal", "snippingtool", "spotify",
    "taskmgr", "applicationframehost", "systemsettings", "shellhost", "notepad", "cmd", "powershell", "pwsh", "conhost", "slack", "teams", "ms-teams", "outlook", "winword", "excel", "whatsapp", "telegram"];
thread_local!(static ICON: std::cell::Cell<HICON> = const { std::cell::Cell::new(HICON(std::ptr::null_mut())) });

// ---------- finestre e schermi ----------
/// Finestre tipiche dei programmi da scrivania (browser, app Electron, WinUI, WPF, terminali): mai giochi, se non a schermo intero.
pub fn desktop_class(c: &str) -> bool {
    ["Chrome_WidgetWin", "MozillaWindowClass", "WinUIDesktop", "ApplicationFrameWindow", "Windows.UI", "HwndWrapper", "ConsoleWindowClass", "CASCADIA", "CabinetWClass", "WindowsForms", "#32770", "Shell_", "XamlExplorer", "Notepad", "OpusApp", "XLMAIN"]
        .iter().any(|p| c.starts_with(p))
}
pub fn class_name(w: HWND) -> String { let mut b = [0u16; 128]; let n = unsafe { GetClassNameW(w, &mut b) }; String::from_utf16_lossy(&b[..n.max(0) as usize]) }
pub fn exe_path(pid: u32) -> Option<PathBuf> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut b, mut n) = ([0u16; 512], 512);
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(String::from_utf16_lossy(&b[..n as usize]).into())
    }
}
pub fn alive(pid: u32) -> bool {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let mut c = 0;
        let r = GetExitCodeProcess(h, &mut c);
        let _ = CloseHandle(h);
        r.is_ok() && c == STILL_ACTIVE.0 as u32
    }
}
pub fn title(w: HWND) -> String { let mut b = [0u16; 256]; let n = unsafe { GetWindowTextW(w, &mut b) }; String::from_utf16_lossy(&b[..n.max(0) as usize]) }
pub fn monitor(m: HMONITOR) -> (RECT, f32) {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut x, mut y) = (96, 96);
    unsafe { let _ = GetMonitorInfoW(m, &mut i); let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y); }
    (i.rcMonitor, x as f32 / 96.0)
}

pub fn screen_at(p: POINT) -> Option<HMONITOR> { let m = unsafe { MonitorFromPoint(p, MONITOR_DEFAULTTONULL) }; (!m.is_invalid()).then_some(m) }
pub fn primary() -> HMONITOR { unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) } }
pub fn screen_of(w: HWND) -> HMONITOR { unsafe { MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST) } }
/// La finestra copre tutto lo schermo.
pub fn covers(w: HWND, m: HMONITOR) -> bool {
    let (s, mut r) = (monitor(m).0, RECT::default());
    unsafe { GetWindowRect(w, &mut r) }.is_ok() && r.left <= s.left && r.top <= s.top && r.right >= s.right && r.bottom >= s.bottom
}
pub fn front() -> HWND { unsafe { GetForegroundWindow() } }
pub fn pid(w: HWND) -> u32 { let mut pid = 0; unsafe { GetWindowThreadProcessId(w, Some(&mut pid)); } pid }
/// Finestra da cui arrivano i fotogrammi: qui basta il processo.
pub fn watch(_: HWND) {}
pub fn now() -> SYSTEMTIME { unsafe { GetLocalTime() } }
pub fn visible(w: HWND) -> bool { unsafe { IsWindowVisible(w).as_bool() } }
pub fn iconic(w: HWND) -> bool { unsafe { IsIconic(w).as_bool() } }
pub fn hide(w: HWND) { unsafe { let _ = ShowWindow(w, SW_HIDE); } }
/// Mostra la HUD senza togliere la tastiera al gioco.
pub fn show(w: HWND) { unsafe { let _ = ShowWindow(w, SW_SHOWNOACTIVATE); } }
/// Alcuni giochi si rimettono in cima: si riafferma la posizione senza ridisegnare.
pub fn on_top(w: HWND) { unsafe { let _ = SetWindowPos(w, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }
/// Misura dell'interno, in pixel.
pub fn size(w: HWND) -> (i32, i32) { let mut r = RECT::default(); unsafe { let _ = GetClientRect(w, &mut r); } (r.right, r.bottom) }
pub fn redraw(w: HWND) { unsafe { let _ = InvalidateRect(Some(w), None, false); } }
/// Copia dei rettangoli del disegno nella finestra, spostati di `at`.
pub fn blit(w: HWND, g: &Gfx, at: POINT, parts: &[[i32; 4]]) {
    unsafe { let dc = GetDC(Some(w)); for [x, y, w, h] in parts { let _ = BitBlt(dc, at.x + x, at.y + y, *w, *h, Some(g.dc()), *x, *y, SRCCOPY); } ReleaseDC(Some(w), dc); }
}
/// Porta sullo schermo il disegno della HUD, tutto o solo la parte cambiata.
pub fn present(w: HWND, g: &Gfx, at: POINT, part: Option<[i32; 4]>) {
    let b = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
    let (size, from, dirty) = (SIZE { cx: g.w, cy: g.h }, POINT::default(), part.map(|[x, y, w, h]| RECT { left: x, top: y, right: x + w, bottom: y + h }));
    let i = UPDATELAYEREDWINDOWINFO { cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32, pptDst: &at, psize: &size, hdcSrc: g.dc(), pptSrc: &from, pblend: &b, dwFlags: ULW_ALPHA, prcDirty: dirty.as_ref().map_or(std::ptr::null(), |r| r), ..Default::default() };
    unsafe { let _ = UpdateLayeredWindowIndirect(w, &i); }
}
/// La HUD si fa afferrare dal mouse, oppure i clic la attraversano.
pub fn grab(w: HWND, on: bool) {
    unsafe {
        let (old, t) = (GetWindowLongPtrW(w, GWL_EXSTYLE), WS_EX_TRANSPARENT.0 as isize);
        let new = if on { old & !t } else { old | t };
        if new != old { SetWindowLongPtrW(w, GWL_EXSTYLE, new); }
    }
}
/// Rispetta l'impostazione di Windows che spegne le animazioni.
pub fn animations() -> bool {
    let mut on = BOOL(1);
    unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), Default::default()); }
    on.as_bool()
}
/// Quanto è ingrandita la finestra: 1 = 96 punti per pollice.
pub fn dpi(w: HWND) -> f32 { unsafe { GetDpiForWindow(w) as f32 / 96.0 } }
pub fn caption(h: HWND, p: &Palette) {
    let bgr = |c: u32| (c & 0xff) << 16 | c & 0xff00 | c >> 16;
    unsafe {
        for (k, v) in [(DWMWA_CAPTION_COLOR, bgr(p[BG])), (DWMWA_TEXT_COLOR, bgr(ui::ink(p[BG])))] { let _ = DwmSetWindowAttribute(h, k, &v as *const _ as _, 4); }
    }
}

// ---------- timer, tasti, avvisi ----------
pub fn timer(w: HWND, id: usize, ms: u32) { unsafe { SetTimer(Some(w), id, ms, None); } }
pub fn stop(w: HWND, id: usize) { unsafe { let _ = KillTimer(Some(w), id); } }
/// Da fare appena lo stato è libero.
pub fn post(w: HWND, n: Note) {
    let (m, x) = match n { Note::Open => (WM_OPEN, 0), Note::Card => (WM_OPEN, 1), Note::Saver => (WM_OPEN, 2), Note::News => (WM_NEWS, 0), Note::Restart => (WM_RESTART, 0), Note::Grab => (WM_GRAB, 0) };
    unsafe { let _ = PostMessageW(Some(w), m, WPARAM(x), LPARAM(0)); }
}
pub fn bind(w: HWND, i: usize, k: Key) -> bool { unsafe { RegisterHotKey(Some(w), i as i32, HOT_KEY_MODIFIERS(k.0) | MOD_NOREPEAT, k.1).is_ok() } }
pub fn unbind(w: HWND, i: usize) { unsafe { let _ = UnregisterHotKey(Some(w), i as i32); } }
/// Alt, Ctrl e Maiusc premuti adesso.
pub fn mods() -> u32 {
    let down = |v: VIRTUAL_KEY, m| if unsafe { GetKeyState(v.0 as i32) } < 0 { m } else { 0 };
    down(VK_MENU, ALT) | down(VK_CONTROL, CTRL) | down(VK_SHIFT, SHIFT)
}
/// Nome di un tasto che non è una lettera, una cifra o un F.
pub fn key_name(k: u32) -> Option<String> {
    unsafe {
        let (sc, mut b) = (MapVirtualKeyW(k, MAPVK_VK_TO_VSC_EX), [0u16; 32]);
        let n = GetKeyNameTextW(((sc & 0xFF) << 16 | (sc >> 8 & 1) << 24 | ((0x21..=0x2E).contains(&k) as u32) << 24) as i32, &mut b);
        (n > 0).then(|| String::from_utf16_lossy(&b[..n as usize]))
    }
}
/// Data nella lingua scelta ("ddd", "dddd d MMMM"…).
pub fn date(t: &SYSTEMTIME, fmt: &str) -> String {
    let mut b = [0u16; 80];
    let n = unsafe { GetDateFormatEx(&HSTRING::from(lang::code()), Default::default(), Some(t), &HSTRING::from(fmt), Some(&mut b), None) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
}
/// Giorno in cui un file è stato scritto.
pub fn file_day(p: &Path) -> Option<[u16; 3]> {
    let t = std::fs::metadata(p).ok()?.last_write_time();
    let (f, mut l, mut s) = (FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 }, FILETIME::default(), SYSTEMTIME::default());
    unsafe { FileTimeToLocalFileTime(&f, &mut l).ok()?; FileTimeToSystemTime(&l, &mut s).ok()? }
    Some([s.wYear, s.wMonth, s.wDay])
}
/// Cartella delle impostazioni.
pub fn home() -> PathBuf { PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("HUD") }
/// Copia un'immagine negli appunti.
pub fn copy_image(win: HWND, g: &Gfx) -> Result<()> {
    let (w, h) = (g.w, g.h);
    let head = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: h, biPlanes: 1, biBitCount: 32, biSizeImage: (w * h * 4) as u32, ..Default::default() };
    unsafe {
        let (n, row) = (size_of::<BITMAPINFOHEADER>(), w as usize * 4);
        let m = GlobalAlloc(GMEM_MOVEABLE, n + row * h as usize)?;
        let p = GlobalLock(m) as *mut u8;
        std::ptr::copy_nonoverlapping(&head as *const _ as *const u8, p, n);
        // Negli appunti le immagini vanno dal basso verso l'alto.
        for (i, line) in g.pixels().chunks_exact(row).rev().enumerate() { std::ptr::copy_nonoverlapping(line.as_ptr(), p.add(n + i * row), row) }
        let _ = GlobalUnlock(m);
        OpenClipboard(Some(win))?;
        let r = EmptyClipboard().and_then(|_| SetClipboardData(CF_DIB.0 as u32, Some(HANDLE(m.0))));
        let _ = CloseClipboard();
        r.map(|_| ())
    }
}

// ---------- pannello, permessi, menu ----------
/// `quiet`: la cartolina di fine partita si mostra senza togliere la tastiera a ciò che si sta facendo.
pub fn show_panel(quiet: bool) {
    let Some(h) = app(|a| a.panel) else { return };
    unsafe {
        if quiet {
            let _ = ShowWindow(h, if IsIconic(h).as_bool() { SW_SHOWNOACTIVATE } else { SW_SHOWNA });
            for on in [HWND_TOPMOST, HWND_NOTOPMOST] { let _ = SetWindowPos(h, Some(on), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
            let _ = InvalidateRect(Some(h), None, false);
            return
        }
        if !IsWindowVisible(h).as_bool() { let _ = ShowWindow(h, SW_SHOWNORMAL); } else if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
        let _ = SetForegroundWindow(h);
    }
}
fn as_admin(args: PCWSTR) {
    let exe: Vec<u16> = std::env::current_exe().unwrap_or_default().to_string_lossy().encode_utf16().chain([0]).collect();
    unsafe { if ShellExecuteW(None, w!("runas"), PCWSTR(exe.as_ptr()), args, None, SW_SHOWNORMAL).0 as isize > 32 { PostQuitMessage(0) } }
}
pub fn set_startup(on: bool) {
    let r = startup::set(on);
    let h = app(|a| { a.auto = startup::is_on(); unsafe { let _ = InvalidateRect(Some(a.panel), None, false); } a.panel });
    if let Err(e) = r { unsafe { MessageBoxW(h, &HSTRING::from(format!("{}\n{e}", tr(K::StartupError))), w!("HUD"), MB_OK | MB_ICONWARNING); } }
}
/// Comandi che qui chiedono l'aiuto di Windows: permessi, avvio automatico, driver.
pub fn act(a: Act) {
    match a {
        Act::Admin => as_admin(w!("--riavvio")),
        Act::Startup => {
            let Some((on, admin)) = app(|s| (s.auto, s.sensors.admin())) else { return };
            // Senza permessi si riparte come amministratore e la scelta si applica lì.
            if admin { set_startup(!on) } else { as_admin(if on { w!("--riavvio --avvio-no") } else { w!("--riavvio --avvio-si") }) }
        }
        // Installazione ufficiale con winget, in una finestra visibile; se winget manca si apre il sito.
        Act::Driver => unsafe {
            if ShellExecuteW(None, w!("open"), w!("winget.exe"), w!("install --id namazso.PawnIO --exact --source winget"), None, SW_SHOWNORMAL).0 as isize <= 32 { browse("https://pawnio.eu") }
        },
        _ => {}
    }
}
pub fn browse(url: &str) { unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL); } }
pub fn quit() { unsafe { PostQuitMessage(0) } }
fn tray(h: HWND, op: NOTIFY_ICON_MESSAGE, say: &str) {
    let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: WM_TRAY, hIcon: ICON.get(), ..Default::default() };
    for (i, c) in "HUD".encode_utf16().enumerate() { n.szTip[i] = c }
    if !say.is_empty() {
        n.uFlags |= NIF_INFO;
        for (i, c) in "Minimal Rust HUD".encode_utf16().enumerate() { n.szInfoTitle[i] = c }
        for (i, c) in say.encode_utf16().take(120).enumerate() { n.szInfo[i] = c }
    }
    unsafe { let _ = Shell_NotifyIconW(op, &n); }
}
/// Notifica accanto all'orologio; un clic apre la pagina della versione nuova.
pub fn notify(w: HWND, say: &str) { tray(w, NIM_MODIFY, say) }
/// Elenco sotto il mouse, con il segno sulla voce in uso; `then` riceve quella scelta.
pub fn menu(w: HWND, items: &[&str], on: Option<usize>, then: fn(usize)) {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        for (i, s) in items.iter().enumerate() { let _ = AppendMenuW(m, if on == Some(i) { MF_STRING | MF_CHECKED } else { MF_STRING }, i + 1, &HSTRING::from(*s)); }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, None, w, None).0;
        let _ = DestroyMenu(m);
        if r > 0 { then(r as usize - 1) }
    }
}

// ---------- messaggi ----------
fn point(l: LPARAM) -> POINT { POINT { x: (l.0 & 0xffff) as i16 as i32, y: (l.0 >> 16 & 0xffff) as i16 as i32 } }

unsafe extern "system" fn overlay_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => beat(w.0),
        WM_NEWS => heed(Note::News),
        WM_RESTART => heed(Note::Restart),
        WM_HOTKEY => hotkey(w.0),
        // 0 il pannello, 1 la cartolina di fine partita, 2 il salvaschermo.
        WM_OPEN => heed([Note::Open, Note::Card, Note::Saver][w.0.min(2)]),
        WM_CLOSE => PostQuitMessage(0),
        WM_TRAY => match l.0 as u32 {
            WM_LBUTTONUP => show_panel(false),
            WM_RBUTTONUP => { let _ = SetForegroundWindow(h); tray_menu() }
            NIN_BALLOONUSERCLICK => { do_act(Act::News); show_panel(false) }
            _ => {}
        },
        WM_LBUTTONDOWN => { SetCapture(h); app(|a| a.drag = Some(point(l))); }
        WM_MOUSEMOVE => { let mut p = point(l); let _ = ClientToScreen(h, &mut p); app(|a| a.drag_to(p)); }
        WM_LBUTTONUP => { let _ = ReleaseCapture(); }
        WM_CAPTURECHANGED => { app(|a| a.dropped()); }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => { if let Ok(c) = LoadCursorW(None, IDC_SIZEALL) { SetCursor(Some(c)); } return LRESULT(1) }
        WM_DISPLAYCHANGE => { idle::close(); app(|a| a.draw_overlay(true)); }
        WM_POWERBROADCAST | WM_WTSSESSION_CHANGE => { power::heard(msg, w, l); return LRESULT(1) }
        WM_ENDSESSION if w.0 != 0 => { app(|a| a.finish(false)); frames::stop() }
        _ => {
            thread_local!(static TASKBAR: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
            if msg == TASKBAR.with(|t| *t) { tray(h, NIM_ADD, "") }
            return DefWindowProcW(h, msg, w, l);
        }
    }
    LRESULT(0)
}

unsafe extern "system" fn panel_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            app(|a| if a.paint_panel() { if let Some(g) = &a.pg { let _ = BitBlt(dc, 0, 0, g.w, g.h, Some(g.dc()), 0, 0, SRCCOPY); } });
            let _ = EndPaint(h, &ps);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SIZE => redraw(h),
        WM_GETMINMAXINFO => { let m = &mut *(l.0 as *mut MINMAXINFO); m.ptMinTrackSize = POINT { x: 760, y: 560 } }
        WM_DPICHANGED => { let r = &*(l.0 as *const RECT); let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); }
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut t);
            moved(point(l))
        }
        WM_MOUSELEAVE => left(),
        WM_SETCURSOR if l.0 & 0xffff == HTCLIENT as isize => {
            let c = if app(|a| a.hover.is_some()) == Some(true) { IDC_HAND } else { IDC_ARROW };
            if let Ok(c) = LoadCursorW(None, c) { SetCursor(Some(c)); }
            return LRESULT(1);
        }
        WM_LBUTTONDOWN => if press(point(l)) { SetCapture(h); },
        WM_LBUTTONUP => { let _ = ReleaseCapture(); }
        WM_CAPTURECHANGED => released(),
        WM_MOUSEWHEEL => wheel(((w.0 >> 16) as i16) < 0),
        WM_ACTIVATE => { if w.0 & 0xffff == 0 { unfocused() } post(h, Note::Grab); return DefWindowProcW(h, msg, w, l) }
        WM_GRAB => heed(Note::Grab),
        WM_SYSKEYDOWN if app(|a| a.capture.is_some()) == Some(true) => typed(w.0 as u32),
        WM_KEYDOWN => typed(w.0 as u32),
        WM_CLOSE => close_panel(),
        _ => return DefWindowProcW(h, msg, w, l),
    }
    LRESULT(0)
}

/// L'icona del programma come la vuole Windows.
fn make_icon(res: &Rc<Res>) -> Result<HICON> {
    let g = crate::icon(res, 32)?;
    unsafe {
        let (mask, color) = (CreateBitmap(32, 32, 1, 1, None), CreateBitmap(32, 32, 1, 32, Some(g.pixels().as_ptr() as _)));
        let i = CreateIconIndirect(&ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(color.into());
        i
    }
}

pub fn run(has: impl Fn(&str) -> bool) -> Result<()> {
    unsafe {
        // `hud --salvaschermo` lo fa partire subito, anche se la HUD è già aperta: va bene per un collegamento sul desktop.
        let (demo, saver) = (has("--demo"), has("--salvaschermo"));
        // Una sola copia attiva: la seconda apre il pannello della prima. La dimostrativa non salva nulla e può affiancarla.
        for i in 0.. {
            if demo { break }
            // Errore = la copia attiva gira come amministratore e questa no: c'è comunque.
            if let Ok(m) = CreateMutexW(None, false, w!("HUD-unica-istanza")) {
                if GetLastError() != ERROR_ALREADY_EXISTS { break }
                let _ = CloseHandle(m);
            }
            if !has("--riavvio") || i > 50 { if let Ok(h) = FindWindowW(CLASS, None) { let _ = AllowSetForegroundWindow(ASFW_ANY); post(h, if saver { Note::Saver } else { Note::Open }); } return Ok(()) }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
        let res = Res::new()?;
        let icon = make_icon(&res)?;
        ICON.set(icon);
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(overlay_proc), hInstance: inst, lpszClassName: CLASS, ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(panel_proc), hInstance: inst, lpszClassName: w!("HudPannello"), hIcon: icon, ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(power::proc), hInstance: inst, lpszClassName: power::CLASS, ..Default::default() });
        let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, CLASS, w!("HUD"), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst), None)?;
        // Come amministratore Windows scarterebbe i messaggi dei programmi normali: servono l'apertura del pannello e il riavvio della barra.
        for m in [WM_OPEN, RegisterWindowMessageW(w!("TaskbarCreated"))] { let _ = ChangeWindowMessageFilterEx(hwnd, m, MSGFLT_ALLOW, None); }
        let [x, y, pw, ph] = panel_place(monitor(primary()), 32.0);
        let panel = CreateWindowExW(WINDOW_EX_STYLE(0), w!("HudPannello"), w!("HUD"), WS_OVERLAPPEDWINDOW, x, y, pw, ph, None, None, Some(inst), None)?;
        let admin = !demo && IsUserAnAdmin().as_bool();
        App::start(res, hwnd, panel, demo, admin)?;
        power::listen(hwnd);
        tray(hwnd, NIM_ADD, "");
        begin(saver, !has("--avvio") && !has("--minimized"));
        if admin { if has("--avvio-si") { set_startup(true) } else if has("--avvio-no") { set_startup(false) } else { startup::update() } }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        end();
        tray(hwnd, NIM_DELETE, "");
    }
    Ok(())
}
