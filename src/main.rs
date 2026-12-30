#![windows_subsystem = "windows"]
//! HUD da gioco: finestra trasparente sopra il gioco (nessuna iniezione) più un pannello per il desktop.
mod config;
mod demo;
mod fps;
mod gfx;
mod gpu;
mod lang;
mod sensors;
mod session;
mod startup;
mod ui;

use config::*;
use lang::{tr, K};
use gfx::{Gfx, Res};
use sensors::{Data, Sensors};
use session::{History, Recorder, Summary, Window};
use std::{cell::RefCell, rc::Rc};
use ui::{Act, Hit, View};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Dwm::*, Gdi::*};
use windows::Win32::System::{LibraryLoader::*, SystemInformation::GetLocalTime, Threading::*};
use windows::Win32::UI::{Controls::{Dialogs::*, WM_MOUSELEAVE}, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*};

const WM_TRAY: u32 = WM_APP + 1;
const WM_OPEN: u32 = WM_APP + 2;
const WM_GRAB: u32 = WM_APP + 3;
const CLASS: PCWSTR = w!("HudOverlay");
/// Programmi a schermo intero che non sono giochi.
const NOT_GAMES: &[&str] = &["hud", "explorer", "dwm", "chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "vlc", "mpv", "mpc-hc64", "powerpnt", "code", "devenv",
    "discord", "obs64", "steam", "steamwebhelper", "epicgameslauncher", "searchhost", "startmenuexperiencehost", "shellexperiencehost", "lockapp", "windowsterminal", "snippingtool", "spotify",
    "taskmgr", "applicationframehost", "systemsettings", "shellhost", "notepad", "cmd", "powershell", "pwsh", "conhost", "slack", "teams", "ms-teams", "outlook", "winword", "excel", "whatsapp", "telegram"];

/// Durata del ribaltamento delle palette dell'orologio, in millisecondi.
const FLIP: f32 = 420.0;
/// Secondi per premere una nuova scorciatoia.
const CAPTURE_SECS: u32 = 8;

struct App {
    cfg: Config, res: Rc<Res>, g: Gfx, pg: Option<Gfx>, hwnd: HWND, panel: HWND,
    sensors: Sensors, meter: fps::Meter, status: fps::Status, hist: History,
    /// Dati dell'ultimo secondo, minuto recente e valori mediati da mostrare.
    d: Data, win: Window, s: Data,
    rec: Option<Recorder>, last: Option<Summary>, game: Option<HMONITOR>, seen: (u32, bool),
    expanded: bool, visible: bool, shown: bool, key: String,
    hover: Option<Act>, focus: Option<usize>, hits: Vec<Hit>, busy: Vec<Key>, capture: Option<ui::Capture>, icon: HICON, demo: Option<i32>,
    /// Trascinamento della HUD (punto afferrato) e del cursore del pannello (indice, rettangolo).
    /// Avvio con Windows attivo; gioco in finestra: processo e secondi di fila con abbastanza fotogrammi.
    auto: bool, steady: (u32, u32), front: u32,
    drag: Option<POINT>, slide: Option<(usize, [f32; 4])>, ticks: u32,
    /// Inizio del ribaltamento in corso; posizione della HUD sullo schermo.
    flip: Option<std::time::Instant>, at: POINT,
}
thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });
/// Finestre tipiche dei programmi da scrivania (browser, app Electron, WinUI, WPF, terminali): mai giochi, se non a schermo intero.
fn desktop_class(c: &str) -> bool {
    ["Chrome_WidgetWin", "MozillaWindowClass", "WinUIDesktop", "ApplicationFrameWindow", "Windows.UI", "HwndWrapper", "ConsoleWindowClass", "CASCADIA", "CabinetWClass", "WindowsForms", "#32770", "Shell_", "XamlExplorer", "Notepad", "OpusApp", "XLMAIN"]
        .iter().any(|p| c.starts_with(p))
}
fn class_name(w: HWND) -> String { let mut b = [0u16; 128]; let n = unsafe { GetClassNameW(w, &mut b) }; String::from_utf16_lossy(&b[..n.max(0) as usize]) }
/// Un gioco in finestra disegna di continuo: almeno 20 fotogrammi al secondo per 5 secondi. Poi vale finché resta aperto.
const STEADY: u32 = 5;
fn steady(now: (u32, u32), pid: u32, fps: Option<f32>) -> (u32, u32) {
    if now.0 == pid && now.1 >= STEADY { return now }
    let n = if now.0 == pid { now.1 } else { 0 };
    (pid, if fps.is_some_and(|f| f >= 20.0) { n + 1 } else { 0 })
}

/// Origine su un asse: `f` è la percentuale dello spazio libero `free`, tolti i margini.
fn put(f: f32, free: f32, margin: f32) -> f32 {
    let r = free - margin * 2.0;
    if r <= 0.0 { free / 2.0 } else { (margin + f / 100.0 * r).clamp(0.0, free) }
}
/// L'inverso, con aggancio ai punti predefiniti vicini. `None` se non c'è spazio per spostarsi.
fn unput(x: f32, free: f32, margin: f32) -> Option<f32> {
    let r = free - margin * 2.0;
    if r <= 0.0 { return None }
    let x = x.clamp(0.0, free);
    let near = [0.0, 50.0, 100.0].into_iter().find(|p| (put(*p, free, margin) - x).abs() <= margin / 2.0);
    Some(near.unwrap_or(((x - margin) / r * 10_000.0).round() / 100.0))
}

/// Accesso allo stato; se è già in uso (messaggi annidati di Windows) non fa nulla.
fn app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> { APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))) }

fn exe_name(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut b, mut n) = ([0u16; 512], 512);
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        let s = String::from_utf16_lossy(&b[..n as usize]).to_lowercase();
        Some(s.rsplit('\\').next()?.trim_end_matches(".exe").to_string())
    }
}
fn monitor(m: HMONITOR) -> (RECT, f32) {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut x, mut y) = (96, 96);
    unsafe { let _ = GetMonitorInfoW(m, &mut i); let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y); }
    (i.rcMonitor, x as f32 / 96.0)
}

impl App {
    fn view(&self) -> (Option<Summary>, bool) {
        match &self.rec { Some(r) if r.secs() >= 10 => (Some(r.summary()), true), _ => (self.last.clone(), false) }
    }
    fn note(&self) -> Option<(&'static str, Act)> {
        if self.demo.is_some() { return None }
        match self.status {
            fps::Status::NeedAdmin => Some((tr(K::Admin), Act::Admin)),
            _ if self.sensors.admin && !self.sensors.has_cpu_temp() && self.d.cpu_name.starts_with("Ryzen") => Some((tr(K::Driver), Act::Driver)),
            _ => None,
        }
    }

    /// Un giro al secondo: gioco in primo piano, sensori, storico, disegno.
    fn tick(&mut self) {
        let (mut frames, old) = (vec![], self.d.time);
        if let Some(t) = &mut self.demo {
            *t += 1;
            self.d = demo::data(*t);
        } else {
            self.find_game();
            self.ticks = self.ticks.wrapping_add(1);
            if self.ticks % 5 == 0 { self.sensors.retry_driver() }
            let (f, new) = self.meter.tick();
            self.d = self.sensors.read();
            self.d.fps = f;
            if self.front != 0 { self.steady = steady(self.steady, self.front, f) }
            if self.expanded { self.d.low = self.meter.low() }
            frames = new;
        }
        self.d.old = if old.wYear == 0 { self.d.time } else { old };
        self.d.flip = if self.flips() && animations() { 1.0 } else { 0.0 };
        // Il prossimo giro cade appena dopo lo scatto del secondo, così l'orologio non ne salta nessuno.
        unsafe { SetTimer(Some(self.hwnd), 1, 1020 - GetLocalTime().wMilliseconds as u32, None); }
        self.hist.push(&self.d);
        self.win.push(&self.d);
        self.s = self.win.mean(&self.d, self.cfg.secs());
        self.record(&frames);
        // Attesa dei tasti a tempo: scaduta, tornano attive le scorciatoie di prima.
        if let Some(c) = &mut self.capture { c.left -= 1; if c.left == 0 { self.bind() } }
        self.grab();
        self.draw_overlay(false);
        if self.panel_open() { unsafe { let _ = InvalidateRect(Some(self.panel), None, false); } }
        if self.d.flip > 0.0 { self.flip = Some(std::time::Instant::now()); unsafe { SetTimer(Some(self.hwnd), 2, 15, None); } }
    }
    fn panel_open(&self) -> bool { unsafe { IsWindowVisible(self.panel).as_bool() && !IsIconic(self.panel).as_bool() } }
    /// Nella HUD compatta non ci sono i secondi: si muove solo quando cambia il minuto.
    fn overlay_flips(&self) -> bool { self.shown && (self.expanded || (self.d.time.wHour, self.d.time.wMinute) != (self.d.old.wHour, self.d.old.wMinute)) }
    fn flips(&self) -> bool { self.cfg.show[TIME] && self.d.time != self.d.old && (self.panel_open() || self.overlay_flips()) }
    /// Un fotogramma del ribaltamento: si rifà solo il riquadro dell'orologio, poi il timer si spegne fino al prossimo scatto.
    fn animate(&mut self) {
        let left = self.flip.map_or(0.0, |t| 1.0 - t.elapsed().as_secs_f32() * 1000.0 / FLIP).max(0.0);
        (self.d.flip, self.s.flip) = (left, left);
        if left == 0.0 { self.flip = None; unsafe { let _ = KillTimer(Some(self.hwnd), 2); } }
        if self.overlay_flips() {
            let draw = || if self.expanded { ui::expanded(&self.g, &self.make_view(None, false)) } else { ui::compact(&self.g, &self.cfg, &self.s) };
            if self.g.redo_clock(draw).is_some() { self.show_overlay() }
        }
        if !self.panel_open() { return }
        let Some(g) = &self.pg else { return };
        let mut r = RECT::default();
        unsafe { let _ = GetClientRect(self.panel, &mut r); }
        // Finestra appena ridimensionata: ci pensa il disegno completo.
        if (r.right, r.bottom) != (g.w, g.h) { return }
        let ((ses, live), s) = (self.view(), panel_scale(self.panel, r.right as f32, r.bottom as f32));
        if let Some([x, y, w, h]) = g.redo_clock(|| { ui::panel(g, &self.make_view(ses.as_ref(), live), r.right as f32 / s, r.bottom as f32 / s); }) {
            unsafe { let dc = GetDC(Some(self.panel)); let _ = BitBlt(dc, x, y, w, h, Some(g.dc), x, y, SRCCOPY); ReleaseDC(Some(self.panel), dc); }
        }
    }
    fn find_game(&mut self) {
        unsafe {
            let w = GetForegroundWindow();
            let mut pid = 0;
            GetWindowThreadProcessId(w, Some(&mut pid));
            self.game = None;
            self.front = 0;
            if pid == 0 { return }
            if self.seen.0 != pid { self.seen = (pid, exe_name(pid).is_some_and(|n| !NOT_GAMES.contains(&n.as_str()))) }
            if !self.seen.1 { return }
            let m = MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST);
            let (s, mut r) = (monitor(m).0, RECT::default());
            if GetWindowRect(w, &mut r).is_ok() && r.left <= s.left && r.top <= s.top && r.right >= s.right && r.bottom >= s.bottom { self.game = Some(m) }
            else if desktop_class(&class_name(w)) { return }
            else if self.steady.0 == pid && self.steady.1 >= STEADY { self.game = Some(m) }
            self.front = pid;
            if fps::target() != pid { fps::set_target(pid); self.meter.reset() }
        }
    }
    fn record(&mut self, frames: &[f32]) {
        let pid = fps::target();
        if self.game.is_some() && self.d.fps.is_some() {
            if self.rec.as_ref().is_some_and(|r| r.pid != pid) { self.finish() }
            self.rec.get_or_insert_with(|| Recorder::new(pid)).add(&self.d, frames);
        } else if let Some(r) = &mut self.rec {
            r.idle += 1;
            if r.idle > 180 { self.finish() }
        }
    }
    fn finish(&mut self) {
        if let Some(r) = self.rec.take() { if r.secs() >= 60 { let s = r.summary(); s.save(); self.last = Some(s) } }
    }

    fn screen(&self) -> (RECT, f32) { monitor(self.game.unwrap_or_else(|| unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) })) }
    /// La HUD si può afferrare solo quando il pannello è in primo piano: in gioco i clic la attraversano sempre.
    fn grab(&mut self) {
        unsafe {
            let on = GetForegroundWindow() == self.panel && IsWindowVisible(self.panel).as_bool();
            let (old, t) = (GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE), WS_EX_TRANSPARENT.0 as isize);
            let new = if on { old & !t } else { old | t };
            if new != old { SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, new); }
        }
    }
    /// Sposta la HUD tenendo il punto afferrato sotto il mouse (coordinate dello schermo).
    fn drag_to(&mut self, p: POINT) {
        let Some(o) = self.drag else { return };
        let (r, dpi) = self.screen();
        let m = 24.0 * dpi;
        let (x, y) = (unput((p.x - o.x - r.left) as f32, (r.right - r.left - self.g.w) as f32, m), unput((p.y - o.y - r.top) as f32, (r.bottom - r.top - self.g.h) as f32, m));
        let new = [x.unwrap_or(self.cfg.pos[0]), y.unwrap_or(self.cfg.pos[1])];
        if new != self.cfg.pos { self.cfg.pos = new; self.refresh() }
    }
    fn slide_to(&mut self, l: LPARAM) {
        let Some((i, r)) = self.slide else { return };
        let (lo, hi, step) = SLIDERS[i];
        let t = ((self.mouse(l).0 - r[0] - ui::THUMB / 2.0) / (r[2] - ui::THUMB)).clamp(0.0, 1.0);
        let v = ((lo as f32 + t * (hi - lo) as f32) / step as f32).round() as u32 * step;
        if v != self.cfg.slider(i) { self.cfg.set_slider(i, v); self.refresh() }
    }
    fn unbind(&self) { for i in 0..4 { unsafe { let _ = UnregisterHotKey(Some(self.hwnd), i); } } }
    fn bind(&mut self) {
        self.unbind();
        self.capture = None;
        self.busy = self.cfg.keys.iter().enumerate().filter(|(i, k)| unsafe { RegisterHotKey(Some(self.hwnd), *i as i32, HOT_KEY_MODIFIERS(k.0) | MOD_NOREPEAT, k.1).is_err() }).map(|x| *x.1).collect();
        unsafe { let _ = InvalidateRect(Some(self.panel), None, false); }
    }
    /// Tasto premuto durante la scelta di una scorciatoia: quelli non adatti si ignorano, quelli già di un altro comando si segnalano.
    fn captured(&mut self, k: u32) {
        let Some(i) = self.capture.map(|c| c.slot) else { return };
        if k == VK_ESCAPE.0 as u32 { return self.bind() }
        let down = |v: VIRTUAL_KEY, m| if unsafe { GetKeyState(v.0 as i32) } < 0 { m } else { 0 };
        let Some(key) = complete_key((down(VK_MENU, ALT) | down(VK_CONTROL, CTRL) | down(VK_SHIFT, SHIFT), k)) else { return };
        if self.cfg.keys.iter().enumerate().any(|(j, x)| j != i && *x == key) {
            self.capture = Some(ui::Capture { slot: i, left: CAPTURE_SECS, taken: Some(key) });
            unsafe { let _ = InvalidateRect(Some(self.panel), None, false); }
            return
        }
        self.cfg.keys[i] = key;
        self.save();
        self.bind();
    }
    fn save(&self) { if self.demo.is_none() { self.cfg.save() } }

    fn draw_overlay(&mut self, force: bool) {
        let on = self.visible && (!self.cfg.only_game || self.game.is_some() || unsafe { IsWindowVisible(self.panel).as_bool() });
        let (lw, lh) = if self.expanded { ui::expanded_size(&self.cfg) } else { ui::compact_size(&self.g, &self.cfg, &self.s) };
        unsafe {
            if !on || lw == 0.0 { if self.shown { let _ = ShowWindow(self.hwnd, SW_HIDE); self.shown = false; } return }
            let (r, dpi) = self.screen();
            let (mw, mh) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
            let margin = 24.0 * dpi;
            let s = (dpi * self.cfg.scale as f32 / 100.0).min((mw - margin * 2.0) / lw).min((mh - margin * 2.0) / lh);
            let (w, h) = ((lw * s).round() as i32, (lh * s).round() as i32);
            let x = r.left + put(self.cfg.pos[0], mw - w as f32, margin) as i32;
            let y = r.top + put(self.cfg.pos[1], mh - h as f32, margin) as i32;
            // Alcuni giochi si rimettono in cima: si riafferma la posizione senza ridisegnare.
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            let key = if self.expanded { String::new() } else { format!("{x},{y},{w},{h};{}", ui::compact_key(&self.cfg, &self.s)) };
            if !force && self.shown && !self.expanded && key == self.key { return }
            self.key = key;
            if self.g.begin(w, h, s).is_err() { return }
            if self.expanded { ui::expanded(&self.g, &self.make_view(None, false)) } else { ui::compact(&self.g, &self.cfg, &self.s) }
            if self.g.end().is_err() { return }
            self.at = POINT { x, y };
            self.show_overlay();
            if !self.shown { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); self.shown = true; }
        }
    }
    /// Porta sullo schermo il disegno della HUD.
    fn show_overlay(&self) {
        let b = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe { let _ = UpdateLayeredWindow(self.hwnd, None, Some(&self.at), Some(&SIZE { cx: self.g.w, cy: self.g.h }), Some(self.g.dc), Some(&POINT::default()), COLORREF(0), Some(&b), ULW_ALPHA); }
    }
    fn make_view<'a>(&'a self, ses: Option<&'a Summary>, live: bool) -> View<'a> {
        View { cfg: &self.cfg, d: &self.s, hist: &self.hist, ses, live, note: self.note(), busy_keys: &self.busy, capture: self.capture, auto: self.auto, hover: self.hover, focus: self.focus }
    }
    fn paint_panel(&mut self, dc: HDC) {
        let mut r = RECT::default();
        unsafe { let _ = GetClientRect(self.panel, &mut r); }
        let s = panel_scale(self.panel, r.right as f32, r.bottom as f32);
        let mut g = match self.pg.take() { Some(g) => g, None => match Gfx::new(&self.res) { Ok(g) => g, Err(_) => return } };
        if g.begin(r.right, r.bottom, s).is_err() { return }
        let (ses, live) = self.view();
        let hits = ui::panel(&g, &self.make_view(ses.as_ref(), live), r.right as f32 / s, r.bottom as f32 / s);
        if g.end().is_ok() { unsafe { let _ = BitBlt(dc, 0, 0, r.right, r.bottom, Some(g.dc), 0, 0, SRCCOPY); } }
        self.hits = hits;
        self.pg = Some(g);
    }
    /// Posizione del mouse nel pannello, in unità logiche.
    fn mouse(&self, l: LPARAM) -> (f32, f32) {
        let mut r = RECT::default();
        unsafe { let _ = GetClientRect(self.panel, &mut r); }
        let s = panel_scale(self.panel, r.right as f32, r.bottom as f32);
        ((l.0 & 0xffff) as i16 as f32 / s, (l.0 >> 16 & 0xffff) as i16 as f32 / s)
    }
    fn hit(&self, l: LPARAM) -> Option<Hit> {
        let (x, y) = self.mouse(l);
        self.hits.iter().find(|(r, _)| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]).copied()
    }
    fn changed(&mut self) {
        self.save();
        caption(self.panel, self.cfg.palette());
        self.refresh();
    }
    fn refresh(&mut self) {
        self.s = self.win.mean(&self.d, self.cfg.secs());
        self.draw_overlay(true);
        unsafe { let _ = InvalidateRect(Some(self.panel), None, false); }
    }
    /// Applica una scelta; restituisce ciò che va fatto fuori dallo stato (finestre di sistema).
    fn act(&mut self, a: Act) -> Option<Act> {
        let t = self.cfg.theme as usize;
        match a {
            Act::Toggle(i) => self.cfg.show[i] ^= true,
            Act::Theme(x) => self.cfg.theme = x,
            Act::Preset(i) => self.cfg.colors[t] = PRESETS[t][i].1,
            Act::Point(i) => self.cfg.pos = POINTS[i],
            Act::Row => self.cfg.row ^= true,
            Act::MinMax => self.cfg.minmax ^= true,
            Act::Slide(_) => return None,
            Act::OnlyGame => self.cfg.only_game ^= true,
            Act::Key(i) => {
                // Durante la scelta le scorciatoie attuali sono sospese, così si possono ripremere.
                self.unbind();
                self.capture = Some(ui::Capture { slot: i, left: CAPTURE_SECS, taken: None });
                unsafe { let _ = InvalidateRect(Some(self.panel), None, false); }
                return None;
            }
            Act::Startup if self.demo.is_some() => return None,
            Act::Pick(_) | Act::Admin | Act::Driver | Act::Startup | Act::Lang | Act::Run(_) => return Some(a),
        }
        self.changed();
        None
    }
}

/// Rispetta l'impostazione di Windows che spegne le animazioni.
fn animations() -> bool {
    let mut on = BOOL(1);
    unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), Default::default()); }
    on.as_bool()
}
/// Scala del pannello: DPI del monitor, ridotta se la finestra è più piccola del minimo.
fn panel_scale(h: HWND, w: f32, ht: f32) -> f32 { (unsafe { GetDpiForWindow(h) } as f32 / 96.0).min(w / ui::PANEL_MIN.0).min(ht / ui::PANEL_MIN.1).max(0.2) }

fn caption(h: HWND, p: &Palette) {
    let bgr = |c: u32| (c & 0xff) << 16 | c & 0xff00 | c >> 16;
    unsafe {
        for (k, v) in [(DWMWA_CAPTION_COLOR, bgr(p[BG])), (DWMWA_TEXT_COLOR, bgr(ui::ink(p[BG])))] { let _ = DwmSetWindowAttribute(h, k, &v as *const _ as _, 4); }
    }
}

fn show_panel() {
    let Some(h) = app(|a| a.panel) else { return };
    unsafe {
        if !IsWindowVisible(h).as_bool() { let _ = ShowWindow(h, SW_SHOWNORMAL); } else if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
        let _ = SetForegroundWindow(h);
    }
}
fn as_admin(args: PCWSTR) {
    let exe: Vec<u16> = std::env::current_exe().unwrap_or_default().to_string_lossy().encode_utf16().chain([0]).collect();
    unsafe { if ShellExecuteW(None, w!("runas"), PCWSTR(exe.as_ptr()), args, None, SW_SHOWNORMAL).0 as isize > 32 { PostQuitMessage(0) } }
}
fn set_startup(on: bool) {
    let r = startup::set(on);
    let h = app(|a| { a.auto = startup::is_on(); unsafe { let _ = InvalidateRect(Some(a.panel), None, false); } a.panel });
    if let Err(e) = r { unsafe { MessageBoxW(h, &HSTRING::from(format!("{}\n{e}", tr(K::StartupError))), w!("HUD"), MB_OK | MB_ICONWARNING); } }
}
fn do_act(a: Act) {
    match app(|s| s.act(a)).flatten() {
        Some(Act::Pick(i)) => {
            let Some((c, h)) = app(|s| (s.cfg.palette()[i], s.panel)) else { return };
            let sw = |c: u32| COLORREF((c & 0xff) << 16 | c & 0xff00 | c >> 16);
            let mut cust: [COLORREF; 16] = std::array::from_fn(|k| sw(app(|s| s.cfg.colors[k / 6 % 2][k % 6]).unwrap_or(0xffffff)));
            let mut cc = CHOOSECOLORW { lStructSize: size_of::<CHOOSECOLORW>() as u32, hwndOwner: h, rgbResult: sw(c), lpCustColors: cust.as_mut_ptr(), Flags: CC_FULLOPEN | CC_RGBINIT, ..Default::default() };
            if unsafe { ChooseColorW(&mut cc) }.as_bool() { app(|s| { let t = s.cfg.theme as usize; s.cfg.colors[t][i] = sw(cc.rgbResult.0).0; s.changed() }); }
        }
        Some(Act::Lang) => choose_lang(),
        // Dal pannello il comando "pannello" può solo chiuderlo.
        Some(Act::Run(3)) => if let Some(h) = app(|a| a.panel) { unsafe { SendMessageW(h, WM_CLOSE, None, None); } },
        Some(Act::Run(i)) => hotkey(i),
        Some(Act::Admin) => as_admin(w!("--riavvio")),
        Some(Act::Startup) => {
            let Some((on, admin)) = app(|s| (s.auto, s.sensors.admin)) else { return };
            // Senza permessi si riparte come amministratore e la scelta si applica lì.
            if admin { set_startup(!on) } else { as_admin(if on { w!("--riavvio --avvio-no") } else { w!("--riavvio --avvio-si") }) }
        }
        // Installazione ufficiale con winget, in una finestra visibile; se winget manca si apre il sito.
        Some(Act::Driver) => unsafe {
            if ShellExecuteW(None, w!("open"), w!("winget.exe"), w!("install --id namazso.PawnIO --exact --source winget"), None, SW_SHOWNORMAL).0 as isize <= 32 {
                ShellExecuteW(None, w!("open"), w!("https://pawnio.eu"), None, None, SW_SHOWNORMAL);
            }
        },
        _ => {}
    }
}
fn hotkey(i: usize) {
    match i {
        0 => { app(|a| { a.cfg.theme = if a.cfg.theme == Theme::Blocchi { Theme::Capsula } else { Theme::Blocchi }; a.changed() }); }
        1 => { app(|a| { a.expanded ^= true; a.visible = true; a.draw_overlay(true) }); }
        2 => { app(|a| { a.visible ^= true; a.draw_overlay(true) }); }
        _ => {
            let Some(h) = app(|a| a.panel) else { return };
            if unsafe { IsWindowVisible(h).as_bool() && GetForegroundWindow() == h } { unsafe { SendMessageW(h, WM_CLOSE, None, None); } } else { show_panel() }
        }
    }
}
fn tray(h: HWND, icon: HICON, op: NOTIFY_ICON_MESSAGE) {
    let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: WM_TRAY, hIcon: icon, ..Default::default() };
    for (i, c) in "HUD".encode_utf16().enumerate() { n.szTip[i] = c }
    unsafe { let _ = Shell_NotifyIconW(op, &n); }
}
/// Elenco delle lingue sotto il mouse, con il segno su quella in uso.
fn choose_lang() {
    let Some((h, now)) = app(|a| (a.panel, a.cfg.lang)) else { return };
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        for (i, l) in lang::LANGS.iter().enumerate() { let _ = AppendMenuW(m, if i == now { MF_STRING | MF_CHECKED } else { MF_STRING }, i + 1, &HSTRING::from(l.1)); }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, None, h, None).0;
        let _ = DestroyMenu(m);
        if r > 0 { app(|a| { a.cfg.lang = r as usize - 1; lang::set(a.cfg.lang); a.changed() }); }
    }
}
fn menu(h: HWND) {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        for (i, s) in [K::MenuTheme, K::MenuExpand, K::MenuHide, K::Panel, K::Quit].into_iter().enumerate() { let _ = AppendMenuW(m, MF_STRING, i + 1, &HSTRING::from(tr(s))); }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(h);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, None, h, None).0;
        let _ = DestroyMenu(m);
        match r { 0 => {} 5 => PostQuitMessage(0), i => hotkey(i as usize - 1) }
    }
}

fn point(l: LPARAM) -> POINT { POINT { x: (l.0 & 0xffff) as i16 as i32, y: (l.0 >> 16 & 0xffff) as i16 as i32 } }

unsafe extern "system" fn overlay_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => { app(|a| if w.0 == 2 { a.animate() } else { a.tick() }); }
        WM_HOTKEY => hotkey(w.0),
        WM_OPEN => show_panel(),
        WM_CLOSE => PostQuitMessage(0),
        WM_TRAY => match l.0 as u32 { WM_LBUTTONUP => show_panel(), WM_RBUTTONUP => menu(h), _ => {} },
        WM_LBUTTONDOWN => { SetCapture(h); app(|a| a.drag = Some(point(l))); }
        WM_MOUSEMOVE => { let mut p = point(l); let _ = ClientToScreen(h, &mut p); app(|a| a.drag_to(p)); }
        WM_LBUTTONUP => { let _ = ReleaseCapture(); }
        WM_CAPTURECHANGED => { app(|a| if a.drag.take().is_some() { a.save() }); }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => { if let Ok(c) = LoadCursorW(None, IDC_SIZEALL) { SetCursor(Some(c)); } return LRESULT(1) }
        WM_DISPLAYCHANGE => { app(|a| a.draw_overlay(true)); }
        WM_ENDSESSION if w.0 != 0 => { app(|a| a.finish()); fps::stop() }
        _ => {
            thread_local!(static TASKBAR: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
            if msg == TASKBAR.with(|t| *t) { if let Some(i) = app(|a| a.icon) { tray(h, i, NIM_ADD) } }
            return DefWindowProcW(h, msg, w, l);
        }
    }
    LRESULT(0)
}

unsafe extern "system" fn panel_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let redraw = || { let _ = InvalidateRect(Some(h), None, false); };
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            app(|a| a.paint_panel(dc));
            let _ = EndPaint(h, &ps);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SIZE => redraw(),
        WM_GETMINMAXINFO => { let m = &mut *(l.0 as *mut MINMAXINFO); m.ptMinTrackSize = POINT { x: 760, y: 560 } }
        WM_DPICHANGED => { let r = &*(l.0 as *const RECT); let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); }
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut t);
            if app(|a| { a.slide_to(l); a.slide.is_some() }) == Some(true) { return LRESULT(0) }
            if app(|a| { let n = a.hit(l).map(|h| h.1); let c = n != a.hover; a.hover = n; c }) == Some(true) { redraw() }
        }
        WM_MOUSELEAVE => { if app(|a| a.hover.take().is_some()) == Some(true) { redraw() } }
        WM_SETCURSOR if l.0 & 0xffff == HTCLIENT as isize => {
            let c = if app(|a| a.hover.is_some()) == Some(true) { IDC_HAND } else { IDC_ARROW };
            if let Ok(c) = LoadCursorW(None, c) { SetCursor(Some(c)); }
            return LRESULT(1);
        }
        WM_LBUTTONDOWN => {
            // Ogni clic chiude la scelta in corso; sullo stesso pulsante la annulla e basta.
            let was = app(|a| { a.focus = None; let c = a.capture.map(|c| c.slot); if c.is_some() { a.bind() } c }).flatten();
            match app(|a| a.hit(l)).flatten() {
                Some((_, Act::Key(i))) if was == Some(i) => {}
                Some((r, Act::Slide(i))) => { SetCapture(h); app(|a| { a.slide = Some((i, r)); a.slide_to(l) }); }
                Some((_, x)) => do_act(x),
                None => {}
            }
            redraw()
        }
        WM_LBUTTONUP => { let _ = ReleaseCapture(); }
        WM_CAPTURECHANGED => { app(|a| if a.slide.take().is_some() { a.save() }); }
        // Finestra lasciata a metà scelta: si tengono i tasti di prima.
        WM_ACTIVATE => { if w.0 & 0xffff == 0 { app(|a| if a.capture.is_some() { a.bind() }); } let _ = PostMessageW(Some(h), WM_GRAB, WPARAM(0), LPARAM(0)); return DefWindowProcW(h, msg, w, l) }
        WM_GRAB => { app(|a| a.grab()); }
        WM_KEYDOWN | WM_SYSKEYDOWN if app(|a| a.capture.is_some()) == Some(true) => { app(|a| a.captured(w.0 as u32)); }
        WM_KEYDOWN => match VIRTUAL_KEY(w.0 as u16) {
            VK_TAB => {
                let back = GetKeyState(VK_SHIFT.0 as i32) < 0;
                app(|a| { let n = a.hits.len().max(1); a.focus = Some(match a.focus { None => if back { n - 1 } else { 0 }, Some(i) => (i + if back { n - 1 } else { 1 }) % n }) });
                redraw()
            }
            VK_RETURN | VK_SPACE => if let Some(Some(x)) = app(|a| a.focus.and_then(|i| a.hits.get(i)).map(|h| h.1)) { do_act(x) },
            // Le frecce muovono il cursore selezionato con Tab.
            k @ (VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) => { app(|a| if let Some((_, Act::Slide(i))) = a.focus.and_then(|f| a.hits.get(f).copied()) {
                let (v, step) = (a.cfg.slider(i), SLIDERS[i].2);
                a.cfg.set_slider(i, if k == VK_RIGHT || k == VK_UP { v + step } else { v.saturating_sub(step) });
                a.changed()
            }); }
            VK_ESCAPE => { SendMessageW(h, WM_CLOSE, None, None); }
            _ => {}
        },
        // Chiudere il pannello lo nasconde e ne libera la memoria; la HUD resta attiva.
        WM_CLOSE => { let _ = ShowWindow(h, SW_HIDE); app(|a| { if a.capture.is_some() { a.bind() } a.pg = None; a.hover = None; a.focus = None }); }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    LRESULT(0)
}

/// Icona disegnata al volo: le quattro tessere del tema Blocchi.
fn make_icon(res: &Rc<Res>) -> Result<HICON> {
    let mut g = Gfx::new(res)?;
    g.begin(32, 32, 1.0)?;
    let p = PRESETS[0][0].1;
    for (i, (x, y)) in [(2.0, 2.0), (17.0, 2.0), (2.0, 17.0), (17.0, 17.0)].into_iter().enumerate() { g.rect(x, y, 13.0, 13.0, p[i]) }
    g.end()?;
    unsafe {
        let (mask, color) = (CreateBitmap(32, 32, 1, 1, None), CreateBitmap(32, 32, 1, 32, Some(g.pixels().as_ptr() as _)));
        let i = CreateIconIndirect(&ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(color.into());
        i
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |s: &str| args.iter().any(|a| a == s);
    if let Some(i) = args.iter().position(|a| a == "--foto") { return demo::shots(args.get(i + 1).map(String::as_str).unwrap_or("."), args.get(i + 2).map(String::as_str).unwrap_or("en")) }
    unsafe {
        let demo = has("--demo");
        // Una sola copia attiva: la seconda apre il pannello della prima. La dimostrativa non salva nulla e può affiancarla.
        for i in 0.. {
            if demo { break }
            // Errore = la copia attiva gira come amministratore e questa no: c'è comunque.
            if let Ok(m) = CreateMutexW(None, false, w!("HUD-unica-istanza")) {
                if GetLastError() != ERROR_ALREADY_EXISTS { break }
                let _ = CloseHandle(m);
            }
            if !has("--riavvio") || i > 50 { if let Ok(h) = FindWindowW(CLASS, None) { let _ = AllowSetForegroundWindow(ASFW_ANY); let _ = PostMessageW(Some(h), WM_OPEN, WPARAM(0), LPARAM(0)); } return Ok(()) }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
        let res = Res::new()?;
        let icon = make_icon(&res)?;
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(overlay_proc), hInstance: inst, lpszClassName: CLASS, ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(panel_proc), hInstance: inst, lpszClassName: w!("HudPannello"), hIcon: icon, ..Default::default() });
        let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, CLASS, w!("HUD"), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst), None)?;
        // Come amministratore Windows scarterebbe i messaggi dei programmi normali: servono l'apertura del pannello e il riavvio della barra.
        for m in [WM_OPEN, RegisterWindowMessageW(w!("TaskbarCreated"))] { let _ = ChangeWindowMessageFilterEx(hwnd, m, MSGFLT_ALLOW, None); }
        let (r, dpi) = monitor(MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY));
        let (pw, ph) = (((ui::PANEL.0 * dpi) as i32).min(r.right - 80), ((ui::PANEL.1 * dpi + 32.0 * dpi) as i32).min(r.bottom - 100));
        let panel = CreateWindowExW(WINDOW_EX_STYLE(0), w!("HudPannello"), w!("HUD"), WS_OVERLAPPEDWINDOW, (r.right - pw) / 2, ((r.bottom - ph) / 2 - 20).max(0), pw, ph, None, None, Some(inst), None)?;
        let cfg = if demo { Config::default() } else { Config::load() };
        lang::set(cfg.lang);
        caption(panel, cfg.palette());
        let status = if demo { fps::Status::Ok } else { fps::start() };
        let sensors = Sensors::new(!demo && IsUserAnAdmin().as_bool());
        APP.with(|a| *a.borrow_mut() = Some(App {
            g: Gfx::new(&res).unwrap(), pg: None, hwnd, panel, sensors, meter: fps::Meter::new(), status, d: Data::default(), win: Window::default(), s: Data::default(), hist: History::default(), rec: None,
            last: if demo { Some(demo::session()) } else { Summary::load() }, game: None, seen: (0, false), expanded: false, visible: true, shown: false, key: String::new(),
            hover: None, focus: None, hits: vec![], busy: vec![], capture: None, icon, demo: demo.then_some(0), cfg, res, auto: startup::is_on(), steady: (0, 0), front: 0, drag: None, slide: None, ticks: 0, flip: None, at: POINT::default(),
        }));
        app(|a| a.bind());
        tray(hwnd, icon, NIM_ADD);
        SetTimer(Some(hwnd), 1, 1000, None);
        app(|a| { if a.demo.is_some() { a.hist = demo::history(0) } a.tick() });
        if !has("--avvio") && !has("--minimized") { show_panel() }
        if !demo && IsUserAnAdmin().as_bool() {
            if has("--avvio-si") { set_startup(true) } else if has("--avvio-no") { set_startup(false) } else { startup::update() }
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        app(|a| a.finish());
        tray(hwnd, icon, NIM_DELETE);
        fps::stop();
        // Libera grafica e font adesso: alla chiusura del thread DirectWrite è già in smontaggio.
        drop(APP.with(|a| a.borrow_mut().take()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn posizione_andata_e_ritorno() {
        for x in [0.0, 5.0, 400.0, 1111.0, 2350.0, 2360.0] {
            let f = unput(x, 2360.0, 24.0).unwrap();
            assert!((put(f, 2360.0, 24.0) - x).abs() <= 1.0, "{x} -> {f}");
        }
    }
    #[test]
    fn giochi_in_finestra() {
        for c in ["Chrome_WidgetWin_1", "CASCADIA_HOSTING_WINDOW_CLASS", "ApplicationFrameWindow"] { assert!(desktop_class(c)) }
        for c in ["GLFW30", "SunAwtFrame", "UnityWndClass", "UnrealWindow", "SDL_app"] { assert!(!desktop_class(c)) }
        let mut s = (0, 0);
        for _ in 0..4 { s = steady(s, 7, Some(60.0)) }
        assert!(s.1 < STEADY);
        assert_eq!(steady(s, 7, Some(3.0)), (7, 0));
        assert_eq!(steady(s, 8, Some(60.0)), (8, 1));
        s = steady(s, 7, Some(60.0));
        // Riconosciuto: un caricamento lento non lo fa sparire.
        assert_eq!(steady(s, 7, None), (7, STEADY));
    }
    #[test]
    fn aggancio_e_limiti() {
        assert_eq!(unput(30.0, 2360.0, 24.0), Some(0.0));
        assert_eq!(unput(1172.0, 2360.0, 24.0), Some(50.0));
        assert_eq!(unput(2330.0, 2360.0, 24.0), Some(100.0));
        // Fuori dallo schermo non ci va mai, nemmeno se la HUD cresce.
        for f in [-50.0, 0.0, 50.0, 100.0, 150.0] { for free in [0.0, 10.0, 48.0, 900.0] { let x = put(f, free, 24.0); assert!((0.0..=free).contains(&x)) } }
        assert_eq!(unput(5.0, 40.0, 24.0), None);
    }
}
