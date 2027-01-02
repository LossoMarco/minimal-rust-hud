#![windows_subsystem = "windows"]
//! HUD da gioco: finestra trasparente sopra il gioco (nessuna iniezione) più un pannello per il desktop.
//! Qui c'è ciò che vale ovunque; finestre, sensori e tutto il resto che dipende dal sistema stanno in `win` e in `linux`.
mod alert;
mod card;
mod clock;
mod config;
mod demo;
mod fps;
mod game;
mod gfx;
mod icon;
mod idle;
mod lang;
mod music;
mod net;
mod panel;
mod saver;
mod sensors;
mod session;
mod sound;
#[cfg(windows)]
#[path = "win/mod.rs"]
mod sys;
#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
mod sys;
mod ui;
mod update;

use config::*;
use lang::{tr, K};
use gfx::{Gfx, Res};
use sensors::{Data, Sensors};
use session::{History, Log, Recorder, Summary, Window};
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::mpsc::Receiver, time::Instant};
use sys::{Point, Rect, Result, Screen, Win};
use ui::{Act, Hit, Opt, Page, Run, Ui, View};

/// Timer: il giro dei dati, le palette che cadono, il salvaschermo, la risposta a un comando della musica.
const TICK: usize = 1;
const FALL: usize = 2;
pub const SPIN: usize = 3;
pub const ECHO: usize = 4;
/// Cose da fare appena lo stato è libero: il pannello, la cartolina di fine partita, il salvaschermo, una versione nuova…
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Note { Open, Card, Saver, News, Restart, Grab }
/// Durata del ribaltamento delle palette dell'orologio, in millisecondi.
const FLIP: f32 = 420.0;
/// Secondi per premere una nuova scorciatoia.
const CAPTURE_SECS: u32 = 8;

/// Gioco in corso: processo, nome del programma (è la chiave del profilo), nome e colori quando si sono trovati.
struct Play { pid: u32, exe: String, name: String, tints: Option<game::Tints>, wait: Option<Receiver<(String, Option<game::Tints>)>> }

struct App {
    cfg: Config, res: Rc<Res>, g: Gfx, pg: Option<Gfx>, hwnd: Win, panel: Win,
    sensors: Sensors, meter: fps::Meter, status: fps::Status, hist: History,
    /// Dati dell'ultimo secondo, minuto recente e valori mediati da mostrare.
    d: Data, win: Window, s: Data,
    /// Valori mostrati il secondo prima: le palette cadono da quelli.
    prev: Data,
    /// Aspetto fuori dai giochi: `cfg` è quello in uso, che durante una partita può venire dal profilo del gioco.
    base: Config, play: Option<Play>, log: Log, ui: Ui,
    clock: clock::Clock, sound: sound::Sound, alerts: alert::Alerts, net: net::Net, online: bool,
    rec: Option<Recorder>, game: Option<Screen>, seen: (u32, bool),
    expanded: bool, visible: bool, shown: bool, key: String,
    hover: Option<Act>, focus: Option<usize>, hits: Vec<Hit>, busy: Vec<Key>, capture: Option<ui::Capture>, demo: Option<i32>,
    /// Trascinamento della HUD (punto afferrato) e del cursore del pannello (indice, rettangolo).
    /// Avvio con Windows attivo; gioco in finestra: processo e secondi di fila con abbastanza fotogrammi.
    auto: bool, steady: (u32, u32), front: u32,
    drag: Option<Point>, slide: Option<(usize, [f32; 4])>, ticks: u32,
    /// Inizio del ribaltamento in corso; posizione della HUD sullo schermo.
    flip: Option<Instant>, at: Point,
    /// Salvaschermo aperto, attesa prima che parta, versioni nuove.
    saver: Option<idle::Show>, wait: idle::Wait, updater: update::Updater,
    /// Musica: chi la ascolta, le sue scorciatoie occupate, giri che restano per vedere l'effetto di un comando.
    music: music::Music, tuned: bool, tries: u32,
}
thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });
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

fn exe_name(pid: u32) -> Option<String> { Some(sys::exe_path(pid)?.file_name()?.to_string_lossy().to_lowercase().trim_end_matches(".exe").to_string()) }

impl App {
    fn view(&self) -> (Option<Summary>, bool) {
        match &self.rec { Some(r) if r.secs() >= 10 => (Some(r.summary()), true), _ => (self.log.0.first().cloned(), false) }
    }
    fn note(&self) -> Option<(&str, Act)> {
        if self.demo.is_some() { return None }
        match self.status {
            // Prima la versione nuova: basta rispondere e lascia il posto agli altri.
            _ if self.ui.news.is_some() => Some((&self.ui.tag, Act::News)),
            fps::Status::NeedAdmin => Some((tr(K::Admin), Act::Admin)),
            _ if self.sensors.wants_driver() => Some((tr(K::Driver), Act::Driver)),
            _ => None,
        }
    }

    /// Un giro al secondo: gioco in primo piano, sensori, storico, disegno.
    fn tick(&mut self) {
        let old = self.d.time;
        let frames;
        if let Some(t) = &mut self.demo {
            *t += 1;
            self.d = demo::data(*t);
            frames = demo::frames(*t);
        } else {
            self.find_game();
            self.ticks = self.ticks.wrapping_add(1);
            if self.ticks % 5 == 0 { self.sensors.retry_driver() }
            let (f, new) = self.meter.tick();
            self.d = self.sensors.read();
            self.d.fps = f;
            if self.front != 0 { self.steady = steady(self.steady, self.front, f) }
            if self.expanded { self.d.low = self.meter.low() }
            (self.d.ping, self.d.loss) = self.net.tick(self.online);
            frames = new;
        }
        self.tune();
        self.d.old = if old.wYear == 0 { self.d.time } else { old };
        self.d.flip = if sys::animations() { 1.0 } else { 0.0 };
        // Il prossimo giro cade appena dopo lo scatto del secondo, così l'orologio non ne salta nessuno.
        sys::timer(self.hwnd, TICK, 1020 - sys::now().wMilliseconds as u32);
        self.hist.push(&self.d);
        self.hist.rhythm(&frames);
        self.win.push(&self.d);
        self.record(&frames);
        let gaming = self.demo.is_some() || (self.game.is_some() && self.d.fps.is_some());
        self.d.alert = self.alerts.tick(&self.cfg, &self.d, &frames, gaming);
        self.time();
        self.prev = std::mem::replace(&mut self.s, self.win.mean(&self.d, self.cfg.secs()));
        // Attesa dei tasti a tempo: scaduta, tornano attive le scorciatoie di prima.
        if let Some(c) = &mut self.capture { c.left -= 1; if c.left == 0 { self.bind() } }
        self.update();
        self.grab();
        if self.saver.is_some() { return self.draw_saver() }
        self.draw_overlay(false);
        self.repaint();
        if self.d.flip > 0.0 && (self.g.moves() || self.panel_open()) { self.fall() }
    }
    /// La musica si ascolta solo se si vede da qualche parte, e i suoi tasti si occupano solo mentre c'è.
    fn tune(&mut self) {
        let show = self.cfg.show[MUSIC];
        if self.demo.is_none() {
            self.music.want(show || (self.cfg.saver.values[TUNE] && (self.saver.is_some() || self.ui.page == Page::Saver)));
            self.d.song = self.music.now();
        }
        let on = show && self.d.song.is_some();
        if on != self.tuned { self.tuned = on; if self.capture.is_none() { self.bind() } }
    }
    fn command(&mut self, i: usize) {
        if self.demo.is_some() || self.d.song.is_none() { return }
        self.music.send(music::CMDS[i]);
        self.tries = 25;
        sys::timer(self.hwnd, ECHO, 80);
    }
    /// Dopo un comando si aspetta che cambi qualcosa e lo si mostra subito, senza attendere il giro del secondo.
    fn echo(&mut self) {
        self.tries = self.tries.saturating_sub(1);
        let (new, old) = (self.music.now(), self.s.song.clone());
        let same = match (&new, &old) { (Some(a), Some(b)) => a.title == b.title && a.artist == b.artist && a.playing == b.playing && (a.pos - b.pos - if b.playing { (a.at - b.at).as_secs_f32() } else { 0.0 }).abs() < 1.5, (a, b) => a.is_some() == b.is_some() };
        if same { if self.tries == 0 { sys::stop(self.hwnd, ECHO) } return }
        sys::stop(self.hwnd, ECHO);
        self.d.song = new;
        if self.saver.is_some() { return }
        // Cadono solo le palette del brano: l'ora resta ferma.
        self.d.old = self.d.time;
        if let Some(n) = &mut self.d.digits { n[1] = n[0] }
        self.d.flip = if sys::animations() { 1.0 } else { 0.0 };
        self.s = self.win.mean(&self.d, self.cfg.secs());
        self.prev = Data { song: old, ..self.s.clone() };
        self.draw_overlay(true);
        self.repaint();
        if self.d.flip > 0.0 && (self.g.moves() || self.panel_open()) { self.fall() }
    }
    /// Cerca versioni nuove, mai durante una partita, e riferisce come va lo scaricamento.
    fn update(&mut self) {
        if self.demo.is_some() { return }
        if self.ticks == 20 { update::clean() }
        if self.cfg.updates && !self.ui.managed && self.play.is_none() && self.ticks > 20 { self.updater.check(self.cfg.checked) }
        let (seen, done) = self.updater.listen(&self.cfg.skip);
        if seen == Some(true) { self.cfg.checked = update::today(); self.save() }
        if done { sys::post(self.hwnd, Note::Restart) }
        if seen.is_some() { self.tell() }
    }
    /// Porta nel pannello quello che si sa della versione nuova; la prima volta lo dice anche con una notifica.
    fn tell(&mut self) {
        let first = self.ui.news.is_none();
        self.ui.news = self.updater.news.as_ref().map(|n| (n.version.clone(), self.updater.step));
        self.ui.tag = self.ui.news.as_ref().map(|n| lang::put(K::NewVersion, &n.0)).unwrap_or_default();
        if self.ui.news.is_none() { if self.ui.page == Page::News { self.ui.page = Page::Main } }
        else if first { sys::post(self.hwnd, Note::News) }
        self.repaint();
    }
    fn fall(&mut self) { self.flip = Some(Instant::now()); sys::timer(self.hwnd, FALL, 15) }
    fn repaint(&self) { if self.panel_open() { self.redraw() } }
    fn redraw(&self) { sys::redraw(self.panel) }
    /// Timer, sveglia e suono delle palette.
    fn time(&mut self) {
        let (now, t) = (Instant::now(), self.d.time);
        let end = self.clock.tick(now, t.wHour as u32 * 60 + t.wMinute as u32, self.cfg.alarm_on.then_some(self.cfg.alarm));
        // La sveglia vale una volta sola.
        if end == Some(true) { self.cfg.alarm_on = false; self.save() }
        if end.is_some() { self.ui.tool = None }
        self.time_state();
        let minute = (t.wHour, t.wMinute) != (self.d.old.wHour, self.d.old.wMinute);
        let (on, saver, show) = (self.cfg.sounds(), self.saver.is_some(), self.cfg.show[TIME]);
        // Si sentono i secondi del pannello, o quelli del salvaschermo se lo si è chiesto; il colpo del minuto anche con la HUD.
        let secs = if saver { self.cfg.saver.clock[2] } else { show && on[1] && self.panel_open() };
        let mins = secs || (show && on[0] && self.shown);
        // Per il colpo del minuto basta svegliare l'uscita audio poco prima.
        self.sound.keep(secs || (mins && (t.wSecond >= 56 || t.wSecond < 2)));
        if end.is_some() { if on[2] { self.sound.play(2) } }
        else if self.clock.ringing() {}
        else if minute && mins { self.sound.play(1) }
        else if secs && t.wSecond != self.d.old.wSecond { self.sound.play(0) }
    }
    fn time_state(&mut self) {
        self.d.digits = self.clock.show(Instant::now());
        self.d.ring = self.clock.ringing();
        self.ui.run = if self.clock.running() { Run::On } else if self.clock.paused() { Run::Paused } else { Run::Idle };
    }
    fn panel_open(&self) -> bool { sys::visible(self.panel) && !sys::iconic(self.panel) }
    /// Un fotogramma del ribaltamento: si rifanno solo le palette che cambiano, poi il timer si spegne fino al prossimo scatto.
    fn animate(&mut self) {
        let left = self.flip.map_or(0.0, |t| 1.0 - t.elapsed().as_secs_f32() * 1000.0 / FLIP).max(0.0);
        (self.d.flip, self.s.flip) = (left, left);
        if self.shown {
            let draw = || if self.expanded { ui::expanded(&self.g, &self.make_view(None, false)) } else { ui::compact(&self.g, &self.cfg, &self.s, &self.prev) };
            // Si copia un riquadro solo: quello che li contiene tutti.
            if let Some(r) = self.g.redo(draw).into_iter().reduce(|a, b| { let (x, y) = (a[0].min(b[0]), a[1].min(b[1])); [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y] }) { sys::present(self.hwnd, &self.g, self.at, Some(r)) }
        }
        self.animate_panel();
        if left > 0.0 { return }
        self.flip = None;
        sys::stop(self.hwnd, FALL);
        // Timer scaduto: le palette continuano a girare finché dura il finale.
        if self.clock.ringing() && sys::animations() {
            self.time_state();
            (self.d.flip, self.s.flip, self.s.digits) = (1.0, 1.0, self.d.digits);
            self.draw_overlay(true);
            self.repaint();
            self.fall();
        }
    }
    fn animate_panel(&self) {
        if !self.panel_open() { return }
        let Some(g) = &self.pg else { return };
        let (w, h) = sys::size(self.panel);
        // Finestra appena ridimensionata: ci pensa il disegno completo.
        if (w, h) != (g.w, g.h) { return }
        let ((ses, live), s) = (self.view(), panel_scale(self.panel, w, h));
        let parts = g.redo(|| { panel::panel(g, &self.make_view(ses.as_ref(), live), w as f32 / s, h as f32 / s); });
        sys::blit(self.panel, g, Point::default(), &parts);
    }
    fn find_game(&mut self) {
        let w = sys::front();
        let pid = sys::pid(w);
        self.game = None;
        self.front = 0;
        // Noi no, comunque si chiami il file: "hud (1).exe", "hud-linux-x86_64"…
        if pid == 0 || pid == std::process::id() { return }
        if self.seen.0 != pid { self.seen = (pid, exe_name(pid).is_some_and(|n| !sys::NOT_GAMES.contains(&n.as_str()))) }
        if !self.seen.1 { return }
        let m = sys::screen_of(w);
        if sys::covers(w, m) { self.game = Some(m) }
        else if sys::desktop_class(&sys::class_name(w)) { return }
        else if self.steady.0 == pid && self.steady.1 >= STEADY { self.game = Some(m) }
        self.front = pid;
        sys::watch(w);
        if fps::target() != pid { fps::set_target(pid); self.meter.reset() }
    }
    /// Inizia, segue e chiude la partita: comincia con i primi fotogrammi del gioco e finisce quando il suo programma si chiude.
    fn record(&mut self, frames: &[f32]) {
        if self.demo.is_some() { return }
        let pid = fps::target();
        let gaming = self.game.is_some() && self.d.fps.is_some();
        // La cartolina compare solo quando il gioco si chiude davvero, non passando a un altro programma.
        if let Some(p) = &self.play { let ended = !sys::alive(p.pid); if ended || (gaming && p.pid != pid) { self.finish(ended) } }
        if gaming {
            if self.play.is_none() { self.begin(pid) }
            if let Some(r) = &mut self.rec { r.add(&self.d, frames) }
        }
        // Nome e colori arrivano da un altro thread: leggere file qui fermerebbe la HUD.
        if let Some((name, tints)) = self.play.as_mut().and_then(|p| { let r = p.wait.as_ref()?.try_recv().ok()?; p.wait = None; Some(r) }) {
            if let Some(r) = &mut self.rec { r.game = name.clone() }
            if let Some(p) = &mut self.play { p.tints = tints; p.name = name }
            self.dress();
        }
        // Il traffico si segue solo durante una partita, e solo se il ping si vuole vedere.
        let online = self.play.is_some() && (self.cfg.show[PING] || (self.cfg.alerts && self.cfg.alert[5].0));
        if online != self.online { self.online = online; sys::frames::network(online); if !online { self.net.reset() } }
    }
    fn begin(&mut self, pid: u32) {
        let path = sys::exe_path(pid).unwrap_or_default();
        let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let (tx, rx) = std::sync::mpsc::channel();
        let title = sys::title(sys::front());
        let _ = std::thread::Builder::new().name("gioco".into()).spawn(move || { let _ = tx.send(game::identify(&path, &title)); });
        let exe = stem.to_lowercase();
        if let Some(c) = Config::load_profile(&exe) { self.base = self.cfg.clone(); self.cfg.look(&c) } else { self.base = self.cfg.clone() }
        self.rec = Some(Recorder::new(stem.clone()));
        self.play = Some(Play { pid, exe, name: stem, tints: None, wait: Some(rx) });
        self.dress();
    }
    /// Mette o toglie nome e colori del gioco in corso.
    fn dress(&mut self) {
        self.ui.game = self.play.as_ref().map(|p| p.name.clone()).unwrap_or_default();
        self.cfg.game = self.play.as_ref().and_then(|p| p.tints).map(|t| game::palettes(&t, &self.cfg.colors));
        sys::caption(self.panel, self.cfg.palette());
        self.refresh();
    }
    /// Fine della partita: si salva se è durata almeno un minuto e si torna all'aspetto generale.
    fn finish(&mut self, show: bool) {
        let Some(r) = self.rec.take() else { return };
        let look = *self.cfg.palette();
        if self.play.take().is_some() { let b = self.base.clone(); self.cfg.look(&b); self.dress() }
        if r.secs() < 60 { return }
        self.log.add(Summary { look, ..r.summary() }, true);
        if show && self.cfg.card {
            (self.ui.open, self.ui.style, self.ui.copied, self.ui.ended) = (Some(0), self.cfg.theme, false, true);
            sys::post(self.hwnd, Note::Card);
        }
    }

    /// Schermo del gioco, o il principale.
    fn home(&self) -> Screen { self.game.unwrap_or_else(sys::primary) }
    /// Schermo della HUD: quello scelto, finché è collegato.
    fn screen(&self) -> (Rect, f32) { sys::monitor(self.cfg.screen.and_then(|[x, y]| sys::screen_at(Point { x, y })).unwrap_or_else(|| self.home())) }
    /// La HUD si può afferrare solo quando il pannello è in primo piano: in gioco i clic la attraversano sempre.
    fn grab(&mut self) { sys::grab(self.hwnd, sys::visible(self.panel) && sys::front() == self.panel) }
    /// Sposta la HUD tenendo il punto afferrato sotto il mouse (coordinate dello schermo).
    fn drag_to(&mut self, p: Point) {
        let Some(o) = self.drag else { return };
        // Il mouse è passato su un altro schermo: la HUD lo segue.
        if let Some(m) = sys::screen_at(p) {
            let r = sys::monitor(m).0;
            let new = (m != self.home()).then_some([(r.left + r.right) / 2, (r.top + r.bottom) / 2]);
            if new != self.cfg.screen { self.cfg.screen = new; self.refresh() }
        }
        let (r, dpi) = self.screen();
        let m = 24.0 * dpi;
        let (x, y) = (unput((p.x - o.x - r.left) as f32, (r.right - r.left - self.g.w) as f32, m), unput((p.y - o.y - r.top) as f32, (r.bottom - r.top - self.g.h) as f32, m));
        let new = [x.unwrap_or(self.cfg.pos[0]), y.unwrap_or(self.cfg.pos[1])];
        if new != self.cfg.pos { self.cfg.pos = new; self.refresh() }
    }
    /// Il trascinamento è finito: ora si salva.
    fn dropped(&mut self) { if self.drag.take().is_some() { self.save() } }
    fn slide_to(&mut self, p: Point) {
        let Some((i, r)) = self.slide else { return };
        let (lo, hi, step) = SLIDERS[i];
        let t = ((self.mouse(p).0 - r[0] - panel::THUMB / 2.0) / (r[2] - panel::THUMB)).clamp(0.0, 1.0);
        let v = ((lo as f32 + t * (hi - lo) as f32) / step as f32).round() as u32 * step;
        if v != self.cfg.slider(i) { self.cfg.set_slider(i, v); self.refresh() }
    }
    fn unbind(&self) { for i in 0..KEYS.len() { sys::unbind(self.hwnd, i) } }
    fn bind(&mut self) {
        self.unbind();
        self.capture = None;
        let n = if self.tuned { KEYS.len() } else { PLAIN };
        self.busy = self.cfg.keys.iter().enumerate().take(n).filter(|(i, k)| !sys::bind(self.hwnd, *i, **k)).map(|x| *x.1).collect();
        self.redraw();
    }
    /// Tasto premuto durante la scelta di una scorciatoia: quelli non adatti si ignorano, quelli già di un altro comando si segnalano.
    fn captured(&mut self, k: u32) {
        let Some(i) = self.capture.map(|c| c.slot) else { return };
        if k == ESC { return self.bind() }
        let Some(key) = complete_key((sys::mods(), k)) else { return };
        if self.cfg.keys.iter().enumerate().any(|(j, x)| j != i && *x == key) {
            self.capture = Some(ui::Capture { slot: i, left: CAPTURE_SECS, taken: Some(key) });
            self.redraw();
            return
        }
        self.cfg.keys[i] = key;
        self.save();
        self.bind();
    }
    /// Durante una partita l'aspetto si salva nel profilo del gioco, tutto il resto nelle impostazioni generali.
    fn save(&self) {
        if self.demo.is_some() { return }
        let Some(p) = &self.play else { return self.cfg.save() };
        self.cfg.save_profile(&p.exe);
        let mut c = self.cfg.clone();
        c.look(&self.base);
        c.save();
    }
    /// Copia negli appunti la cartolina aperta.
    fn copy_card(&self) -> Result<()> {
        let Some(s) = self.ui.open.and_then(|i| self.log.0.get(i)) else { return Ok(()) };
        let (mut g, t) = (Gfx::new(&self.res)?, self.ui.style);
        const K: f32 = 3.0;
        g.begin((card::CARD.0 * K) as i32, (card::CARD.1 * K) as i32, K)?;

        card::card(&g, t, &self.cfg.colors[t as usize], self.cfg.solid && t == Theme::Solari, s, 0.0, 0.0, card::CARD.0);
        g.end()?;
        sys::copy_image(self.hwnd, &g)
    }

    fn draw_overlay(&mut self, force: bool) {
        let on = self.saver.is_none() && self.visible && (!self.cfg.only_game || self.game.is_some() || sys::visible(self.panel));
        let (lw, lh) = if self.expanded { ui::expanded_size(&self.cfg, &self.s) } else { ui::compact_size(&self.g, &self.cfg, &self.s) };
        if !on || lw == 0.0 { self.g.still(); if self.shown { sys::hide(self.hwnd); self.shown = false } return }
        let (r, dpi) = self.screen();
        let (mw, mh) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        let margin = 24.0 * dpi;
        let s = (dpi * self.cfg.scale as f32 / 100.0).min((mw - margin * 2.0) / lw).min((mh - margin * 2.0) / lh);
        let (w, h) = ((lw * s).round() as i32, (lh * s).round() as i32);
        let x = r.left + put(self.cfg.pos[0], mw - w as f32, margin) as i32;
        let y = r.top + put(self.cfg.pos[1], mh - h as f32, margin) as i32;
        sys::on_top(self.hwnd);
        let key = if self.expanded { String::new() } else { format!("{x},{y},{w},{h};{}", ui::compact_key(&self.cfg, &self.s)) };
        if !force && self.shown && !self.expanded && key == self.key { self.g.still(); return }
        self.key = key;
        if self.g.begin(w, h, s).is_err() { return }
        if self.expanded { ui::expanded(&self.g, &self.make_view(None, false)) } else { ui::compact(&self.g, &self.cfg, &self.s, &self.prev) }
        if self.g.end().is_err() { return }
        self.at = Point { x, y };
        sys::present(self.hwnd, &self.g, self.at, None);
        if !self.shown { sys::show(self.hwnd); self.shown = true }
    }
    fn make_view<'a>(&'a self, ses: Option<&'a Summary>, live: bool) -> View<'a> {
        View { cfg: &self.cfg, d: &self.s, old: &self.prev, hist: &self.hist, ses, live, log: &self.log.0, ui: &self.ui, note: self.note(), busy_keys: &self.busy, capture: self.capture, auto: self.auto, hover: self.hover, focus: self.focus }
    }
    /// Ridisegna il pannello in `pg`; `false` se non ci riesce.
    fn paint_panel(&mut self) -> bool {
        let (w, h) = sys::size(self.panel);
        let s = panel_scale(self.panel, w, h);
        let mut g = match self.pg.take() { Some(g) => g, None => match Gfx::new(&self.res) { Ok(g) => g, Err(_) => return false } };
        if g.begin(w, h, s).is_err() { return false }
        let (ses, live) = self.view();
        let hits = panel::panel(&g, &self.make_view(ses.as_ref(), live), w as f32 / s, h as f32 / s);
        let ok = g.end().is_ok();
        self.hits = hits;
        self.pg = Some(g);
        ok
    }
    /// Posizione del mouse nel pannello, in unità logiche.
    fn mouse(&self, p: Point) -> (f32, f32) {
        let (w, h) = sys::size(self.panel);
        let s = panel_scale(self.panel, w, h);
        (p.x as f32 / s, p.y as f32 / s)
    }
    fn hit(&self, p: Point) -> Option<Hit> {
        let (x, y) = self.mouse(p);
        self.hits.iter().find(|(r, _)| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]).copied()
    }
    fn changed(&mut self) {
        self.save();
        self.sound.set(self.cfg.volume);
        self.tune();
        // I colori del gioco possono dipendere dai propri.
        self.dress();
    }
    /// Chi sceglie un colore vuole vedere quello, non quelli presi dal gioco.
    fn own_colors(&mut self) { if self.cfg.game.is_some() { self.cfg.game_colors = false } }
    fn refresh(&mut self) {
        // Una scelta si vede subito: qui non cade nessuna paletta.
        self.d.old = self.d.time;
        self.s = self.win.mean(&self.d, self.cfg.secs());
        self.prev = self.s.clone();
        self.draw_overlay(true);
        self.redraw();
    }
    /// Applica una scelta; restituisce ciò che va fatto fuori dallo stato (finestre di sistema).
    fn act(&mut self, a: Act) -> Option<Act> {
        let t = self.cfg.theme as usize;
        match a {
            Act::Toggle(i) => self.cfg.show[i] ^= true,
            Act::Theme(x) => self.cfg.theme = x,
            Act::Preset(i) => {
                // In Solari le seconde cinque sono quelle di Blocchi, con palette colorate.
                if t == 2 { self.cfg.solid = i >= 5 }
                self.cfg.colors[t] = PRESETS[self.cfg.family()][i % 5].1;
                self.own_colors();
            }
            Act::GameColors => self.cfg.game_colors ^= true,
            Act::Rhythm => self.cfg.rhythm ^= true,
            Act::Alerts => self.cfg.alerts ^= true,
            Act::Alert(i) => self.cfg.alert[i].0 ^= true,
            Act::Limit(i, n) => self.cfg.alert[i] = (true, n as u8),
            // Accendendo un suono lo si sente subito.
            Act::Sound(i) => { self.cfg.toggle_sound(i); if self.cfg.sound[i] { self.sound.play([1, 0, 2][i]) } }
            Act::Ticking => { self.cfg.toggle_ticking(); self.sound.set(self.cfg.volume); if self.cfg.ticks() { self.sound.play(!self.cfg.sound[1] as usize) } }
            Act::Card => self.cfg.card ^= true,
            Act::Forget => { if let Some(p) = &self.play { Config::drop_profile(&p.exe); let b = self.base.clone(); self.cfg.look(&b) } self.dress(); return None }
            Act::NoCard => (self.cfg.card, self.ui.open, self.ui.tab) = (false, None, 2),
            Act::Set(o, i) => {
                let s = &mut self.cfg.saver;
                match o {
                    Opt::Start => s.start = i as u8,
                    Opt::Stop => s.stop = i as u8,
                    Opt::Style => s.style = Some(i as u8),
                    Opt::Value => s.values[i] ^= true,
                    Opt::Clock => { s.clock[i] ^= true; if i == 2 && s.clock[2] { if self.cfg.volume == 0 { self.cfg.volume = 100; self.sound.set(100) } self.sound.play(0) } }
                    Opt::Light => s.light = i as u8,
                    Opt::Tint => s.color = Some(SWATCHES[i]),
                }
            }
            Act::Updates => {
                self.cfg.updates ^= true;
                // Riaccendendo si guarda subito.
                if self.cfg.updates { self.cfg.checked = 0; self.updater.soon() } else { self.updater.news = None; self.tell() }
            }
            Act::Install => { self.updater.install(); self.tell(); return None }
            Act::Later => { self.updater.news = None; self.tell(); return None }
            Act::Skip => { if let Some(n) = self.updater.news.take() { self.cfg.skip = n.version } self.tell() }
            Act::Tab(_) | Act::Open(_) | Act::Scroll(_) | Act::Style(_) | Act::Close | Act::Copy | Act::Saver | Act::News => {
                match a {
                    Act::Tab(i) => (self.ui.tab, self.ui.pick) = (i, None),
                    Act::Open(i) => (self.ui.open, self.ui.style, self.ui.copied, self.ui.ended) = (Some(i), self.cfg.theme, false, false),
                    Act::Saver => (self.ui.page, self.ui.off) = (Page::Saver, sys::power::screen_off()),
                    Act::News => self.ui.page = Page::News,
                    Act::Scroll(down) => self.ui.from = if down { (self.ui.from + 5).min(self.log.0.len().saturating_sub(5)) } else { self.ui.from.saturating_sub(5) },
                    Act::Style(t) => (self.ui.style, self.ui.copied) = (t, false),
                    Act::Copy => self.ui.copied = self.copy_card().is_ok(),
                    _ => (self.ui.open, self.ui.page) = (None, Page::Main),
                }
                self.focus = None;
                self.repaint();
                return None;
            }
            Act::Pick(i) => { self.ui.pick = if self.ui.pick == Some(i) { None } else { Some(i) }; self.focus = None; self.repaint(); return None }
            Act::Paint(n) => if let Some(i) = self.ui.pick {
                // Si parte dai colori che si vedono, anche se vengono dal gioco.
                self.cfg.colors[t] = *self.cfg.palette();
                self.cfg.colors[t][i] = SWATCHES[n];
                self.own_colors();
            }
            Act::Music(i) => { self.command(i); return None }
            Act::Tool(i) => { self.ui.tool = if self.ui.tool == Some(i) { None } else { Some(i) }; self.repaint(); return None }
            Act::Digit(i, up) => {
                let (alarm, step) = (self.ui.tool == Some(1), panel::DIGITS[i]);
                let (v, max) = if alarm { (&mut self.cfg.alarm, 1440) } else { (&mut self.cfg.timer, 6000) };
                // Ogni cifra gira su sé stessa, come le palette vere: dopo l'ultima torna la prima.
                *v = turn(*v, step, up, max);
            }
            Act::Mins(m) => self.cfg.timer = m * 60,
            Act::Go if self.ui.tool == Some(1) => { self.cfg.alarm_on ^= true; self.ui.tool = None }
            Act::Go => { self.clock.toggle(self.cfg.timer, Instant::now()); self.ui.tool = None; self.time_state() }
            Act::Zero => { self.clock.reset(); self.time_state() }
            Act::Point(i) => self.cfg.pos = POINTS[i],
            Act::Row => self.cfg.row ^= true,
            Act::MinMax => self.cfg.minmax ^= true,
            Act::Slide(_) => return None,
            Act::OnlyGame => self.cfg.only_game ^= true,
            Act::Key(i) => {
                // Durante la scelta le scorciatoie attuali sono sospese, così si possono ripremere.
                self.unbind();
                self.capture = Some(ui::Capture { slot: i, left: CAPTURE_SECS, taken: None });
                self.redraw();
                return None;
            }
            Act::Startup if self.demo.is_some() => return None,
            Act::Admin | Act::Driver | Act::Quit | Act::Startup | Act::Lang | Act::Run(_) | Act::Try | Act::Whats => return Some(a),
        }
        self.changed();
        None
    }
}

/// Cambia di uno la cifra che vale `step` in ore e minuti (o minuti e secondi): le decine di minuti e secondi arrivano a 5.
fn turn(v: u32, step: u32, up: bool, max: u32) -> u32 {
    let n = match step { 1 | 60 => 10, 10 => 6, _ => max / 600 + (max % 600 > 0) as u32 };
    let d = v / step % n;
    let v = v - d * step + (d + if up { 1 } else { n - 1 }) % n * step;
    // Dopo le 19 la seconda cifra delle ore si ferma a 3.
    if v < max { v } else { v % 60 + (max / 60 - 1) * 60 }
}
/// Scala del pannello: ingrandimento dello schermo, ridotto se la finestra è più piccola del minimo.
fn panel_scale(h: Win, w: i32, ht: i32) -> f32 { sys::dpi(h).min(w as f32 / panel::PANEL_MIN.0).min(ht as f32 / panel::PANEL_MIN.1).max(0.2) }
/// Dove si apre il pannello la prima volta: al centro dello schermo, poco più in alto. `bar` è l'altezza della barra del titolo, se fa parte della finestra.
fn panel_place((r, dpi): (Rect, f32), bar: f32) -> [i32; 4] {
    let (w, h) = (((panel::PANEL.0 * dpi) as i32).min(r.right - 80), ((panel::PANEL.1 * dpi + bar * dpi) as i32).min(r.bottom - 100));
    [(r.right - w) / 2, ((r.bottom - h) / 2 - 20).max(0), w, h]
}

// ---------- comandi ----------
fn do_act(a: Act) {
    match app(|s| s.act(a)).flatten() {
        Some(Act::Lang) => if let Some((h, now)) = app(|a| (a.panel, a.cfg.lang)) {
            sys::menu(h, &lang::LANGS.map(|l| l.1), Some(now), |i| { app(|a| { a.cfg.lang = i; lang::set(i); a.changed(); a.tell() }); })
        },
        // Dal pannello il comando "pannello" può solo chiuderlo.
        Some(Act::Run(3)) => close_panel(),
        Some(Act::Run(i)) => hotkey(i),
        Some(Act::Try) => idle::open(true),
        Some(Act::Quit) => sys::quit(),
        Some(Act::Whats) => if let Some(v) = app(|a| a.ui.news.as_ref().map(|n| n.0.clone())).flatten() { sys::browse(&update::page(&v)) },
        Some(a) => sys::act(a),
        None => {}
    }
}
fn hotkey(i: usize) {
    match i {
        0 => { app(|a| { a.cfg.theme = THEMES[(a.cfg.theme as usize + 1) % 3]; a.changed() }); }
        1 => { app(|a| { a.expanded ^= true; a.visible = true; a.draw_overlay(true) }); }
        2 => { app(|a| { a.visible ^= true; a.draw_overlay(true) }); }
        PLAIN.. => { app(|a| a.command(i - PLAIN)); }
        _ => if app(|a| sys::visible(a.panel) && sys::front() == a.panel) == Some(true) { close_panel() } else { sys::show_panel(false) }
    }
}
/// Menu dell'icona accanto all'orologio.
fn tray_menu() {
    let Some(h) = app(|a| a.hwnd) else { return };
    sys::menu(h, &[K::MenuTheme, K::MenuExpand, K::MenuHide, K::Panel, K::Saver, K::Quit].map(tr), None, |i| match i { 4 => idle::open(true), 5 => sys::quit(), i => hotkey(i) })
}
/// Aggiornamento riuscito: parte la versione nuova, che aspetta la chiusura di questa.
fn restart() {
    let ok = update::me().is_some_and(|p| std::process::Command::new(p).arg("--riavvio").spawn().is_ok());
    if ok { sys::quit() }
}
fn heed(n: Note) {
    match n {
        Note::Open => sys::show_panel(false),
        Note::Card => sys::show_panel(true),
        Note::Saver => idle::open(true),
        Note::News => if let Some((h, s)) = app(|a| (a.hwnd, a.ui.tag.clone())) { sys::notify(h, &s) },
        Note::Restart => restart(),
        Note::Grab => { app(|a| a.grab()); }
    }
}
/// Un timer è scattato.
fn beat(id: usize) {
    match id {
        FALL => { app(|a| a.animate()); }
        SPIN => { app(|a| a.spin_saver()); }
        ECHO => { app(|a| a.echo()); }
        _ => { app(|a| a.tick()); if let Some(n) = app(|a| a.wait()).flatten() { idle::go(n) } }
    }
}

// ---------- mouse e tastiera nel pannello ----------
/// Un clic; `true` se il mouse va seguito anche fuori dalla finestra.
fn press(p: Point) -> bool {
    // Ogni clic chiude la scelta in corso; sullo stesso pulsante la annulla e basta.
    let was = app(|a| { a.focus = None; let c = a.capture.map(|c| c.slot); if c.is_some() { a.bind() } c }).flatten();
    let mut hold = false;
    match app(|a| a.hit(p)).flatten() {
        Some((_, Act::Key(i))) if was == Some(i) => {}
        Some((r, Act::Slide(i))) => { hold = true; app(|a| { a.slide = Some((i, r)); a.slide_to(p) }); }
        Some((_, x)) => do_act(x),
        None => {}
    }
    app(|a| a.redraw());
    hold
}
fn moved(p: Point) {
    app(|a| {
        a.slide_to(p);
        if a.slide.is_some() { return }
        let n = a.hit(p).map(|h| h.1);
        if n != a.hover { a.hover = n; a.redraw() }
    });
}
fn released() { app(|a| if let Some((i, _)) = a.slide.take() { a.changed(); if i == 3 { a.sound.play(1) } }); }
fn left() { app(|a| if a.hover.take().is_some() { a.redraw() }); }
fn wheel(down: bool) { app(|a| if a.ui.tab == 3 && a.ui.open.is_none() && a.hits.iter().any(|h| matches!(h.1, Act::Scroll(_))) { a.act(Act::Scroll(down)); }); }
/// Finestra lasciata a metà scelta: si tengono i tasti di prima.
fn unfocused() { app(|a| if a.capture.is_some() { a.bind() }); }
/// Un tasto premuto, con il codice che ha in Windows.
fn typed(k: u32) {
    if app(|a| { let c = a.capture.is_some(); if c { a.captured(k) } c }) == Some(true) { return }
    match k {
        // Tab, anche all'indietro.
        0x09 => {
            let back = sys::mods() & SHIFT != 0;
            app(|a| { let n = a.hits.len().max(1); a.focus = Some(match a.focus { None => if back { n - 1 } else { 0 }, Some(i) => (i + if back { n - 1 } else { 1 }) % n }); a.redraw() });
        }
        // Invio e spazio.
        0x0D | 0x20 => if let Some(Some(x)) = app(|a| a.focus.and_then(|i| a.hits.get(i)).map(|h| h.1)) { do_act(x) },
        // Le frecce (sinistra, su, destra, giù) muovono il cursore selezionato con Tab.
        0x25..=0x28 => { app(|a| if let Some((_, Act::Slide(i))) = a.focus.and_then(|f| a.hits.get(f).copied()) {
            let (v, step) = (a.cfg.slider(i), SLIDERS[i].2);
            a.cfg.set_slider(i, if k == 0x26 || k == 0x27 { v + step } else { v.saturating_sub(step) });
            a.changed()
        }); }
        ESC => if app(|a| { let b = a.ui.open.take().is_some() || std::mem::take(&mut a.ui.page) != Page::Main || a.ui.pick.take().is_some() || a.ui.tool.take().is_some(); if b { a.redraw() } b }) != Some(true) { close_panel() },
        _ => {}
    }
}
/// Chiudere il pannello lo nasconde e ne libera la memoria; la HUD resta attiva.
fn close_panel() {
    let Some(h) = app(|a| a.panel) else { return };
    sys::hide(h);
    app(|a| { if a.capture.is_some() { a.bind() } a.pg = None; a.hover = None; a.focus = None; a.ui.open = None; a.ui.page = Page::Main; a.ui.pick = None; a.ui.tool = None });
}

// ---------- avvio e chiusura ----------
/// L'icona del programma, disegnata al volo.
fn icon(res: &Rc<Res>, side: i32) -> Result<Gfx> {
    let mut g = Gfx::new(res)?;
    g.begin(side, side, side as f32 / 32.0)?;
    for (x, y, w, h, c) in icon::ICON { g.rect(x as f32, y as f32, w as f32, h as f32, c) }
    g.end()?;
    Ok(g)
}
impl App {
    /// Prepara lo stato, con le due finestre già create e nascoste.
    fn start(res: Rc<Res>, hwnd: Win, panel: Win, demo: bool, admin: bool) -> Result<()> {
        let cfg = if demo { Config::default() } else { Config::load() };
        lang::set(cfg.lang);
        sys::caption(panel, cfg.palette());
        let status = if demo { fps::Status::Ok } else { sys::frames::start() };
        let sensors = Sensors::new(admin);
        let g = Gfx::new(&res)?;
        APP.with(|a| *a.borrow_mut() = Some(App {
            g, pg: None, hwnd, panel, sensors, meter: fps::Meter::new(), status, d: Data::default(), win: Window::default(), s: Data::default(), prev: Data::default(), hist: History::default(), rec: None, base: cfg.clone(), play: None, ui: Ui { managed: sys::web::managed(), ..Default::default() },
            log: if demo { demo::log() } else { Log::load() }, clock: Default::default(), sound: sound::Sound::new(cfg.volume), alerts: Default::default(), net: Default::default(), online: false, game: None, seen: (0, false), expanded: false, visible: true, shown: false, key: String::new(),
            hover: None, focus: None, hits: vec![], busy: vec![], capture: None, demo: demo.then_some(0), cfg, res, auto: sys::startup::is_on(), steady: (0, 0), front: 0, drag: None, slide: None, ticks: 0, flip: None, at: Point::default(), saver: None, wait: Default::default(), updater: Default::default(), music: Default::default(), tuned: false, tries: 0,
        }));
        Ok(())
    }
}
/// Primo giro; poi si apre ciò che è stato chiesto.
fn begin(saver: bool, panel: bool) {
    let Some(h) = app(|a| { a.bind(); if a.demo.is_some() { a.hist = demo::history(0) } a.tick(); a.hwnd }) else { return };
    if saver { sys::post(h, Note::Saver) } else if panel { sys::show_panel(false) }
}
fn end() {
    app(|a| a.finish(false));
    idle::close();
    sys::frames::stop();
    // Libera grafica e font adesso: in Windows, alla chiusura del thread, DirectWrite è già in smontaggio.
    drop(APP.with(|a| a.borrow_mut().take()));
}

fn main() -> Result<()> {
    update::me();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--foto") { return demo::shots(args.get(i + 1).map(String::as_str).unwrap_or("."), args.get(i + 2).map(String::as_str).unwrap_or("en"), args.get(i + 3).map(String::as_str)) }
    sys::run(|s| args.iter().any(|a| a == s))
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
    fn cifre_di_timer_e_sveglia() {
        // Timer 19:59 (secondi), sveglia 23:59 (minuti).
        assert_eq!((turn(1199, 1, true, 6000), turn(1199, 10, true, 6000), turn(0, 10, false, 6000), turn(5400, 600, true, 6000), turn(0, 600, false, 6000)), (1190, 1149, 50, 0, 5400));
        assert_eq!((turn(1439, 600, true, 1440), turn(1140, 600, true, 1440), turn(1380, 60, true, 1440), turn(1200, 60, false, 1440)), (239, 1380, 1380, 1380));
        for step in panel::DIGITS { for max in [1440, 6000] { for up in [true, false] { let mut v = 0; for _ in 0..500 { v = turn(v, step, up, max); assert!(v < max) } } } }
    }
    /// Uno schermo scollegato non esiste più: si torna a quello del gioco.
    #[test]
    fn schermo_scollegato() { assert!(sys::screen_at(Point { x: -30_000, y: -30_000 }).is_none() && sys::screen_at(Point::default()).is_some()) }
    #[test]
    fn processo_vivo() { assert!(sys::alive(std::process::id()) && !sys::alive(4_000_000_000)) }
    #[test]
    fn giochi_in_finestra() {
        #[cfg(windows)]
        for c in ["Chrome_WidgetWin_1", "CASCADIA_HOSTING_WINDOW_CLASS", "ApplicationFrameWindow"] { assert!(sys::desktop_class(c)) }
        for c in ["GLFW30", "SunAwtFrame", "UnityWndClass", "UnrealWindow", "SDL_app"] { assert!(!sys::desktop_class(c)) }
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
