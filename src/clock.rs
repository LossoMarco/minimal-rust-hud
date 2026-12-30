//! Timer e sveglia dentro l'orologio: le stesse palette mostrano il conto alla rovescia.
use std::time::{Duration, Instant};

/// Quanto dura il finale, con tutte le palette che girano.
const RING: Duration = Duration::from_millis(3200);
#[derive(Default)]
pub struct Clock { end: Option<Instant>, paused: u32, ring: Option<(Instant, bool)>, last_min: Option<u32>, digits: Option<[u8; 6]>, seed: u32 }

fn split(s: u32) -> [u8; 6] { let (h, m, s) = (s / 3600, s / 60 % 60, s % 60); [h / 10, h % 10, m / 10, m % 10, s / 10, s % 10].map(|x| x as u8) }
impl Clock {
    /// Secondi che mancano, arrotondati per eccesso: appena avviato mostra il tempo intero.
    fn left(&self, now: Instant) -> u32 { self.end.map_or(self.paused, |e| (e.saturating_duration_since(now).as_millis() as u32).div_ceil(1000)) }
    pub fn running(&self) -> bool { self.end.is_some() }
    pub fn paused(&self) -> bool { self.paused > 0 }
    #[cfg(test)]
    fn idle(&self) -> bool { self.end.is_none() && self.paused == 0 && self.ring.is_none() }
    pub fn ringing(&self) -> bool { self.ring.is_some() }
    /// Avvia, mette in pausa o riprende.
    pub fn toggle(&mut self, secs: u32, now: Instant) {
        if self.ring.is_some() { self.ring = None; return }
        if self.end.is_some() { self.paused = self.left(now); self.end = None; return }
        let s = if self.paused > 0 { self.paused } else { secs };
        if s > 0 { self.end = Some(now + Duration::from_secs(s as u64)); self.paused = 0 }
    }
    pub fn reset(&mut self) { self.end = None; self.paused = 0; self.ring = None }
    /// Un giro: `minute` è l'ora attuale in minuti, `alarm` la sveglia se è attiva. Vero quando qualcosa scade adesso; con `true` nel campo era la sveglia.
    pub fn tick(&mut self, now: Instant, minute: u32, alarm: Option<u32>) -> Option<bool> {
        if self.ring.is_some_and(|r| now >= r.0) { self.ring = None }
        // La sveglia suona al passaggio del minuto, non se viene impostata sull'ora già in corso.
        let new = self.last_min.is_some_and(|m| m != minute);
        self.last_min = Some(minute);
        let hit = if self.end.is_some_and(|e| now + Duration::from_millis(30) >= e) { self.end = None; Some(false) } else if new && alarm == Some(minute) { Some(true) } else { None };
        if let Some(a) = hit { self.ring = Some((now + RING, a)) }
        hit
    }
    /// Cifre da mostrare al posto dell'ora (nuove e precedenti), se c'è un conto in corso o il finale.
    pub fn show(&mut self, now: Instant) -> Option<[[u8; 6]; 2]> {
        let new = if self.ring.is_some() {
            self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let s = self.seed;
            Some(std::array::from_fn(|i| (s >> (4 + i * 4)) as u8 % 10))
        } else if self.end.is_some() || self.paused > 0 { Some(split(self.left(now))) } else { None };
        let old = self.digits.or(new);
        self.digits = new;
        Some([new?, old?])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conto_alla_rovescia_e_pausa() {
        let (mut c, t) = (Clock::default(), Instant::now());
        let at = |s: u64| t + Duration::from_millis(s * 1000 + 20);
        c.toggle(65, t);
        assert_eq!(c.show(t), Some([[0, 0, 0, 1, 0, 5]; 2]));
        assert_eq!((c.tick(at(5), 1, None), c.show(at(5)).unwrap()[0]), (None, [0, 0, 0, 1, 0, 0]));
        c.toggle(65, at(5));
        assert!(c.paused() && c.tick(at(500), 1, None).is_none() && c.show(at(500)).unwrap()[0] == [0, 0, 0, 1, 0, 0]);
        c.toggle(65, at(500));
        assert_eq!(c.tick(at(559), 1, None), None);
        assert_eq!(c.tick(at(561), 1, None), Some(false));
        assert!(c.ringing() && c.show(at(561)).is_some());
        c.tick(at(565), 1, None);
        assert!(c.idle() && c.show(at(565)).is_none());
    }
    #[test]
    fn sveglia_una_volta_sola() {
        let (mut c, t) = (Clock::default(), Instant::now());
        assert_eq!(c.tick(t, 1350, Some(1350)), None);
        assert_eq!(c.tick(t, 1349, Some(1350)), None);
        assert_eq!(c.tick(t, 1350, Some(1350)), Some(true));
        assert_eq!(c.tick(t, 1350, Some(1350)), None);
        assert_eq!((c.tick(t, 1351, None), c.tick(t, 1350, None)), (None, None));
    }
}
