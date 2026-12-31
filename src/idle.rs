//! Quando parte il salvaschermo e quando si chiude: attesa senza mouse e tastiera, spegnimento dello schermo, finestra a tutto schermo.
use crate::{animations, app, gfx::Gfx, saver, App};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::{Power::*, RemoteDesktop::*, SystemInformation::GetTickCount, SystemServices::*};
use windows::Win32::UI::{HiDpi::GetDpiForSystem, Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

pub const CLASS: PCWSTR = w!("HudSalvaschermo");
/// Anticipo sullo spegnimento deciso da Windows, in secondi.
const LEAD: u32 = 10;
/// Aperto a mano, il mouse è ancora in movimento: per questo tempo non conta.
const GRACE: Duration = Duration::from_millis(900);

/// Salvaschermo aperto. La finestra copre tutti gli schermi: il disegno sta sul principale (`at`), gli altri restano neri.
pub struct Show { pub hwnd: HWND, g: Gfx, at: POINT, since: Instant, by_hand: bool, mouse: POINT, input: u32, back: HWND, spin: Option<(Instant, f32)> }
/// Cosa si sa mentre aspetta: ultimo momento in cui un gioco o un video tenevano acceso lo schermo, sessione bloccata, schermo spento, ultimo tocco già servito.
pub struct Wait { busy: Instant, pub locked: bool, pub dark: bool, done: Option<u32> }
impl Default for Wait { fn default() -> Wait { Wait { busy: Instant::now(), locked: false, dark: false, done: None } } }

/// Momento dell'ultimo tocco di mouse o tastiera, nell'orologio di Windows.
fn last_input() -> u32 {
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
fn held() -> bool {
    let mut s = 0u32;
    let r = unsafe { CallNtPowerInformation(SystemExecutionState, None, 0, Some(&mut s as *mut _ as _), 4) };
    r.is_ok() && s & ES_DISPLAY_REQUIRED.0 != 0
}
/// Tiene acceso lo schermo (e il PC) finché il salvaschermo è aperto; poi Windows riprende i suoi tempi.
fn hold(on: bool) { unsafe { SetThreadExecutionState(if on { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }); } }

/// Secondi di attesa richiesti. Se lo schermo si spegne prima del tempo scelto, si parte comunque un attimo prima.
fn after(start: u8, off: Option<u32>) -> Option<u32> {
    let off = off.map(|s| s.saturating_sub(LEAD).max(LEAD));
    match start { 0 => None, 1 => off, n => { let t = if n == 2 { 300 } else { 900 }; Some(off.map_or(t, |o| o.min(t))) } }
}

/// Cosa fare dopo un giro, fuori dallo stato: aprire, chiudere, o chiudere e spegnere lo schermo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Next { Open, Close, Dark }
pub fn go(n: Next) {
    if n == Next::Open { return open(false) }
    let h = app(|a| a.hwnd);
    close();
    // Al primo tocco si ritrova il desktop.
    if n == Next::Dark { if let Some(h) = h { unsafe { DefWindowProcW(h, WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(2)); } } }
}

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
            app(|a| { a.wait.locked = locked; a.wait.busy = Instant::now() });
            locked
        }
        WM_DISPLAYCHANGE => true,
        _ => return false,
    };
    if end { close() }
    true
}

/// Apre il salvaschermo, da solo o a mano (dal pannello, o dal menu accanto all'orologio di Windows).
pub fn open(by_hand: bool) {
    let Some(Some(res)) = app(|a| a.saver.is_none().then(|| a.res.clone())) else { return };
    unsafe {
        let m = |i| GetSystemMetrics(i);
        let (x, y, w, h) = (m(SM_XVIRTUALSCREEN), m(SM_YVIRTUALSCREEN), m(SM_CXVIRTUALSCREEN), m(SM_CYVIRTUALSCREEN));
        let (Ok(g), back, mut mouse) = (Gfx::new(&res), GetForegroundWindow(), POINT::default()) else { return };
        let Ok(hwnd) = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, CLASS, w!("HUD"), WS_POPUP, x, y, w, h, None, None, None, None) else { return };
        let _ = GetCursorPos(&mut mouse);
        // Il punto 0,0 è sempre l'angolo dello schermo principale.
        let shown = app(|a| {
            a.saver = Some(Show { hwnd, g, at: POINT { x: -x, y: -y }, since: Instant::now(), by_hand, mouse, input: last_input(), back, spin: None });
            a.wait.done = Some(last_input());
            hold(true);
            a.draw_saver();
            // La HUD resta sopra a tutto: finché c'è il salvaschermo si nasconde.
            a.draw_overlay(true);
        });
        if shown.is_none() { let _ = DestroyWindow(hwnd); return }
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
pub fn close() {
    let Some(s) = app(|a| a.saver.take()).flatten() else { return };
    hold(false);
    unsafe {
        // Prima torna davanti la finestra di prima, così nel frattempo non se ne attiva un'altra.
        if GetForegroundWindow() == s.hwnd && IsWindow(Some(s.back)).as_bool() { let _ = SetForegroundWindow(s.back); }
        let _ = DestroyWindow(s.hwnd);
    }
    app(|a| { unsafe { let _ = KillTimer(Some(a.hwnd), 3); } a.refresh() });
}

impl App {
    /// Un giro al secondo: è ora di aprire il salvaschermo, o di chiuderlo?
    pub fn wait(&mut self) -> Option<Next> {
        let (now, input) = (Instant::now(), last_input());
        if let Some(s) = &mut self.saver {
            let age = now - s.since;
            // Con la tastiera ci pensa la finestra; senza, si guarda se c'è stato un tocco.
            if age <= GRACE || unsafe { GetForegroundWindow() } == s.hwnd { s.input = input; self.wait.done = Some(input) }
            else if input != s.input { return Some(Next::Close) }
            let limit = [30, 60, u64::MAX / 60][self.cfg.saver.stop as usize] * 60;
            return (age.as_secs() >= limit).then_some(Next::Dark)
        }
        if self.demo.is_some() || self.cfg.saver.start == 0 { return None }
        if self.game.is_some() || self.wait.locked || self.wait.dark || held() { self.wait.busy = now; return None }
        // Già mostrato per questa assenza: riparte solo dopo un nuovo tocco.
        if self.wait.done == Some(input) { return None }
        let idle = unsafe { GetTickCount() }.wrapping_sub(input).min((now - self.wait.busy).as_millis() as u32) / 1000;
        // Il piano energetico si legge solo quando serve.
        if idle < LEAD { return None }
        (idle >= after(self.cfg.saver.start, screen_off())?).then_some(Next::Open)
    }

    fn scene<'a>(&'a self, ms: f32) -> saver::Scene<'a> { saver::Scene { cfg: &self.cfg, d: &self.s, old: &self.prev, hist: &self.hist, ms } }
    /// Disegno completo, una volta al secondo; se qualche paletta cade parte l'animazione.
    pub fn draw_saver(&mut self) {
        let Some(mut s) = self.saver.take() else { return };
        let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        let k = (w as f32 / saver::SIZE.0).min(h as f32 / saver::SIZE.1);
        let (lw, lh, style) = (w as f32 / k, h as f32 / k, self.cfg.style());
        let span = self.scene(0.0).span(style);
        // Appena aperto è fermo: la prima paletta cade al prossimo secondo.
        let ms = if animations() && s.since.elapsed().as_millis() > 200 { 0.0 } else { f32::MAX };
        if s.g.begin(w, h, k).is_ok() {
            saver::draw(&s.g, &self.scene(ms), style, lw, lh);
            let _ = s.g.end();
            s.show(&[[0, 0, w, h]]);
            s.spin = (ms == 0.0 && s.g.moves()).then(|| (Instant::now(), span));
            if s.spin.is_some() { unsafe { SetTimer(Some(self.hwnd), 3, 15, None); } }
        }
        self.saver = Some(s);
    }
    /// Un fotogramma: si rifanno solo le parti che si muovono.
    pub fn spin_saver(&mut self) {
        let Some(mut s) = self.saver.take() else { return };
        if let Some((t, span)) = s.spin {
            let ms = (t.elapsed().as_secs_f32() * 1000.0).min(span);
            let k = (s.g.w as f32 / saver::SIZE.0).min(s.g.h as f32 / saver::SIZE.1);
            let parts = s.g.redo(|| saver::draw(&s.g, &self.scene(ms), self.cfg.style(), s.g.w as f32 / k, s.g.h as f32 / k));
            s.show(&parts);
            // Nella Marea, ferme le palette, resta solo l'onda lenta: bastano 30 fotogrammi al secondo.
            if self.cfg.style() == 3 && ms > saver::FALL { unsafe { SetTimer(Some(self.hwnd), 3, 33, None); } }
            if ms >= span { s.spin = None; unsafe { let _ = KillTimer(Some(self.hwnd), 3); } }
        }
        self.saver = Some(s);
    }
    /// Il mouse si è mosso davvero? Un tremolio, o la finestra che gli compare sotto, non bastano.
    fn stirred(&mut self) -> bool {
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        let Some(s) = &mut self.saver else { return false };
        if s.by_hand && s.since.elapsed() < GRACE { s.mouse = p; return false }
        let far = 6 * unsafe { GetDpiForSystem() } as i32 / 96;
        (p.x - s.mouse.x).abs() > far || (p.y - s.mouse.y).abs() > far
    }
    fn paint_saver(&self, dc: HDC) {
        let Some(s) = &self.saver else { return };
        unsafe {
            let mut r = RECT::default();
            let _ = GetClientRect(s.hwnd, &mut r);
            let _ = ExcludeClipRect(dc, s.at.x, s.at.y, s.at.x + s.g.w, s.at.y + s.g.h);
            FillRect(dc, &r, HBRUSH(GetStockObject(BLACK_BRUSH).0));
            SelectClipRgn(dc, None);
        }
        s.blit(dc, [0, 0, s.g.w, s.g.h]);
    }
}
impl Show {
    fn blit(&self, dc: HDC, [x, y, w, h]: [i32; 4]) { unsafe { let _ = BitBlt(dc, self.at.x + x, self.at.y + y, w, h, Some(self.g.dc), x, y, SRCCOPY); } }
    fn show(&self, parts: &[[i32; 4]]) { unsafe { let dc = GetDC(Some(self.hwnd)); for r in parts { self.blit(dc, *r) } ReleaseDC(Some(self.hwnd), dc); } }
}

pub unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Il clic su "Prova ora" non deve chiudere quello che ha appena aperto.
    let early = || app(|a| a.saver.as_ref().is_some_and(|s| s.by_hand && s.since.elapsed() < GRACE)) == Some(true);
    match msg {
        WM_PAINT => { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(h, &mut ps); app(|a| a.paint_saver(dc)); let _ = EndPaint(h, &ps); }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SETCURSOR => { SetCursor(None); return LRESULT(1) }
        WM_MOUSEMOVE => if app(|a| a.stirred()) == Some(true) { close() },
        WM_KEYDOWN | WM_SYSKEYDOWN | WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_MOUSEWHEEL | WM_MOUSEHWHEEL => if !early() { close() },
        WM_CLOSE => close(),
        _ => return DefWindowProcW(h, msg, w, l),
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quando_parte() {
        assert_eq!([after(0, Some(600)), after(1, Some(1800)), after(1, None), after(2, None), after(3, Some(1800))], [None, Some(1790), None, Some(300), Some(900)]);
        // Lo schermo si spegne prima del tempo scelto: si parte prima di lui. Tempi minuscoli non diventano zero.
        assert_eq!((after(3, Some(600)), after(1, Some(12)), after(2, Some(60))), (Some(590), Some(10), Some(50)));
    }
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
