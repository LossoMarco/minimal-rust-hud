//! Linux: finestre, messaggi e tasti attraverso X11 (o XWayland). Tutto il resto del programma non sa su quale sistema gira.
//! Le stesse funzioni, con gli stessi nomi, ci sono in `win/mod.rs`.
pub mod audio;
pub mod canvas;
mod clip;
mod dates;
mod dbus;
mod font;
pub mod frames;
pub mod image;
mod keys;
mod menu;
pub mod music;
pub mod ping;
pub mod power;
pub mod sensors;
pub mod startup;
mod tray;
pub mod web;
mod x;

use crate::{config::*, gfx::{Gfx, Res}, lang, ui::Act, *};
use std::{cell::{Cell, RefCell}, collections::VecDeque, path::Path, time::{Duration, Instant}};
use x11rb::{connection::Connection, properties::WmSizeHints, protocol::{xproto::*, Event}, CURRENT_TIME};
pub use menu::menu;
pub use x::Mon as Screen;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
/// Finestra; 0 = nessuna.
pub type Win = u32;
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Point { pub x: i32, pub y: i32 }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vector2 { pub x: f32, pub y: f32 }
/// Data e ora locali, con i nomi che hanno in Windows.
#[allow(non_snake_case)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Time { pub wYear: u16, pub wMonth: u16, pub wDayOfWeek: u16, pub wDay: u16, pub wHour: u16, pub wMinute: u16, pub wSecond: u16, pub wMilliseconds: u16 }

/// Programmi a schermo intero che non sono giochi.
pub const NOT_GAMES: &[&str] = &["hud", "plasmashell", "kwin_x11", "kwin_wayland", "gnome-shell", "mutter", "xfwm4", "xfdesktop", "cinnamon", "picom", "xwayland", "chrome", "chromium", "msedge", "firefox", "firefox-bin", "firefox-esr", "brave", "opera", "vivaldi-bin", "librewolf",
    "epiphany", "vlc", "mpv", "totem", "celluloid", "haruna", "dragon", "smplayer", "code", "codium", "discord", "obs", "steam", "steamwebhelper", "heroic", "lutris", "bottles", "spotify", "gnome-terminal-server", "konsole", "xterm", "alacritty", "kitty", "foot", "wezterm-gui", "ptyxis",
    "dolphin", "nautilus", "thunar", "nemo", "kate", "gedit", "gimp", "krita", "blender", "soffice.bin", "slack", "teams", "telegram-desktop", "thunderbird", "signal-desktop", "virt-manager", "remote-viewer", "virtualbox", "virtualboxvm", "swaylock", "i3lock", "xscreensaver"];

struct State { timers: [Cell<Option<Instant>>; 5], notes: RefCell<VecDeque<Note>>, dirty: Cell<bool>, quit: Cell<bool>, panel: Cell<Win>, overlay: Cell<Win>, saver: Cell<Win>, hand: Cell<bool>, at: Cell<Option<Point>> }
thread_local!(static S: State = const { State { timers: [const { Cell::new(None) }; 5], notes: RefCell::new(VecDeque::new()), dirty: Cell::new(false), quit: Cell::new(false), panel: Cell::new(0), overlay: Cell::new(0), saver: Cell::new(0), hand: Cell::new(false), at: Cell::new(None) } });

/// Sessione Wayland: le finestre X11 ci sono lo stesso, ma tastiera e tempi di inattività vanno chiesti altrove.
pub fn wayland() -> bool { std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) }

// ---------- programmi, finestre, schermi ----------
/// Finestre tipiche dei programmi da scrivania: mai giochi, se non a schermo intero.
pub fn desktop_class(c: &str) -> bool {
    let c = c.to_lowercase();
    ["steam", "firefox", "chrom", "brave", "code", "discord", "org.gnome.", "org.kde.", "konsole", "xterm", "gnome-", "libreoffice", "soffice", "spotify", "telegram", "thunderbird", "obs", "vlc", "mpv", "gimp", "jetbrains"].iter().any(|p| c.starts_with(p)) && !c.starts_with("steam_app")
}
pub fn class_name(w: Win) -> String { x::with(|x| Ok(x.text(w, AtomEnum::WM_CLASS.into()))).flatten().and_then(|s| s.split('\0').nth(1).map(String::from)).unwrap_or_default() }
pub fn title(w: Win) -> String { x::with(|x| Ok(x.text(w, x.a._NET_WM_NAME).or_else(|| x.text(w, AtomEnum::WM_NAME.into())))).flatten().unwrap_or_default() }
/// Variabile d'ambiente di un altro programma dello stesso utente.
fn var(pid: u32, name: &str) -> Option<String> {
    let all = std::fs::read(format!("/proc/{pid}/environ")).ok()?;
    all.split(|b| *b == 0).find_map(|v| v.strip_prefix(name.as_bytes())?.strip_prefix(b"=")).map(|v| String::from_utf8_lossy(v).into_owned())
}
/// Il programma di un processo. I giochi per Windows girano dentro Wine o Proton: conta il loro `.exe`, non Wine.
pub fn exe_path(pid: u32) -> Option<PathBuf> {
    let exe = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let line = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    let first = String::from_utf8_lossy(line.split(|b| *b == 0).next().unwrap_or_default()).into_owned();
    if !first.to_lowercase().ends_with(".exe") { return Some(exe) }
    let p = wine_path(&first, var(pid, "STEAM_COMPAT_INSTALL_PATH").as_deref(), var(pid, "WINEPREFIX").or_else(|| var(pid, "STEAM_COMPAT_DATA_PATH").map(|p| p + "/pfx")).as_deref());
    // Avviato da terminale può essere un percorso relativo alla sua cartella.
    Some(if p.is_relative() { std::fs::read_link(format!("/proc/{pid}/cwd")).unwrap_or_default().join(p) } else { p })
}
/// Da `Z:\giochi\Gioco\gioco.exe` al percorso vero; `install` è la cartella del gioco secondo Steam, `prefix` il disco C: di Wine.
fn wine_path(p: &str, install: Option<&str>, prefix: Option<&str>) -> PathBuf {
    let s = p.replace('\\', "/");
    let (disk, rest) = match s.split_once(":/") { Some((d, r)) if d.len() == 1 => (d.to_ascii_lowercase(), r), _ => (String::new(), s.as_str()) };
    let real = match (disk.as_str(), prefix) { ("z", _) => PathBuf::from("/").join(rest), ("", _) => PathBuf::from(rest), (d, Some(pre)) => Path::new(pre).join(format!("drive_{d}")).join(rest), _ => PathBuf::from(rest) };
    match install { Some(i) if !real.starts_with(i) => Path::new(i).join(real.file_name().unwrap_or_default()), _ => real }
}
pub fn alive(pid: u32) -> bool { std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| s.rsplit_once(") ").is_some_and(|x| !x.1.starts_with(['Z', 'X']))) }

pub fn monitor(m: Screen) -> (Rect, f32) { (Rect { left: m.x, top: m.y, right: m.x + m.w, bottom: m.y + m.h }, x::with(|x| Ok(x.dpi)).unwrap_or(1.0)) }
pub fn screen_at(p: Point) -> Option<Screen> { x::with(|x| Ok(x.at(p))).flatten() }
pub fn primary() -> Screen { x::with(|x| Ok(x.mons()[0])).unwrap_or(Screen { x: 0, y: 0, w: 1920, h: 1080 }) }
pub fn screen_of(w: Win) -> Screen {
    x::with(|x| Ok(x.bounds(w).and_then(|r| x.at(Point { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 })))).flatten().unwrap_or_else(primary)
}
/// La finestra copre tutto lo schermo.
pub fn covers(w: Win, m: Screen) -> bool { x::with(|x| Ok(x.bounds(w))).flatten().is_some_and(|r| r.left <= m.x && r.top <= m.y && r.right >= m.x + m.w && r.bottom >= m.y + m.h) }
/// Con il salvaschermo aperto mouse e tastiera sono suoi.
pub fn front() -> Win { let s = S.with(|s| s.saver.get()); if s != 0 && !wayland() { return s } x::with(|x| Ok(x.front())).unwrap_or(0) }
pub fn pid(w: Win) -> u32 { if w == 0 { 0 } else { x::with(|x| Ok(x.pid(w))).unwrap_or(0) } }
pub fn watch(w: Win) { frames::watch(w) }
fn local(secs: i64, ms: u16) -> Time {
    unsafe {
        let (mut t, s) = (std::mem::zeroed::<libc::tm>(), secs as libc::time_t);
        libc::localtime_r(&s, &mut t);
        Time { wYear: (t.tm_year + 1900) as u16, wMonth: t.tm_mon as u16 + 1, wDayOfWeek: t.tm_wday as u16, wDay: t.tm_mday as u16, wHour: t.tm_hour as u16, wMinute: t.tm_min as u16, wSecond: t.tm_sec.min(59) as u16, wMilliseconds: ms }
    }
}
pub fn now() -> Time { let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default(); local(d.as_secs() as i64, d.subsec_millis() as u16) }
/// Giorno in cui un file è stato scritto.
pub fn file_day(p: &Path) -> Option<[u16; 3]> {
    let d = std::fs::metadata(p).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    let t = local(d.as_secs() as i64, 0);
    Some([t.wYear, t.wMonth, t.wDay])
}
/// Data nella lingua scelta ("ddd", "dddd d MMMM"…).
pub fn date(t: &Time, fmt: &str) -> String { dates::date([t.wYear, t.wMonth, t.wDay], fmt, lang::find(lang::code()).unwrap_or(0)) }
/// Cartella delle impostazioni.
pub fn home() -> PathBuf { config_dir().join("hud") }
fn config_dir() -> PathBuf { std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")) }
pub fn key_name(k: u32) -> Option<String> { keys::name(k) }

pub fn visible(w: Win) -> bool { x::with(|x| Ok(x.shown(w))).unwrap_or(false) }
pub fn iconic(w: Win) -> bool { x::with(|x| Ok(x.hidden(w))).unwrap_or(false) }
pub fn hide(w: Win) {
    x::with(|x| {
        x.c.unmap_window(w)?;
        // Il gestore delle finestre vuole saperlo anche così, altrimenti la crede solo ridotta a icona.
        if w != S.with(|s| s.overlay.get()) { x.c.send_event(false, x.root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, UnmapNotifyEvent { response_type: UNMAP_NOTIFY_EVENT, sequence: 0, event: x.root, window: w, from_configure: false })?; }
        Ok(())
    });
}
pub fn show(w: Win) { x::with(|x| Ok(x.c.map_window(w)?.ignore_error())); }
/// Altre finestre possono essersi messe davanti: si torna sopra a tutto, tranne al nostro elenco se è aperto.
pub fn on_top(w: Win) {
    let a = ConfigureWindowAux::new();
    let a = match menu::window() { Some(m) => a.sibling(m).stack_mode(StackMode::BELOW), None => a.stack_mode(StackMode::ABOVE) };
    x::with(|x| Ok(x.c.configure_window(w, &a)?.ignore_error()));
}
pub fn size(w: Win) -> (i32, i32) { x::with(|x| Ok(x.size(w))).unwrap_or((1, 1)) }
/// Il pannello va ridisegnato: lo si fa una volta sola, finiti i messaggi in arrivo.
pub fn redraw(_: Win) { S.with(|s| s.dirty.set(true)) }
pub fn blit(w: Win, g: &Gfx, at: Point, parts: &[[i32; 4]]) { x::with(|x| { x.put(w, g, at, parts, false); Ok(x.c.flush()?) }); }
pub fn present(w: Win, g: &Gfx, at: Point, part: Option<[i32; 4]>) { x::with(|x| { x.present(w, g, at, part); Ok(x.c.flush()?) }); }
pub fn grab(w: Win, on: bool) {
    thread_local!(static WAS: Cell<Option<bool>> = const { Cell::new(None) });
    if WAS.replace(Some(on)) != Some(on) { x::with(|x| { x.grab(w, on); Ok(()) }); }
}
pub fn dpi(_: Win) -> f32 { x::with(|x| Ok(x.dpi)).unwrap_or(1.0) }
/// Rispetta l'impostazione dell'ambiente grafico che spegne le animazioni.
pub fn animations() -> bool {
    thread_local!(static ON: bool = !(power::setting("org.gnome.desktop.interface", "enable-animations").is_some_and(|v| v == "false") || power::kde("kdeglobals", "KDE", "AnimationDurationFactor").is_some_and(|v| v.parse() == Ok(0.0f32))));
    ON.with(|x| *x)
}
/// Chiede una barra del titolo scura quando lo è anche il pannello.
pub fn caption(w: Win, p: &Palette) {
    x::with(|x| {
        let a = x.c.intern_atom(false, b"_GTK_THEME_VARIANT")?.reply()?.atom;
        let dark = crate::ui::ink(p[BG]) != p[BG] && crate::ui::contrast(p[BG], 0) < 6.0;
        x.c.change_property(PropMode::REPLACE, w, a, x.a.UTF8_STRING, 8, if dark { 4 } else { 5 }, if dark { b"dark" } else { b"light" })?;
        Ok(())
    });
}

// ---------- timer, tasti, avvisi ----------
pub fn timer(_: Win, id: usize, ms: u32) { S.with(|s| s.timers[id].set(Some(Instant::now() + Duration::from_millis(ms as u64)))) }
pub fn stop(_: Win, id: usize) { S.with(|s| s.timers[id].set(None)) }
/// Da fare appena lo stato è libero.
pub fn post(_: Win, n: Note) { S.with(|s| s.notes.borrow_mut().push_back(n)) }
pub fn bind(_: Win, i: usize, k: Key) -> bool { x::with(|x| keys::bind(x, i, k)).unwrap_or(false) }
pub fn unbind(_: Win, i: usize) { x::with(|x| { keys::unbind(x, i); Ok(()) }); }
/// Alt, Ctrl e Maiusc nell'ultimo tasto premuto.
pub fn mods() -> u32 { x::with(|x| Ok(x.keys.borrow().mods)).unwrap_or(0) }
/// Copia un'immagine negli appunti.
pub fn copy_image(w: Win, g: &Gfx) -> Result<()> { clip::copy(w, g) }

// ---------- pannello, comandi ----------
/// `quiet`: la cartolina di fine partita si mostra senza togliere la tastiera a ciò che si sta facendo.
pub fn show_panel(quiet: bool) {
    let Some(w) = app(|a| a.panel) else { return };
    x::with(|x| {
        x.cards(w, x.a._NET_WM_USER_TIME, &[if quiet { 0 } else { 1 }]);
        if !quiet { x.c.delete_property(w, x.a._NET_WM_USER_TIME)?; }
        x.c.map_window(w)?;
        x.c.configure_window(w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE))?;
        // 2 = lo ha chiesto l'utente: il gestore delle finestre la porta davanti.
        if !quiet { x.tell(x.root, w, x.a._NET_ACTIVE_WINDOW, [2, CURRENT_TIME, 0, 0, 0]) }
        Ok(())
    });
    redraw(w);
}
pub fn act(a: Act) {
    if a == Act::Startup {
        let Some((h, on)) = app(|a| (a.hwnd, a.auto)) else { return };
        if let Err(e) = startup::set(!on) { notify(h, &format!("{}\n{e}", tr(K::StartupError))) }
        app(|a| { a.auto = startup::is_on(); a.redraw() });
    }
}
pub fn browse(url: &str) {
    use std::process::{Command, Stdio};
    // Si aspetta che finisca, in disparte: senza, resterebbe nell'elenco dei programmi.
    if let Ok(mut p) = Command::new("xdg-open").arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() { let _ = std::thread::Builder::new().spawn(move || p.wait()); }
}
pub fn quit() { S.with(|s| s.quit.set(true)) }
pub fn notify(_: Win, say: &str) { dbus::notify("Minimal Rust HUD", say) }

// ---------- messaggi ----------
fn on_panel(w: Win, e: &Event) {
    match e {
        Event::Expose(_) => redraw(w),
        Event::ConfigureNotify(_) => if app(|a| a.pg.as_ref().is_none_or(|g| (g.w, g.h) != size(w))) == Some(true) { redraw(w) },
        Event::ButtonPress(b) => match b.detail { 1 => { x::with(|x| Ok(x.keys.borrow_mut().mods = keys::Keys::held(b.state))); press(Point { x: b.event_x as i32, y: b.event_y as i32 }); } 4 | 5 => wheel(b.detail == 5), _ => {} },
        Event::ButtonRelease(b) if b.detail == 1 => released(),
        Event::LeaveNotify(l) if l.mode == NotifyMode::NORMAL => left(),
        Event::KeyPress(k) => { let v = x::with(|x| { let mut s = x.keys.borrow_mut(); s.mods = keys::Keys::held(k.state); Ok(s.vk(k.detail)) }); if let Some(Some(v)) = v { typed(v) } }
        Event::FocusIn(_) => post(w, Note::Grab),
        Event::FocusOut(f) if f.mode != NotifyMode::GRAB => { unfocused(); post(w, Note::Grab) }
        Event::ClientMessage(m) if x::with(|x| Ok(m.data.as_data32()[0] == x.a.WM_DELETE_WINDOW)) == Some(true) => close_panel(),
        _ => {}
    }
}
fn on_overlay(e: &Event) {
    match e {
        Event::ButtonPress(b) if b.detail == 1 => { app(|a| a.drag = Some(Point { x: b.event_x as i32, y: b.event_y as i32 })); }
        Event::ButtonRelease(b) if b.detail == 1 => { app(|a| a.dropped()); }
        _ => {}
    }
}
/// Il mouse si muove più in fretta di quanto serva ridisegnare: di tutti i movimenti in coda conta l'ultimo.
fn motion() {
    let Some(p) = S.with(|s| s.at.take()) else { return };
    if app(|a| a.drag.is_some()) == Some(true) { app(|a| a.drag_to(p)); return }
    moved(p);
    let hand = app(|a| a.hover.is_some()) == Some(true);
    if S.with(|s| s.hand.replace(hand)) != hand { x::with(|x| { x.point(S.with(|s| s.panel.get()), if hand { x::HAND } else { x::ARROW }); Ok(()) }); }
}
fn handle(e: Event) {
    let (panel, overlay, saver) = S.with(|s| (s.panel.get(), s.overlay.get(), s.saver.get()));
    if let Event::MotionNotify(m) = &e {
        if saver != 0 { if app(|a| a.stirred()) == Some(true) { idle::close() } return }
        if m.event == panel { S.with(|s| s.at.set(Some(Point { x: m.event_x as i32, y: m.event_y as i32 }))) }
        if m.event == overlay { S.with(|s| s.at.set(Some(Point { x: m.root_x as i32, y: m.root_y as i32 }))) }
        if m.event == panel || m.event == overlay { return }
    }
    motion();
    if menu::event(&e) || clip::event(&e) || tray::event(&e) { return }
    if saver != 0 {
        // I tasti di volume e musica non lo chiudono.
        if let Event::KeyPress(k) = &e { if x::with(|x| Ok(x.keys.borrow().media(k.detail))) == Some(true) { return } }
        if let Event::KeyPress(_) | Event::ButtonPress(_) = &e { return idle::touched() }
    }
    match &e {
        Event::KeyPress(k) if k.event != panel => {
            let i = x::with(|x| { let s = x.keys.borrow(); Ok(if s.repeated(k) { None } else { s.hotkey(k) }) }).flatten();
            if let Some(i) = i { hotkey(i) }
        }
        Event::KeyRelease(k) => { x::with(|x| { x.keys.borrow_mut().up(k); Ok(()) }); }
        Event::MappingNotify(_) => { x::with(|x| x.keys.borrow_mut().load(&x.c)); app(|a| a.bind()); }
        Event::RandrScreenChangeNotify(_) | Event::RandrNotify(_) => { x::with(|x| x.look()); idle::close(); app(|a| a.draw_overlay(true)); }
        // Un'altra copia del programma è stata avviata: chiede di aprire il pannello o il salvaschermo.
        Event::ClientMessage(m) if m.window == overlay && x::with(|x| Ok(m.type_ == x.a._HUD_PRIMA)) == Some(true) => heed(if m.data.as_data32()[0] == 2 { Note::Saver } else { Note::Open }),
        _ => {}
    }
    let w = match &e {
        Event::Expose(e) => e.window, Event::ConfigureNotify(e) => e.window, Event::ButtonPress(e) => e.event, Event::ButtonRelease(e) => e.event, Event::LeaveNotify(e) => e.event,
        Event::KeyPress(e) => e.event, Event::FocusIn(e) => e.event, Event::FocusOut(e) => e.event, Event::ClientMessage(e) => e.window, _ => 0,
    };
    if w == 0 {} else if w == panel { on_panel(w, &e) } else if w == overlay { on_overlay(&e) } else if w == saver { if let Event::Expose(_) = e { app(|a| a.saver.as_ref().map(|s| blit(s.hwnd, &s.g, s.at, &[[0, 0, s.g.w, s.g.h]]))); } }
}

static STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
extern "C" fn on_signal(_: i32) { STOP.store(true, std::sync::atomic::Ordering::Relaxed) }

pub fn run(has: impl Fn(&str) -> bool) -> Result<()> {
    let (demo, saver) = (has("--demo"), has("--salvaschermo"));
    let Some((overlay, panel)) = x::with(|x| {
        let o = x.window([0, 0, 1, 1], true, true, "HUD")?;
        // Una sola copia attiva: la seconda apre il pannello della prima. La dimostrativa non salva nulla e può affiancarla.
        for i in 0.. {
            if demo { break }
            let first = x.c.get_selection_owner(x.a._HUD_PRIMA)?.reply()?.owner;
            if first == 0 { x.c.set_selection_owner(o, x.a._HUD_PRIMA, CURRENT_TIME)?; break }
            if !has("--riavvio") || i > 50 { x.tell(first, first, x.a._HUD_PRIMA, [if saver { 2 } else { 0 }, 0, 0, 0, 0]); x.sync(); return Ok((0, 0)) }
            std::thread::sleep(Duration::from_millis(100));
        }
        let m = x.mons()[0];
        let [l, t, w, h] = panel_place((Rect { left: 0, top: 0, right: m.w, bottom: m.h }, x.dpi), 0.0);
        let p = x.window([m.x + l, m.y + t, w, h], false, false, "HUD")?;
        let mut hints = WmSizeHints::new();
        hints.min_size = Some((760, 560));
        hints.position = Some((x11rb::properties::WmSizeHintsSpecification::ProgramSpecified, m.x + l, m.y + t));
        hints.set_normal_hints(&x.c, p)?;
        x.atoms(p, x.a._NET_WM_WINDOW_TYPE, &[x.a._NET_WM_WINDOW_TYPE_NORMAL]);
        x.atoms(o, x.a._NET_WM_WINDOW_TYPE, &[x.a._NET_WM_WINDOW_TYPE_NOTIFICATION]);
        // Per la modalità gioco di Steam Deck: è un riquadro da tenere sopra al gioco.
        x.cards(o, x.a.GAMESCOPE_EXTERNAL_OVERLAY, &[1]);
        x.point(p, x::ARROW);
        Ok((o, p))
    }) else { return Err("nessun server grafico X11 o XWayland (variabile DISPLAY)".into()) };
    if overlay == 0 { return Ok(()) }
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 5);
        for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] { libc::signal(s, on_signal as *const () as libc::sighandler_t); }
    }
    S.with(|s| { s.panel.set(panel); s.overlay.set(overlay) });
    grab(overlay, false);
    let res = Res::new()?;
    let pic = icon(&res, 64)?;
    x::with(|x| { x.icon(panel, &pic); Ok(()) });
    App::start(res, overlay, panel, demo, false)?;
    if !demo { tray::dock() }
    begin(saver, !has("--avvio") && !has("--minimized"));
    while !S.with(|s| s.quit.get()) && !STOP.load(std::sync::atomic::Ordering::Relaxed) { turn_once()? }
    end();
    x::with(|x| { x.sync(); Ok(()) });
    Ok(())
}
/// Un giro: messaggi, cose rimandate, disegno, timer; poi si dorme fino al prossimo.
fn turn_once() -> Result<()> {
    while let Some(e) = x::with(|x| Ok(match x.queue.borrow_mut().pop_front() { Some(e) => Some(e), None => x.c.poll_for_event()? })).ok_or("il server grafico si è chiuso")? { handle(e) }
    motion();
    while let Some(n) = S.with(|s| s.notes.borrow_mut().pop_front()) { heed(n) }
    let now = Instant::now();
    for id in 1..5 { if S.with(|s| s.timers[id].get()).is_some_and(|t| t <= now) { timer(0, id, match id { TICK => 1000, ECHO => 80, _ => 15 }); beat(id) } }
    if S.with(|s| s.dirty.take()) {
        app(|a| if visible(a.panel) && a.paint_panel() { if let Some(g) = &a.pg { blit(a.panel, g, Point::default(), &[[0, 0, g.w, g.h]]) } });
    }
    let next = S.with(|s| s.timers.iter().filter_map(|t| t.get()).min()).map_or(1000, |t| t.saturating_duration_since(Instant::now()).as_micros().div_ceil(1000) as i32);
    let fd = x::with(|x| { x.c.flush()?; if let Some(e) = x.c.poll_for_event()? { x.queue.borrow_mut().push_back(e); return Ok(-1) } Ok(std::os::fd::AsRawFd::as_raw_fd(x.c.stream())) }).ok_or("il server grafico si è chiuso")?;
    if fd >= 0 && S.with(|s| s.notes.borrow().is_empty() && !s.dirty.get()) { unsafe { libc::poll(&mut libc::pollfd { fd, events: libc::POLLIN, revents: 0 }, 1, next.clamp(0, 1000)); } }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percorsi_di_wine() {
        let p = |a: &str, i, x| wine_path(a, i, x).to_string_lossy().into_owned();
        assert_eq!(p(r"Z:\home\io\giochi\Gioco\gioco.exe", None, None), "/home/io/giochi/Gioco/gioco.exe");
        assert_eq!(p(r"C:\Program Files\Gioco\gioco.exe", None, Some("/home/io/.wine")), "/home/io/.wine/drive_c/Program Files/Gioco/gioco.exe");
        // Steam dà ai giochi un disco suo: vale la cartella che dichiara.
        assert_eq!(p(r"S:\common\Fallout76\Fallout76.exe", Some("/ssd/steamapps/common/Fallout76"), Some("/ssd/steamapps/compatdata/1/pfx")), "/ssd/steamapps/common/Fallout76/Fallout76.exe");
        assert_eq!(p(r"Z:\ssd\steamapps\common\Fallout76\bin\Fallout76.exe", Some("/ssd/steamapps/common/Fallout76"), None), "/ssd/steamapps/common/Fallout76/bin/Fallout76.exe");
    }
    #[test]
    fn ora_e_programma() {
        let t = now();
        assert!(t.wYear >= 2026 && (1..=12).contains(&t.wMonth) && t.wHour < 24);
        assert_eq!(exe_path(std::process::id()), std::env::current_exe().ok());
    }
}
