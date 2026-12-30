//! Ping e pacchetti persi. Windows segnala (ETW) con quali server parla il gioco; al più attivo si manda un ping al secondo.
//! Il gioco non viene toccato e i suoi dati non si leggono: servono solo indirizzo e numero di pacchetti.
use std::collections::{HashMap, VecDeque};
use std::sync::{atomic::{AtomicU32, Ordering::Relaxed}, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::IpHelper::*;

/// Pacchetti per indirizzo dall'ultimo giro (byte dell'indirizzo nell'ordine della rete).
static SEEN: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);
static TARGET: AtomicU32 = AtomicU32::new(0);
static ANSWER: Mutex<(Option<f32>, Option<f32>)> = Mutex::new((None, None));

/// Indirizzo di Internet: niente rete di casa, questo PC, multicast.
fn public(ip: u32) -> bool {
    let [a, b, ..] = ip.to_ne_bytes();
    !(a == 0 || a == 10 || a == 127 || a >= 224 || (a == 172 && (16..32).contains(&b)) || (a == 192 && b == 168) || (a == 169 && b == 254) || (a == 100 && (64..128).contains(&b)))
}
/// Un pacchetto del gioco tra due indirizzi: quello pubblico è il server.
pub fn packet(a: u32, b: u32) {
    let Some(ip) = [a, b].into_iter().find(|x| public(*x)) else { return };
    if let Ok(mut s) = SEEN.lock() { *s.get_or_insert_default().entry(ip).or_default() += 1 }
}
/// Il server di una partita manda e riceve di continuo: almeno 8 pacchetti al secondo per 5 secondi. Si cambia solo se un altro lo supera nettamente.
#[derive(Default)]
struct Pick { last: VecDeque<HashMap<u32, u32>>, now: u32 }
impl Pick {
    fn tick(&mut self, new: HashMap<u32, u32>) -> u32 {
        if self.last.len() == 5 { self.last.pop_front(); }
        self.last.push_back(new);
        let mut sum: HashMap<u32, u32> = HashMap::new();
        for m in &self.last { for (ip, n) in m { *sum.entry(*ip).or_default() += n } }
        let mine = sum.get(&self.now).copied().unwrap_or(0);
        let best = sum.into_iter().max_by_key(|x| (x.1, x.0)).unwrap_or((0, 0));
        if mine < 40 || best.1 > mine * 2 { self.now = if best.1 >= 40 && self.last.len() == 5 { best.0 } else { 0 } }
        self.now
    }
}
/// Esito degli ultimi 60 ping: ritardo dell'ultimo arrivato e percentuale di persi.
#[derive(Default)]
struct Score { last: VecDeque<Option<u32>> }
impl Score {
    fn push(&mut self, r: Option<u32>) { if self.last.len() == 60 { self.last.pop_front(); } self.last.push_back(r) }
    fn alive(&self) -> bool { self.last.iter().any(|x| x.is_some()) }
    fn read(&self) -> (Option<f32>, Option<f32>) {
        // La media degli ultimi tre non balla come il singolo ping.
        let v: Vec<u32> = self.last.iter().rev().take(5).flatten().take(3).copied().collect();
        if v.is_empty() { return (None, None) }
        let lost = self.last.iter().filter(|x| x.is_none()).count();
        (Some(v.iter().sum::<u32>() as f32 / v.len() as f32), Some(lost as f32 * 100.0 / self.last.len() as f32))
    }
}

/// Un ping: ritardo in ms e chi ha risposto. Con `ttl` basso risponde un nodo a metà strada.
fn ping(h: HANDLE, ip: u32, ttl: u8, wait: u32) -> Option<(u32, u32, bool)> {
    let (opt, data, mut b) = (IP_OPTION_INFORMATION { Ttl: ttl, ..Default::default() }, [0u8; 32], [0u64; 32]);
    unsafe {
        if IcmpSendEcho(h, ip, data.as_ptr() as _, 32, Some(&opt), b.as_mut_ptr() as _, size_of_val(&b) as u32, wait) == 0 { return None }
        let r = (b.as_ptr() as *const ICMP_ECHO_REPLY).read();
        // 0 = risposta del server, 11013 = il nodo dove si esauriva il viaggio.
        match r.Status { 0 => Some((r.RoundTripTime, r.Address, true)), 11013 => Some((r.RoundTripTime, r.Address, false)), _ => None }
    }
}
/// Molti server di gioco non rispondono: si usa allora il nodo più vicino a loro che risponde a un ping diretto.
fn nearest(h: HANDLE, ip: u32) -> Option<u32> {
    let mut hops = vec![];
    let mut silent = 0;
    for ttl in 2..=24 {
        match ping(h, ip, ttl, 250) { Some((_, a, end)) => { silent = 0; hops.push(a); if end { break } } None => { silent += 1; if silent == 5 { break } } }
    }
    hops.into_iter().rev().find(|a| public(*a) && ping(h, *a, 128, 300).is_some_and(|r| r.2))
}
fn run() {
    let Ok(h) = (unsafe { IcmpCreateFile() }) else { return };
    let (mut ip, mut to, mut score, mut searched) = (0, 0, Score::default(), false);
    loop {
        let t0 = Instant::now();
        let want = TARGET.load(Relaxed);
        if want != ip { (ip, to, score, searched) = (want, want, Score::default(), false); *ANSWER.lock().unwrap() = (None, None) }
        if to != 0 {
            score.push(ping(h, to, 128, 900).filter(|r| r.2).map(|r| r.0));
            if !score.alive() && score.last.len() >= 4 {
                to = if searched { 0 } else { nearest(h, ip).unwrap_or(0) };
                (searched, score) = (true, Score::default());
            }
            *ANSWER.lock().unwrap() = score.read();
        }
        std::thread::sleep(Duration::from_secs(1).saturating_sub(t0.elapsed()).max(Duration::from_millis(50)));
    }
}

#[derive(Default)]
pub struct Net { pick: Pick, started: bool }
impl Net {
    /// Un giro al secondo: ping in ms e percentuale di pacchetti persi, se il gioco è online.
    pub fn tick(&mut self, on: bool) -> (Option<f32>, Option<f32>) {
        let new = SEEN.lock().unwrap().take().unwrap_or_default();
        let ip = self.pick.tick(if on { new } else { HashMap::new() });
        TARGET.store(ip, Relaxed);
        if ip == 0 { return (None, None) }
        if !self.started { self.started = std::thread::Builder::new().name("ping".into()).stack_size(128 * 1024).spawn(run).is_ok() }
        *ANSWER.lock().unwrap()
    }
    pub fn reset(&mut self) { self.pick = Pick::default(); TARGET.store(0, Relaxed) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ip(a: [u8; 4]) -> u32 { u32::from_ne_bytes(a) }
    #[test]
    fn solo_indirizzi_di_internet() {
        for a in [[10, 0, 0, 2], [192, 168, 1, 1], [172, 20, 0, 1], [127, 0, 0, 1], [224, 0, 0, 251], [255; 4], [169, 254, 1, 1], [0; 4], [100, 64, 0, 1]] { assert!(!public(ip(a)), "{a:?}") }
        for a in [[3, 120, 5, 9], [172, 32, 0, 1], [1, 1, 1, 1]] { assert!(public(ip(a)), "{a:?}") }
    }
    #[test]
    fn sceglie_il_server_della_partita() {
        let (game, stats) = (ip([3, 120, 5, 9]), ip([20, 1, 1, 1]));
        let mut p = Pick::default();
        // Le statistiche mandano poco: non sono una partita.
        for _ in 0..10 { assert_eq!(p.tick([(stats, 2)].into()), 0) }
        for _ in 0..5 { p.tick([(game, 60), (stats, 2)].into()); }
        assert_eq!(p.now, game);
        // Un picco breve altrove non lo cambia, la fine della partita sì.
        assert_eq!(p.tick([(game, 60), (stats, 90)].into()), game);
        for _ in 0..5 { p.tick(HashMap::new()); }
        assert_eq!(p.now, 0);
    }
    #[test]
    fn pacchetti_persi() {
        let mut s = Score::default();
        assert_eq!(s.read(), (None, None));
        for i in 0..100 { s.push((i % 20 != 0).then_some(38)) }
        assert_eq!(s.read(), (Some(38.0), Some(5.0)));
        for _ in 0..5 { s.push(None) }
        assert_eq!(s.read(), (None, None));
    }
}
