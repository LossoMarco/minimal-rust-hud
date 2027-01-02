//! Ciò che serve al salvaschermo: da quanto non si toccano mouse e tastiera, quando si spegne lo schermo, la finestra che copre tutto.
use crate::{app, idle::{close, touched}, App};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::{Power::*, RemoteDesktop::*, SystemInformation::GetTickCount, SystemServices::*};
use windows::Win32::UI::{HiDpi::GetDpiForSystem, Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

pub const CLASS: PCWSTR = w!("HudSalvaschermo");

/// Momento dell'ultimo tocco di mouse o tastiera, nell'orologio di Windows.
pub fn last_input() -> u32 {
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
    unsafe { if GetLastInputInfo(&mut i).as_bool() { i.dwTime } else { GetTickCount() } }
}
/// Secondi dopo cui Windows spegne lo schermo, secondo il piano in uso; `None` = mai.
pub fn screen_off() -> Option<u32> {
    unsafe {
        let (mut plan, mut s, mut secs) = (std::ptr::null_mut(), SYSTEM_POWER_STATUS::default(), 0);
        if PowerGetActiveScheme(None, &mut plan) != ERROR_SUCCESS { return None }
        let _ = GetSystemPowerStatus(&mut s);
        let (group, what) = (Some(&GUID_VIDEO_SUBGROUP as *const _), Some(&GUID_VIDEO_POWERDOWN_TIMEOUT as *const _));
        let r = if s.ACLineStatus == 0 { PowerReadDCValueIndex(None, Some(plan), group, what, &mut secs) } else { PowerReadACValueIndex(None, Some(plan), group, what, &mut secs).0 };
        let _ = LocalFree(Some(HLOCAL(plan as _)));
        (r == 0 && secs > 0).then_some(secs)
    }
}
/// Un altro programma tiene acceso lo schermo: un video, una presentazione.
pub fn held() -> bool {
    let mut s = 0u32;
    let r = unsafe { CallNtPowerInformation(SystemExecutionState, None, 0, Some(&mut s as *mut _ as _), 4) };
    r.is_ok() && s & ES_DISPLAY_REQUIRED.0 != 0
}
/// Tiene acceso lo schermo (e il PC) finché il salvaschermo è aperto; poi Windows riprende i suoi tempi.
pub fn hold(on: bool) { unsafe { SetThreadExecutionState(if on { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }); } }

/// Millisecondi nell'orologio di `last_input`.
pub fn ticks() -> u32 { unsafe { GetTickCount() } }
/// Spegne lo schermo; si riaccende al primo tocco.
pub fn dark(h: HWND) { unsafe { DefWindowProcW(h, WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(2)); } }

/// Avvisi di Windows che servono qui: schermo spento o acceso, sessione bloccata.
pub fn listen(h: HWND) {
    unsafe {
        let _ = RegisterPowerSettingNotification(HANDLE(h.0), &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
        let _ = WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION);
    }
}
/// `true` se il messaggio riguardava schermo o sessione.
pub fn heard(msg: u32, w: WPARAM, l: LPARAM) -> bool {
    let end = match msg {
        WM_POWERBROADCAST if w.0 as u32 == PBT_POWERSETTINGCHANGE && l.0 != 0 => {
            let s = unsafe { &*(l.0 as *const POWERBROADCAST_SETTING) };
            if s.PowerSetting != GUID_CONSOLE_DISPLAY_STATE { return false }
            let dark = s.Data[0] == 0;
            app(|a| a.wait.dark = dark);
            dark
        }
        WM_WTSSESSION_CHANGE if w.0 as u32 == WTS_SESSION_LOCK || w.0 as u32 == WTS_SESSION_UNLOCK => {
            let locked = w.0 as u32 == WTS_SESSION_LOCK;
            app(|a| a.wait.lock(locked));
            locked
        }
        _ => return false,
    };
    if end { close() }
    true
}

/// Finestra nera sopra a tutti gli schermi, ancora nascosta, e dove comincia al suo interno lo schermo principale.
pub fn window() -> Option<(HWND, POINT)> {
    let m = |i| unsafe { GetSystemMetrics(i) };
    let (x, y, w, h) = (m(SM_XVIRTUALSCREEN), m(SM_YVIRTUALSCREEN), m(SM_CXVIRTUALSCREEN), m(SM_CYVIRTUALSCREEN));
    let hwnd = unsafe { CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, CLASS, w!("HUD"), WS_POPUP, x, y, w, h, None, None, None, None) }.ok()?;
    // Il punto 0,0 è sempre l'angolo dello schermo principale.
    Some((hwnd, POINT { x: -x, y: -y }))
}
/// Misura dello schermo principale.
pub fn screen() -> (i32, i32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } }
pub fn cursor() -> POINT { let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } p }
/// Movimento del mouse, in pixel, sotto cui non conta.
pub fn jitter() -> i32 { 6 * unsafe { GetDpiForSystem() } as i32 / 96 }
/// Mostra la finestra e le dà la tastiera.
pub fn raise(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        // A chi parte da solo Windows non dà la tastiera, e il tasto premuto per chiudere finirebbe nel programma dietro.
        // Un movimento del mouse di zero punti basta a farsela dare.
        if GetForegroundWindow() != hwnd {
            SendInput(&[INPUT { r#type: INPUT_MOUSE, ..Default::default() }], size_of::<INPUT>() as i32);
            let _ = SetForegroundWindow(hwnd);
        }
        let _ = UpdateWindow(hwnd);
    }
}
/// Chiude la finestra e rimette davanti quella di prima.
pub fn drop(hwnd: HWND, back: HWND) {
    unsafe {
        // Prima torna davanti la finestra di prima, così nel frattempo non se ne attiva un'altra.
        if GetForegroundWindow() == hwnd && IsWindow(Some(back)).as_bool() { let _ = SetForegroundWindow(back); }
        let _ = DestroyWindow(hwnd);
    }
}
impl App {
    fn paint_saver(&self, dc: HDC) {
        let Some(s) = &self.saver else { return };
        unsafe {
            let mut r = RECT::default();
            let _ = GetClientRect(s.hwnd, &mut r);
            let _ = ExcludeClipRect(dc, s.at.x, s.at.y, s.at.x + s.g.w, s.at.y + s.g.h);
            FillRect(dc, &r, HBRUSH(GetStockObject(BLACK_BRUSH).0));
            SelectClipRgn(dc, None);
            let _ = BitBlt(dc, s.at.x, s.at.y, s.g.w, s.g.h, Some(s.g.dc()), 0, 0, SRCCOPY);
        }
    }
}

pub unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(h, &mut ps); app(|a| a.paint_saver(dc)); let _ = EndPaint(h, &ps); }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SETCURSOR => { SetCursor(None); return LRESULT(1) }
        WM_MOUSEMOVE => if app(|a| a.stirred()) == Some(true) { close() },
        // I tasti di volume e musica (da 0xAD a 0xB3) vanno a chi li aspetta, e il salvaschermo resta aperto.
        WM_KEYDOWN | WM_SYSKEYDOWN if (0xAD..=0xB3).contains(&w.0) => return DefWindowProcW(h, msg, w, l),
        WM_KEYDOWN | WM_SYSKEYDOWN | WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_MOUSEWHEEL | WM_MOUSEHWHEEL => touched(),
        WM_CLOSE => close(),
        _ => return DefWindowProcW(h, msg, w, l),
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Le letture di Windows funzionano su questo PC: tempi plausibili, e la richiesta di tenere acceso si vede e sparisce.
    #[test]
    fn letture_di_windows() {
        if let Some(s) = screen_off() { assert!((30..=86_400).contains(&s), "{s}") }
        println!("schermo spento dopo {:?} s, occupato {}", screen_off(), held());
        assert!(unsafe { GetTickCount() }.wrapping_sub(last_input()) < u32::MAX / 2);
        let before = held();
        hold(true); assert!(held());
        hold(false); assert_eq!(held(), before);
    }
}
