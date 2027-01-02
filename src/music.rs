//! La musica in corso su Spotify: cosa suona, a che punto è, e i comandi. Si chiede tutto al sistema (`sys::music`): niente accessi, niente rete, niente dati salvati.
use crate::sys::{music::Player, Time};
use std::{sync::{mpsc::{channel, RecvTimeoutError, Sender}, Arc, Mutex}, time::{Duration, Instant}};

/// Copertina quadrata: blu, verde, rosso e opacità di ogni punto.
#[derive(PartialEq, Debug)]
pub struct Pic { pub side: usize, pub px: Vec<u8> }
#[derive(Clone, PartialEq, Debug)]
pub struct Song {
    pub title: String, pub artist: String, pub playing: bool, pub cover: Option<Arc<Pic>>,
    /// Posizione e durata in secondi; la posizione vale nell'istante `at`.
    pub pos: f32, pub len: f32, pub at: Instant,
    /// In pausa da un pezzo: resta nel pannello, sparisce da HUD e salvaschermo.
    pub quiet: bool,
}
/// Comandi, nell'ordine delle scorciatoie.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd { Toggle, Back, Next }
pub const CMDS: [Cmd; 3] = [Cmd::Toggle, Cmd::Back, Cmd::Next];

/// Dopo quanto un brano in pausa lascia il posto.
const PATIENCE: Duration = Duration::from_secs(10);
/// Secondi tra una pagina e l'altra, quando il titolo non sta sulle palette.
const PAGE: u32 = 6;

fn mmss(s: f32) -> String { let s = s as u32; if s < 3600 { format!("{}:{:02}", s / 60, s % 60) } else { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } }
impl Song {
    pub fn frac(&self) -> f32 { if self.len > 0.0 { (self.pos / self.len).clamp(0.0, 1.0) } else { 0.0 } }
    pub fn now(&self) -> String { mmss(self.pos) }
    /// Per cinque palette: dopo un'ora, ore e minuti.
    pub fn short(&self) -> String { let s = self.pos as u32; if s < 3600 { self.now() } else { format!("{}H{:02}", s / 3600, s / 60 % 60) } }
    pub fn time(&self) -> String { if self.len > 0.0 { format!("{} / {}", mmss(self.pos), mmss(self.len)) } else { self.now() } }
    /// Cosa scrivere su `n` palette all'ora `t`: se il titolo non ci sta si gira pagina, come sui tabelloni veri. Con `artist` c'è anche chi suona.
    pub fn page(&self, n: usize, artist: bool, t: &Time) -> String {
        let mut all: Vec<String> = vec![];
        for s in [Some(&self.title), Some(&self.artist).filter(|a| artist && !a.is_empty())].into_iter().flatten() {
            let (mut line, mut len) = (String::new(), 0);
            for w in s.to_uppercase().split_whitespace() {
                let k = w.chars().count();
                if len > 0 && len + 1 + k > n { all.push(std::mem::take(&mut line)); len = 0 }
                if len > 0 { line.push(' '); len += 1 }
                line.extend(w.chars().take(n));
                len += k.min(n);
            }
            if len > 0 { all.push(line) }
        }
        let i = (t.wMinute as u32 * 60 + t.wSecond as u32) / PAGE;
        if all.is_empty() { String::new() } else { all.swap_remove(i as usize % all.len()) }
    }
}

/// Chi ascolta sta in un thread suo: le risposte del sistema possono farsi aspettare e la HUD non deve fermarsi.
#[derive(Default)]
pub struct Music { to: Option<Sender<Cmd>>, song: Arc<Mutex<Option<Song>>>, still: Option<Instant> }
impl Music {
    /// Si ascolta solo finché serve a qualcuno.
    pub fn want(&mut self, on: bool) {
        if on == self.to.is_some() { return }
        self.to = None;
        self.song = Default::default();
        if !on { return }
        let ((tx, rx), out) = (channel(), self.song.clone());
        let run = move || {
            let mut p = Player::default();
            // Dopo un comando si guarda più spesso, per mostrarne subito l'effetto.
            let mut soon = 0;
            loop {
                let s = p.read();
                if let Ok(mut o) = out.lock() { *o = s }
                match rx.recv_timeout(Duration::from_millis(if soon > 0 { 80 } else { 1000 })) {
                    Ok(c) => { p.send(c); soon = 20 }
                    Err(RecvTimeoutError::Timeout) => soon = (soon - 1).max(0),
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        };
        if std::thread::Builder::new().name("musica".into()).spawn(run).is_ok() { self.to = Some(tx) }
    }
    pub fn send(&self, c: Cmd) { if let Some(t) = &self.to { let _ = t.send(c); } }
    /// Il brano adesso, con la posizione portata avanti fino a questo istante.
    pub fn now(&mut self) -> Option<Song> {
        let mut s = self.song.lock().ok()?.clone()?;
        let now = Instant::now();
        if s.playing { s.pos += (now - s.at).as_secs_f32(); self.still = None } else { self.still.get_or_insert(now); }
        if s.len > 0.0 { s.pos = s.pos.min(s.len) }
        s.at = now;
        s.quiet = self.still.is_some_and(|t| now - t > PATIENCE);
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn song(title: &str) -> Song { Song { title: title.into(), artist: "Nora Vale".into(), playing: true, cover: None, pos: 134.0, len: 232.0, at: Instant::now(), quiet: false } }
    #[test]
    fn tempi() {
        let s = song("x");
        assert_eq!((s.time().as_str(), s.now().as_str(), (s.frac() * 1000.0) as u32), ("2:14 / 3:52", "2:14", 577));
        assert_eq!((Song { len: 0.0, ..s.clone() }.time().as_str(), Song { len: 0.0, ..s.clone() }.frac(), mmss(3725.9).as_str()), ("2:14", 0.0, "1:02:05"));
    }
    /// Ogni pagina sta nelle palette e nessuna parola si perde.
    #[test]
    fn pagine() {
        let at = |s: u16| Time { wSecond: s, ..Default::default() };
        let s = song("Una canzone dal titolo davvero lungo");
        let all: Vec<String> = (0..4).map(|i| s.page(16, true, &at(i * 6))).collect();
        assert_eq!(all, ["UNA CANZONE DAL", "TITOLO DAVVERO", "LUNGO", "NORA VALE"]);
        assert_eq!((s.page(16, false, &at(18)), song("Corta").page(16, false, &at(59)), song("").page(16, false, &at(0))), ("UNA CANZONE DAL".into(), "CORTA".into(), String::new()));
        assert_eq!(song("Precipitevolissimevolmente").page(21, false, &at(0)).chars().count(), 21);
    }
    /// In pausa resta per un po', poi si fa da parte; la posizione avanza solo se suona.
    #[test]
    fn in_pausa() {
        let mut m = Music::default();
        let put = |m: &Music, s: Song| *m.song.lock().unwrap() = Some(s);
        let old = Instant::now() - Duration::from_secs(3);
        put(&m, Song { at: old, ..song("x") });
        let n = m.now().unwrap();
        assert!((136.9..137.5).contains(&n.pos) && !n.quiet, "{n:?}");
        put(&m, Song { at: old, playing: false, ..song("x") });
        let n = m.now().unwrap();
        assert!(n.pos == 134.0 && !n.quiet);
        m.still = Some(Instant::now() - PATIENCE - Duration::from_millis(5));
        assert!(m.now().unwrap().quiet);
        put(&m, song("x"));
        assert!(!m.now().unwrap().quiet);
        put(&m, Song { pos: 231.0, at: old, ..song("x") });
        assert_eq!(m.now().unwrap().pos, 232.0);
    }
}
