//! Fotogrammi presentati dai giochi, senza toccare il gioco: il server grafico (estensione Present) avvisa chi lo chiede quando un'immagine arriva sullo schermo.
//! Se un programma disegna in un altro modo si contano gli aggiornamenti della sua finestra (estensione Damage), meno precisi.
//! Gli avvisi arrivano su un collegamento a parte e si leggono una volta al secondo: la HUD non si sveglia a ogni fotogramma.
use super::Win;
use crate::fps::{self, Status, KERNEL};
use std::{cell::RefCell, collections::HashMap};
use x11rb::{connection::Connection, protocol::{damage::{self, ConnectionExt as _}, present::{self, ConnectionExt as _}, xfixes::ConnectionExt as _, xproto::ConnectionExt as _, Event}, rust_connection::RustConnection};

/// Collegamento, finestra del gioco e suo processo (il server riusa i numeri delle finestre chiuse), avvisi chiesti per ogni sua finestra interna (Present, Damage), giri dall'ultimo controllo.
struct Eye { c: RustConnection, on: (Win, u32), hooks: HashMap<Win, (u32, u32)>, age: u32, last: HashMap<u64, i64>, clock: i64 }
thread_local!(static EYE: RefCell<Option<Eye>> = const { RefCell::new(None) });

pub fn start() -> Status { Status::Ok }
pub fn stop() { EYE.with(|e| *e.borrow_mut() = None) }
pub fn freq() -> f64 { 1e6 }
/// Qui gli avvisi si leggono al momento e sono già in ordine: vale tutto ciò che è arrivato.
pub fn ask() -> i64 { i64::MAX }
pub fn network(on: bool) { super::ping::follow(on) }

fn open() -> Option<Eye> {
    let c = RustConnection::connect(None).ok()?.0;
    c.present_query_version(1, 2).ok()?.reply().ok()?;
    // Damage vuole che si dichiari anche XFixes; se manca si fa a meno.
    let _ = c.xfixes_query_version(5, 0).ok()?.reply();
    let _ = c.damage_query_version(1, 1).ok()?.reply();
    Some(Eye { c, on: (0, 0), hooks: HashMap::new(), age: 0, last: HashMap::new(), clock: 0 })
}
/// Segue la finestra del gioco e quelle che contiene: con Wine e Vulkan il disegno sta in una finestra interna.
pub fn watch(w: Win) {
    EYE.with(|e| {
        let mut e = e.borrow_mut();
        if e.is_none() { *e = open() }
        let Some(e) = &mut *e else { return };
        let on = (w, super::pid(w));
        if e.on != on { e.drop_all(); e.on = on; e.age = 0 }
        // Le finestre interne possono nascere dopo: si riguarda ogni cinque secondi.
        if e.age % 5 == 0 { e.hook(w, 0) }
        e.age += 1;
        let _ = e.c.flush();
    });
}
impl Eye {
    fn hook(&mut self, w: Win, depth: u32) {
        if self.hooks.len() > 40 { return }
        if !self.hooks.contains_key(&w) {
            let (Ok(p), Ok(d)) = (self.c.generate_id(), self.c.generate_id()) else { return };
            let ok = self.c.present_select_input(p, w, present::EventMask::COMPLETE_NOTIFY).is_ok_and(|c| c.check().is_ok());
            let seen = depth == 0 && self.c.damage_create(d, w, damage::ReportLevel::RAW_RECTANGLES).is_ok_and(|c| c.check().is_ok());
            self.hooks.insert(w, (if ok { p } else { 0 }, if seen { d } else { 0 }));
        }
        if depth > 4 { return }
        let Some(t) = self.c.query_tree(w).ok().and_then(|c| c.reply().ok()) else { return };
        for k in t.children { self.hook(k, depth + 1) }
    }
    fn drop_all(&mut self) {
        for (w, (p, d)) in self.hooks.drain() {
            if p != 0 { if let Ok(c) = self.c.present_select_input(p, w, present::EventMask::NO_EVENT) { c.ignore_error() } }
            if d != 0 { if let Ok(c) = self.c.damage_destroy(d) { c.ignore_error() } }
        }
        self.last.clear();
    }
}
/// Legge gli avvisi arrivati.
pub fn pull() {
    EYE.with(|e| {
        let mut slot = e.borrow_mut();
        let Some(e) = &mut *slot else { return };
        // Il canale tiene poche centinaia di avvisi, il resto aspetta nel server: una domanda qualsiasi lo obbliga a mandare tutto.
        if e.c.get_input_focus().ok().and_then(|r| r.reply().ok()).is_none() { *slot = None; return }
        let (now, mut new) = (monotonic(), HashMap::<u64, Vec<(i64, i64)>>::new());
        loop {
            match e.c.poll_for_event() {
                Ok(Some(Event::PresentCompleteNotify(n))) if n.kind == present::CompleteKind::PIXMAP => new.entry(n.window as u64).or_default().push((n.ust as i64, e.clock)),
                Ok(Some(Event::DamageNotify(n))) => {
                    // Il server conta i millesimi con 32 bit: ogni 49 giorni ricomincia.
                    let clock = now - ((now / 1000) as u32).wrapping_sub(n.timestamp) as i32 as i64 * 1000;
                    e.clock = clock;
                    // Più aggiornamenti nello stesso millesimo sono un fotogramma solo.
                    let v = new.entry(KERNEL).or_default();
                    if v.last().is_none_or(|l| l.0 != clock) { v.push((clock, clock)) }
                }
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(_) => { *slot = None; return }
            }
        }
        for (chain, v) in new { for at in times(&v, e.last.get(&chain).copied().unwrap_or(0), now) { e.last.insert(chain, at); fps::seen(at, chain) } }
    });
}
/// Milionesimi di secondo, nello stesso orologio del server grafico.
fn monotonic() -> i64 { let mut t = unsafe { std::mem::zeroed::<libc::timespec>() }; unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t); } t.tv_sec as i64 * 1_000_000 + t.tv_nsec as i64 / 1000 }
/// Quando è apparso ogni fotogramma, da due orologi: quello di Present e quello di Damage.
/// Il primo è preciso, ma se il gioco fa più fotogrammi di quanti lo schermo ne mostra dà a molti lo stesso istante: allora vale il secondo, al millesimo.
fn times(v: &[(i64, i64)], last: i64, now: i64) -> Vec<i64> {
    let moves = |t: fn(&(i64, i64)) -> i64| v.iter().map(t).scan(last, |l, t| { let up = t > *l + 50; *l = t.max(*l); Some(up as usize) }).sum::<usize>();
    let (a, b) = (moves(|x| x.0), moves(|x| x.1));
    // Nessuno dei due si muove: il numero è giusto lo stesso, e si distribuiscono nel tempo passato.
    if a.max(b) == 0 { let from = last.max(now - 1_000_000); return (1..=v.len() as i64).map(|i| (from + (now - from) * i / v.len() as i64).max(last + i * 60)).collect() }
    let t: Vec<i64> = v.iter().map(if a * 10 >= v.len() * 9 || a >= b { |x: &(i64, i64)| x.0 } else { |x: &(i64, i64)| x.1 }).collect();
    // Quelli con lo stesso istante si dividono il tempo trascorso dall'istante prima.
    let (mut out, mut from, mut i) = (Vec::with_capacity(t.len()), last, 0);
    while i < t.len() {
        let n = t[i..].iter().take_while(|x| **x <= t[i]).count();
        let start = if from > 0 && t[i] - from < 1_000_000 { from } else { t[i] - n as i64 * 1000 };
        for k in 1..=n as i64 { out.push((start + (t[i] - start) * k / n as i64).max(out.last().copied().unwrap_or(last) + 60)) }
        from = t[i].max(from);
        i += n;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use x11rb::protocol::xproto::*;
    #[test]
    fn due_orologi() {
        // 300 al secondo su uno schermo da 100 Hz: Present ripete, Damage no.
        let v: Vec<_> = (1..=30i64).map(|i| (i / 3 * 10_000, i * 3_333)).collect();
        assert_eq!(times(&v, 1, 100_000), v.iter().map(|x| x.1).collect::<Vec<_>>());
        let v: Vec<_> = (1..=30i64).map(|i| (i * 10_000, i * 10_000 / 1000 * 1000 + 900)).collect();
        assert_eq!(times(&v, 1, 300_000)[7], 80_000);
        assert_eq!(times(&[(0, 0); 4], 0, 2_000_000), [1_250_000, 1_500_000, 1_750_000, 2_000_000]);
        // A gruppetti: quattro insieme ogni 20 millesimi sono 5 millesimi l'uno.
        let v: Vec<_> = (0..20i64).map(|i| (0, 1_000_000 + (i / 4 + 1) * 20_000)).collect();
        assert_eq!(times(&v, 1_000_000, 2_000_000), (1..=20).map(|i| 1_000_000 + i * 5_000).collect::<Vec<_>>());
        // Il gruppetto può continuare nella lettura dopo.
        assert_eq!(times(&[(0, 9_000), (0, 19_000)], 9_000, 99_000), [9_060, 19_000]);
        assert!(times(&[], 0, 5).is_empty());
    }
    /// Una finestra vera che presenta 100 fotogrammi al secondo in una finestra interna, come fanno i giochi con Wine.
    #[test]
    fn fotogrammi_veri() {
        let Ok((c, n)) = RustConnection::connect(None) else { return eprintln!("nessun server grafico: prova saltata") };
        let s = &c.setup().roots[n];
        let make = |up: Win| { let w = c.generate_id().unwrap(); c.create_window(s.root_depth, w, up, 0, 0, 64, 64, 0, WindowClass::INPUT_OUTPUT, 0, &CreateWindowAux::new().override_redirect(1)).unwrap(); c.map_window(w).unwrap(); w };
        let (out, pix) = (make(s.root), c.generate_id().unwrap());
        let inner = make(out);
        c.create_pixmap(s.root_depth, pix, inner, 64, 64).unwrap();
        c.get_input_focus().unwrap().reply().unwrap();
        watch(out);
        let mut m = fps::Meter::new();
        let t0 = Instant::now();
        let mut shown = None;
        for i in 0..250u32 {
            // Opzione 1: subito, senza aspettare lo schermo.
            c.present_pixmap(inner, pix, i, 0u32, 0u32, 0, 0, 0u32, 0u32, 0u32, 1, 0, 0, 0, &[]).unwrap();
            c.flush().unwrap();
            if i % 80 == 79 { shown = m.tick().0 }
            std::thread::sleep((t0 + Duration::from_millis(10 * (i as u64 + 1))).saturating_duration_since(Instant::now()));
        }
        stop();
        assert!((shown.unwrap() - 100.0).abs() < 3.0, "{shown:?}");
    }
}
