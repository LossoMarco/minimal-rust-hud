//! Ciò che serve al salvaschermo: da quanto non si toccano mouse e tastiera, quando si spegne lo schermo, la finestra che copre tutto.
//! In X11 risponde il server grafico; in Wayland GNOME risponde con D-Bus, gli altri con il protocollo "ext-idle-notify".
use super::{dbus::{self, Arg}, wayland, x, Point, Rect, Win, S};
use std::{cell::{Cell, RefCell}, io::{Read, Write}, os::unix::net::UnixStream, process::Command, sync::atomic::{AtomicU32, AtomicU8, Ordering::Relaxed}, time::{Duration, Instant}};
use x11rb::{protocol::{dpms::{self, ConnectionExt as _}, screensaver::ConnectionExt as _, xproto::*}, CURRENT_TIME};

/// Millisecondi nell'orologio di `last_input`.
pub fn ticks() -> u32 { let mut t = unsafe { std::mem::zeroed::<libc::timespec>() }; unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t); } (t.tv_sec as u64 * 1000 + t.tv_nsec as u64 / 1_000_000) as u32 }

/// Chi sa da quanto il PC è fermo.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Source { X11, Gnome, Notify, Nobody }
fn gnome_idle() -> Option<u32> { dbus::number(dbus::call("org.gnome.Mutter.IdleMonitor", "/org/gnome/Mutter/IdleMonitor/Core", "org.gnome.Mutter.IdleMonitor", "GetIdletime", &[])) }
fn source() -> Source {
    thread_local!(static ONE: Source = if !wayland() { Source::X11 } else if gnome_idle().is_some() { Source::Gnome } else if notify::start() { Source::Notify } else { Source::Nobody });
    ONE.with(|s| *s)
}
/// Momento dell'ultimo tocco di mouse o tastiera.
pub fn last_input() -> u32 {
    thread_local!(static LAST: Cell<u32> = const { Cell::new(0) });
    let now = ticks();
    let at = match source() {
        Source::X11 => now.wrapping_sub(x::with(|x| Ok(x.c.screensaver_query_info(x.root)?.reply()?.ms_since_user_input)).unwrap_or(0)),
        Source::Gnome => now.wrapping_sub(gnome_idle().unwrap_or(0)),
        Source::Notify => notify::since().unwrap_or(now),
        // Meglio non partire mai da solo che partire mentre si lavora.
        Source::Nobody => now,
    };
    // Due orologi diversi non vanno mai d'accordo al millesimo: pochi non sono un tocco nuovo.
    LAST.with(|l| { if at.abs_diff(l.get()) > 40 { l.set(at) } l.get() })
}
/// Una scelta di GNOME e degli ambienti simili.
pub fn setting(schema: &str, key: &str) -> Option<String> {
    let o = Command::new("gsettings").args(["get", schema, key]).output().ok().filter(|o| o.status.success())?;
    String::from_utf8_lossy(&o.stdout).split_whitespace().last().map(String::from)
}
/// Una scelta di KDE, letta dai suoi file.
pub fn kde(file: &str, section: &str, key: &str) -> Option<String> { ini(&std::fs::read_to_string(super::config_dir().join(file)).ok()?, section, key) }
fn ini(s: &str, section: &str, key: &str) -> Option<String> {
    let head = format!("[{section}]");
    s.lines().map(str::trim).skip_while(|l| *l != head).skip(1).take_while(|l| !l.starts_with('[')).find_map(|l| l.split_once('=').filter(|x| x.0.trim() == key).map(|x| x.1.trim().to_string()))
}
fn desktop(name: &str) -> bool { std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.to_uppercase().contains(name)) }
/// Secondi dopo cui lo schermo si spegne; `None` = mai, o non si sa.
pub fn screen_off() -> Option<u32> {
    thread_local!(static SEEN: Cell<Option<(Instant, Option<u32>)>> = const { Cell::new(None) });
    if let Some((t, v)) = SEEN.get() { if t.elapsed() < Duration::from_secs(20) { return v } }
    let secs = |v: Option<String>| v.and_then(|v| v.parse::<u32>().ok());
    let v = if desktop("KDE") {
        // KDE spegne lo schermo dopo dieci minuti, se non si è scelto altro.
        if kde("powerdevilrc", "AC][Display", "TurnOffDisplayWhenIdle").as_deref() == Some("false") { None } else { secs(kde("powerdevilrc", "AC][Display", "TurnOffDisplayIdleTimeoutSec")).or(Some(600)) }
    } else if desktop("GNOME") || desktop("UNITY") || desktop("BUDGIE") { secs(setting("org.gnome.desktop.session", "idle-delay")) }
    else if desktop("CINNAMON") { secs(setting("org.cinnamon.desktop.session", "idle-delay")) }
    else {
        x::with(|x| {
            let (i, t) = (x.c.dpms_info()?.reply()?, x.c.dpms_get_timeouts()?.reply()?);
            let s = x.c.get_screen_saver()?.reply()?.timeout as u32;
            let d = [t.standby_timeout, t.suspend_timeout, t.off_timeout].into_iter().filter(|v| *v > 0).min().filter(|_| i.state).map(|v| v as u32);
            Ok(d.into_iter().chain([s]).filter(|v| *v > 0).min())
        }).flatten().filter(|_| !wayland())
    }.filter(|v| *v > 0);
    SEEN.set(Some((Instant::now(), v)));
    v
}
/// Un altro programma tiene acceso lo schermo (un video, una presentazione), la sessione è bloccata o lo schermo è già spento.
pub fn held() -> bool {
    // Finché si usa il PC la risposta non serve.
    if ticks().wrapping_sub(last_input()) < 8000 { return false }
    let full = { let w = super::front(); w != 0 && w != S.with(|s| s.saver.get()) && super::covers(w, super::screen_of(w)) };
    full || dbus::yes(dbus::call("org.gnome.SessionManager", "/org/gnome/SessionManager", "org.gnome.SessionManager", "IsInhibited", &[Arg::U(8)]))
        || dbus::yes(dbus::call("org.freedesktop.PowerManagement.Inhibit", "/org/freedesktop/PowerManagement/Inhibit", "org.freedesktop.PowerManagement.Inhibit", "HasInhibit", &[]))
        || dbus::yes(dbus::call("org.freedesktop.ScreenSaver", "/ScreenSaver", "org.freedesktop.ScreenSaver", "GetActive", &[]))
        || dbus::yes(dbus::call("org.gnome.ScreenSaver", "/org/gnome/ScreenSaver", "org.gnome.ScreenSaver", "GetActive", &[]))
        || !wayland() && x::with(|x| { let i = x.c.dpms_info()?.reply()?; Ok(i.state && i.power_level != dpms::DPMSMode::ON) }) == Some(true)
}
/// Tiene acceso lo schermo (e il PC) finché il salvaschermo è aperto; poi il sistema riprende i suoi tempi.
pub fn hold(on: bool) {
    thread_local!(static COOKIE: Cell<Option<u32>> = const { Cell::new(None) });
    const BUS: (&str, &str) = ("org.freedesktop.ScreenSaver", "/org/freedesktop/ScreenSaver");
    if on { if COOKIE.get().is_none() { COOKIE.set(dbus::number(dbus::call(BUS.0, BUS.1, BUS.0, "Inhibit", &[Arg::S("Minimal Rust HUD"), Arg::S("salvaschermo")]))) } }
    else if let Some(c) = COOKIE.take() { dbus::call(BUS.0, BUS.1, BUS.0, "UnInhibit", &[Arg::U(c)]); }
    x::with(|x| { x.c.screensaver_suspend(on as u32)?; Ok(()) });
}
/// Spegne lo schermo; si riaccende al primo tocco. In Wayland decide il sistema, che ha ripreso i suoi tempi.
pub fn dark(_: Win) { if !wayland() { x::with(|x| { x.c.dpms_enable()?; x.c.dpms_force_level(dpms::DPMSMode::OFF)?; Ok(()) }); } }

thread_local!(static MORE: RefCell<Vec<Win>> = const { RefCell::new(vec![]) });
/// Finestra nera sopra a tutti gli schermi, ancora nascosta, e dove comincia al suo interno lo schermo principale.
/// In Wayland una finestra non può coprirli tutti: ce n'è una per schermo, quelle in più restano nere.
pub fn window() -> Option<(Win, Point)> {
    let r = x::with(|x| {
        let m = x.mons();
        if !wayland() {
            let b = m.iter().fold(Rect { left: i32::MAX, top: i32::MAX, right: i32::MIN, bottom: i32::MIN }, |b, m| Rect { left: b.left.min(m.x), top: b.top.min(m.y), right: b.right.max(m.x + m.w), bottom: b.bottom.max(m.y + m.h) });
            return Ok((x.window([b.left, b.top, b.right - b.left, b.bottom - b.top], true, false, "HUD")?, Point { x: m[0].x - b.left, y: m[0].y - b.top }));
        }
        let full = |m: &x::Mon| { let w = x.window([m.x, m.y, m.w, m.h], false, false, "HUD")?; x.atoms(w, x.a._NET_WM_STATE, &[x.a._NET_WM_STATE_FULLSCREEN, x.a._NET_WM_STATE_ABOVE, x.a._NET_WM_STATE_SKIP_TASKBAR]); Ok::<_, Box<dyn std::error::Error>>(w) };
        for m in &m[1..] { let w = full(m)?; MORE.with(|v| v.borrow_mut().push(w)) }
        Ok((full(&m[0])?, Point::default()))
    })?;
    S.with(|s| s.saver.set(r.0));
    Some(r)
}
/// Misura dello schermo principale.
pub fn screen() -> (i32, i32) { let m = super::primary(); (m.w, m.h) }
pub fn cursor() -> Point { x::with(|x| Ok(x.cursor())).unwrap_or_default() }
/// Movimento del mouse, in punti, sotto cui non conta.
pub fn jitter() -> i32 { (6.0 * super::dpi(0)) as i32 }
/// Mostra la finestra e le dà mouse e tastiera.
pub fn raise(w: Win) {
    x::with(|x| {
        for w in MORE.with(|v| v.borrow().clone()).into_iter().chain([w]) {
            x.point(w, x::NONE);
            x.c.map_window(w)?;
            x.c.configure_window(w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE))?;
            // Alcuni ambienti ascoltano la richiesta di schermo intero solo da una finestra già aperta (1 = attiva).
            if wayland() { x.tell(x.root, w, x.a._NET_WM_STATE, [1, x.a._NET_WM_STATE_FULLSCREEN, x.a._NET_WM_STATE_ABOVE, 1, 0]) }
        }
        if wayland() { x.tell(x.root, w, x.a._NET_ACTIVE_WINDOW, [2, CURRENT_TIME, 0, 0, 0]); return Ok(()) }
        // Chi ha appena premuto una scorciatoia può averli ancora per un attimo.
        let (mut mouse, mut keys) = (false, false);
        for _ in 0..15 {
            if !mouse { mouse = x.c.grab_pointer(true, w, EventMask::BUTTON_PRESS | EventMask::POINTER_MOTION, GrabMode::ASYNC, GrabMode::ASYNC, x11rb::NONE, x11rb::NONE, CURRENT_TIME)?.reply()?.status == GrabStatus::SUCCESS }
            if !keys { keys = x.c.grab_keyboard(true, w, CURRENT_TIME, GrabMode::ASYNC, GrabMode::ASYNC)?.reply()?.status == GrabStatus::SUCCESS }
            if mouse && keys { break }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    });
}
/// Chiude la finestra e rimette davanti quella di prima.
pub fn drop(w: Win, back: Win) {
    S.with(|s| s.saver.set(0));
    x::with(|x| {
        x.c.ungrab_pointer(CURRENT_TIME)?; x.c.ungrab_keyboard(CURRENT_TIME)?;
        for w in MORE.with(|v| std::mem::take(&mut *v.borrow_mut())).into_iter().chain([w]) { x.c.destroy_window(w)?; }
        if wayland() && back != 0 { x.tell(x.root, back, x.a._NET_ACTIVE_WINDOW, [2, CURRENT_TIME, 0, 0, 0]) }
        Ok(())
    });
}

/// Inattività in Wayland: il sistema avvisa quando per mezzo secondo nessuno tocca niente, e quando si ricomincia.
mod notify {
    use super::*;
    const WAIT: u32 = 500;
    /// 0 non ancora pronto, 1 in ascolto, 2 non c'è.
    static STATE: AtomicU8 = AtomicU8::new(0);
    static SINCE: AtomicU32 = AtomicU32::new(0);
    /// Da quando è fermo; `None` se lo si sta usando.
    pub fn since() -> Option<u32> { Some(SINCE.load(Relaxed)).filter(|v| *v != 0) }
    pub fn start() -> bool {
        let _ = std::thread::Builder::new().name("inattivo".into()).stack_size(128 * 1024).spawn(|| { let _ = listen(); SINCE.store(0, Relaxed); STATE.store(2, Relaxed) });
        for _ in 0..50 { match STATE.load(Relaxed) { 0 => std::thread::sleep(Duration::from_millis(10)), s => return s == 1 } }
        false
    }
    fn word(v: u32) -> [u8; 4] { v.to_ne_bytes() }
    fn say(s: &mut UnixStream, to: u32, what: u32, args: &[u8]) -> std::io::Result<()> { s.write_all(&[&word(to)[..], &word((8 + args.len() as u32) << 16 | what), args].concat()) }
    fn listen() -> std::io::Result<()> {
        let name = std::path::PathBuf::from(std::env::var_os("WAYLAND_DISPLAY").unwrap_or_default());
        let mut s = UnixStream::connect(std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_default()).join(name))?;
        // 1 il server, 2 l'elenco di ciò che offre, 3 "elenco finito", 4 mouse e tastiera, 5 chi sa dell'inattività, 6 l'avviso.
        say(&mut s, 1, 1, &word(2))?;
        say(&mut s, 1, 0, &word(3))?;
        let (mut seat, mut idle) = (None, None);
        loop {
            let mut h = [0u8; 8];
            s.read_exact(&mut h)?;
            let n = |b: &[u8], i: usize| b.get(i..i + 4).map_or(0, |b| u32::from_ne_bytes([b[0], b[1], b[2], b[3]]));
            let (who, what) = (n(&h, 0), n(&h, 4));
            let mut b = vec![0; (what >> 16).saturating_sub(8) as usize];
            s.read_exact(&mut b)?;
            match (who, what & 0xffff) {
                (1, 0) => return Ok(()),
                (2, 0) => {
                    let len = n(&b, 4) as usize;
                    let face = String::from_utf8_lossy(b.get(8..8 + len.saturating_sub(1)).unwrap_or_default()).into_owned();
                    let version = n(&b, 8 + len.next_multiple_of(4));
                    if face == "wl_seat" && seat.is_none() { seat = Some(n(&b, 0)) }
                    if face == "ext_idle_notifier_v1" { idle = Some((n(&b, 0), version.min(2))) }
                }
                (3, 0) => {
                    let (Some(seat), Some((idle, version))) = (seat, idle) else { return Ok(()) };
                    let bind = |name: u32, face: &str, version: u32, id: u32| { let mut a = word(name).to_vec(); a.extend(word(face.len() as u32 + 1)); a.extend(face.as_bytes()); a.push(0); while a.len() % 4 != 0 { a.push(0) } a.extend(word(version)); a.extend(word(id)); a };
                    say(&mut s, 2, 0, &bind(seat, "wl_seat", 1, 4))?;
                    say(&mut s, 2, 0, &bind(idle, "ext_idle_notifier_v1", version, 5))?;
                    // La seconda versione sa ignorare chi tiene acceso lo schermo: a quello si guarda a parte.
                    say(&mut s, 5, version, &[word(6), word(WAIT), word(4)].concat())?;
                    STATE.store(1, Relaxed);
                }
                (6, 0) => SINCE.store(ticks().wrapping_sub(WAIT).max(1), Relaxed),
                (6, 1) => SINCE.store(0, Relaxed),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_di_kde() {
        let s = "[AC][Display]\nTurnOffDisplayIdleTimeoutSec=300\n\n[Battery][Display]\nTurnOffDisplayIdleTimeoutSec=120\n[KDE]\nAnimationDurationFactor=0\n";
        assert_eq!((ini(s, "AC][Display", "TurnOffDisplayIdleTimeoutSec").as_deref(), ini(s, "KDE", "AnimationDurationFactor").as_deref(), ini(s, "AC][Display", "altro"), ini(s, "X", "x")), (Some("300"), Some("0"), None, None));
    }
}
