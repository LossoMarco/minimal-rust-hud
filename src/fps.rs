//! FPS senza toccare il gioco: il sistema dice quando un fotogramma viene presentato (`sys::frames`), qui li contiamo.
use crate::sys::frames;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;

/// Fotogramma: istante e chi lo ha presentato (la swapchain DirectX, oppure `KERNEL`).
pub type Frame = (i64, u64);
/// Visto dal kernel: è l'unica fonte per Vulkan e OpenGL.
pub const KERNEL: u64 = 0;

static TARGET: AtomicU32 = AtomicU32::new(0);
static FRAMES: Mutex<Vec<Frame>> = Mutex::new(Vec::new());

/// Gli ultimi due capitano solo in Windows.
#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Status { Ok, NeedAdmin, Error(u32) }

pub fn set_target(pid: u32) {
    if TARGET.swap(pid, Relaxed) != pid { FRAMES.lock().unwrap().clear() }
}
pub fn target() -> u32 { TARGET.load(Relaxed) }
/// Un fotogramma del gioco seguito.
pub fn seen(at: i64, chain: u64) { if let Ok(mut f) = FRAMES.lock() { if f.len() < 40_000 { f.push((at, chain)) } } }
/// Fotogrammi arrivati dall'ultima chiamata, non per forza in ordine.
fn drain() -> Vec<Frame> { std::mem::take(&mut *FRAMES.lock().unwrap()) }

/// Trasforma gli istanti in FPS correnti e 1% più lento dell'ultimo minuto.
///
/// Windows raccoglie gli eventi in blocchi separati per core e non ne garantisce l'ordine di consegna. Perciò a ogni giro si chiede di
/// consegnare tutto e si contano solo i fotogrammi precedenti alla richiesta del giro prima: quelli ci sono di sicuro.
pub struct Meter { freq: f64, last: Option<i64>, chain: u64, wait: Vec<Frame>, asked: i64, times: std::collections::VecDeque<f32>, quiet: u32, shown: Option<f32> }
impl Meter {
    pub fn new() -> Meter { Meter::with(frames::freq()) }
    fn with(freq: f64) -> Meter { Meter { freq, last: None, chain: KERNEL, wait: vec![], asked: 0, times: Default::default(), quiet: 0, shown: None } }
    pub fn reset(&mut self) { *self = Meter::with(self.freq) }
    /// Un giro al secondo: restituisce gli FPS e i tempi (ms) dei fotogrammi nuovi.
    pub fn tick(&mut self) -> (Option<f32>, Vec<f32>) {
        frames::pull();
        let r = self.push(drain(), self.asked);
        self.asked = frames::ask();
        r
    }
    /// La swapchain più attiva; il kernel solo se DirectX vede meno di metà dei fotogrammi (Vulkan e OpenGL).
    fn source(&self, f: &[Frame]) -> u64 {
        let mut n: Vec<(u64, usize)> = vec![];
        for (_, c) in f { match n.iter_mut().find(|x| x.0 == *c) { Some(x) => x.1 += 1, None => n.push((*c, 1)) } }
        let count = |c: u64| n.iter().find(|x| x.0 == c).map_or(0, |x| x.1);
        let (best, k) = (n.iter().filter(|x| x.0 != KERNEL).max_by_key(|x| x.1).copied().unwrap_or((KERNEL, 0)), count(KERNEL));
        if best.1 * 2 < k || best.0 == KERNEL { return KERNEL }
        // A parità, o quasi, si resta su quella di prima.
        if self.chain != KERNEL && count(self.chain) * 2 > best.1 { self.chain } else { best.0 }
    }
    /// Conta i fotogrammi precedenti a `until`; gli altri aspettano il prossimo giro.
    fn push(&mut self, new: Vec<Frame>, until: i64) -> (Option<f32>, Vec<f32>) {
        self.wait.extend(new);
        self.wait.sort_unstable();
        let rest = self.wait.split_off(self.wait.partition_point(|f| f.0 < until));
        let ready = std::mem::replace(&mut self.wait, rest);
        if !ready.is_empty() {
            let c = self.source(&ready);
            if c != self.chain { self.chain = c; self.last = None }
        }
        let mut new = Vec::with_capacity(ready.len());
        for (x, _) in ready.into_iter().filter(|f| f.1 == self.chain) {
            if let Some(l) = self.last { let ms = ((x - l) as f64 / self.freq * 1000.0) as f32; if ms > 0.05 && ms < 1000.0 { new.push(ms) } }
            self.last = Some(x);
        }
        if new.is_empty() {
            self.quiet += 1;
            // Un caricamento può fermare i fotogrammi per un attimo: il gioco non è chiuso.
            if self.quiet > 2 { self.shown = None; self.last = None }
        } else {
            self.quiet = 0;
            self.shown = Some(1000.0 * new.len() as f32 / new.iter().sum::<f32>());
            self.times.extend(&new);
            let mut tot: f32 = self.times.iter().sum();
            while tot > 60_000.0 { tot -= self.times.pop_front().unwrap_or(tot) }
        }
        (self.shown, new)
    }
    pub fn low(&self) -> Option<f32> {
        if self.shown.is_none() || self.times.len() < 200 { return None }
        let mut v: Vec<f32> = self.times.iter().copied().collect();
        let i = v.len() * 99 / 100;
        Some(1000.0 / *v.select_nth_unstable_by(i, f32::total_cmp).1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: i64 = 10_000_000;
    /// `fps` fotogrammi al secondo tra i secondi `a` e `b`.
    fn frames(chain: u64, fps: i64, a: i64, b: i64) -> Vec<Frame> { (a * fps..b * fps).map(|i| (i * S / fps, chain)).collect() }

    #[test]
    fn conta_fps_e_un_percento() {
        let mut m = Meter::with(S as f64);
        let (mut t, mut fps) = (0i64, None);
        for _ in 0..5 {
            let mut v = vec![];
            for i in 0..100 { t += if i % 50 == 0 { 200_000 } else { 100_000 }; v.push((t, 7)) }
            fps = m.push(v, i64::MAX).0;
        }
        assert!((fps.unwrap() - 98.0).abs() < 1.0, "{fps:?}");
        assert!((m.low().unwrap() - 50.0).abs() < 1.0, "{:?}", m.low());
        for _ in 0..3 { fps = m.push(vec![], i64::MAX).0 }
        assert_eq!(fps, None);
    }
    /// Il gioco passa da un core all'altro e ogni core consegna i suoi eventi per conto proprio, anche un secondo dopo.
    #[test]
    fn eventi_in_ritardo_e_in_disordine() {
        let mut m = Meter::with(S as f64);
        let all = frames(7, 90, 0, 12);
        for s in 1..=10i64 {
            // Il core i consegna a ogni secondo ciò che ha visto fino a i quarti di secondo prima.
            let new = (0..4i64).rev().flat_map(|c| {
                let end = s * S - c * S / 4;
                all.iter().enumerate().filter(move |(i, f)| *i as i64 % 4 == c && f.0 >= end - S && f.0 < end).map(|x| *x.1)
            }).collect();
            let fps = m.push(new, (s - 1) * S).0;
            if s > 2 { assert!((fps.unwrap() - 90.0).abs() < 1.0, "secondo {s}: {fps:?}") }
        }
    }
    #[test]
    fn sceglie_la_fonte_giusta() {
        let run = |v: Vec<Vec<Frame>>| Meter::with(S as f64).push(v.concat(), i64::MAX).0.unwrap().round();
        // Due swapchain: non si sommano. DirectX e kernel vedono gli stessi fotogrammi: non si sommano.
        assert_eq!(run(vec![frames(7, 90, 0, 2), frames(8, 30, 0, 2), frames(KERNEL, 120, 0, 2)]), 90.0);
        // Vulkan con un piccolo overlay DirectX nello stesso processo.
        assert_eq!(run(vec![frames(8, 20, 0, 2), frames(KERNEL, 110, 0, 2)]), 110.0);
        assert_eq!(run(vec![frames(KERNEL, 60, 0, 2)]), 60.0);
    }
}
