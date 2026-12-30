//! Storico dell'ultimo minuto e riepilogo della sessione di gioco.
use crate::{config, sensors::Data};
use std::{collections::VecDeque, fs};

#[derive(Default)]
pub struct History { pub fps: VecDeque<f32>, pub gpu: VecDeque<f32>, pub cpu: VecDeque<f32>, pub ram: VecDeque<f32> }
impl History {
    pub fn push(&mut self, d: &Data) {
        for (q, v) in [(&mut self.fps, d.fps), (&mut self.gpu, d.gpu_u), (&mut self.cpu, d.cpu_u), (&mut self.ram, d.ram)] {
            if q.len() == 60 { q.pop_front(); }
            q.push_back(v.unwrap_or(f32::NAN));
        }
    }
}

/// Ultimo minuto di tutti i valori, per media, minimo e massimo.
#[derive(Default)]
pub struct Window(VecDeque<[f32; 12]>);
impl Window {
    pub fn push(&mut self, d: &Data) {
        if self.0.len() == 60 { self.0.pop_front(); }
        // I primi otto nell'ordine di `config::METRICS`.
        self.0.push_back([d.fps, d.gpu_t, d.gpu_u, d.vram, d.cpu_t, d.cpu_u, d.ram, d.watt(), d.gpu_w, d.gpu_mhz, d.cpu_w, d.cpu_ghz].map(|v| v.unwrap_or(f32::NAN)));
    }
    /// Media, minimo e massimo degli ultimi `n` secondi, senza scavalcare i momenti in cui il dato mancava.
    fn stat(&self, i: usize, n: u32) -> Option<(f32, f32, f32)> {
        let (mut s, mut k, mut lo, mut hi) = (0.0, 0, f32::MAX, f32::MIN);
        for v in self.0.iter().rev().take(n as usize).map(|r| r[i]).take_while(|v| !v.is_nan()) { s += v; k += 1; lo = lo.min(v); hi = hi.max(v) }
        (k > 0).then(|| (s / k as f32, lo, hi))
    }
    /// Gli stessi dati con i valori mediati: è ciò che si mostra. Grafici e sessione restano sui dati veri.
    /// Gli FPS no: sono sempre quelli dell'ultimo secondo, altrimenti un caricamento li terrebbe bassi per tutto il tempo della media.
    pub fn mean(&self, d: &Data, n: u32) -> Data {
        let (a, mut o) = (|i| self.stat(i, n).map(|s| s.0), d.clone());
        (o.gpu_t, o.gpu_u, o.vram, o.cpu_t, o.cpu_u, o.ram) = (a(1), a(2), a(3), a(4), a(5), a(6));
        (o.gpu_w, o.gpu_mhz, o.cpu_w, o.cpu_ghz) = (a(8), a(9), a(10), a(11));
        o.mm = std::array::from_fn(|i| self.stat(i, n).map(|s| (s.1, s.2)));
        o
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Summary { pub secs: u32, pub avg: f32, pub low: f32, pub gpu: f32, pub cpu: f32, pub watt: f32, pub fps: Vec<f32> }
impl Summary {
    fn path() -> std::path::PathBuf { config::dir().join("sessione.txt") }
    pub fn render(&self) -> String {
        format!("{};{:.1};{:.1};{:.1};{:.1};{:.1}\n{}\n", self.secs, self.avg, self.low, self.gpu, self.cpu, self.watt,
            self.fps.iter().map(|f| format!("{f:.0}")).collect::<Vec<_>>().join(","))
    }
    pub fn parse(s: &str) -> Option<Summary> {
        let mut l = s.lines();
        let h: Vec<f32> = l.next()?.split(';').filter_map(|x| x.parse().ok()).collect();
        if h.len() != 6 { return None }
        Some(Summary { secs: h[0] as u32, avg: h[1], low: h[2], gpu: h[3], cpu: h[4], watt: h[5], fps: l.next()?.split(',').filter_map(|x| x.parse().ok()).collect() })
    }
    pub fn load() -> Option<Summary> { Summary::parse(&fs::read_to_string(Self::path()).ok()?) }
    pub fn save(&self) { let _ = fs::write(Self::path(), self.render()); }
}

/// Registra una sessione in poca memoria: istogramma dei tempi, un punto grafico ogni `step` secondi.
pub struct Recorder { pub pid: u32, pub idle: u32, secs: u32, bins: Vec<u32>, ms: f64, n: u64, gpu: f32, cpu: f32, w: (f64, u32), pts: Vec<f32>, step: u32, acc: (f32, u32) }
impl Recorder {
    pub fn new(pid: u32) -> Recorder {
        Recorder { pid, idle: 0, secs: 0, bins: vec![0; 2000], ms: 0.0, n: 0, gpu: 0.0, cpu: 0.0, w: (0.0, 0), pts: vec![], step: 1, acc: (0.0, 0) }
    }
    pub fn add(&mut self, d: &Data, frames: &[f32]) {
        self.idle = 0;
        self.secs += 1;
        for f in frames { self.bins[((f * 10.0) as usize).min(1999)] += 1; self.ms += *f as f64; self.n += 1 }
        self.gpu = self.gpu.max(d.gpu_t.unwrap_or(0.0));
        self.cpu = self.cpu.max(d.cpu_t.unwrap_or(0.0));
        if let Some(w) = d.watt() { self.w.0 += w as f64; self.w.1 += 1 }
        if let Some(f) = d.fps {
            self.acc.0 += f; self.acc.1 += 1;
            if self.acc.1 >= self.step { self.pts.push(self.acc.0 / self.acc.1 as f32); self.acc = (0.0, 0) }
            if self.pts.len() >= 400 { self.pts = self.pts.chunks(2).map(|c| c.iter().sum::<f32>() / c.len() as f32).collect(); self.step *= 2 }
        }
    }
    pub fn secs(&self) -> u32 { self.secs }
    pub fn summary(&self) -> Summary {
        let (mut left, mut low) = (self.n / 100, 0.0);
        for (i, b) in self.bins.iter().enumerate().rev() {
            if *b as u64 > left { low = 1000.0 / ((i as f32 + 0.5) / 10.0); break }
            left -= *b as u64;
        }
        Summary { secs: self.secs, avg: if self.ms > 0.0 { (self.n as f64 * 1000.0 / self.ms) as f32 } else { 0.0 }, low, gpu: self.gpu, cpu: self.cpu,
            watt: if self.w.1 > 0 { (self.w.0 / self.w.1 as f64) as f32 } else { 0.0 }, fps: self.pts.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn media_minimo_massimo() {
        let mut w = Window::default();
        let d = |x: Option<f32>| Data { cpu_w: x, gpu_w: Some(100.0), fps: x, ..Default::default() };
        for x in [90.0, 3.0, 60.0, 30.0] { w.push(&d(Some(x))) }
        let m = w.mean(&d(Some(30.0)), 3);
        assert_eq!((m.cpu_w, m.watt(), m.mm[7], m.mm[0]), (Some(31.0), Some(131.0), Some((103.0, 160.0)), Some((3.0, 60.0))));
        assert_eq!(w.mean(&d(Some(30.0)), 1).fps, Some(30.0));
        // Dato assente: trattino. Quando torna, la media riparte da capo.
        w.push(&d(None));
        assert_eq!((w.mean(&d(None), 60).fps, w.mean(&d(None), 60).mm[0]), (None, None));
        w.push(&d(Some(50.0)));
        assert_eq!(w.mean(&d(Some(50.0)), 60).mm[0], Some((50.0, 50.0)));
        for _ in 0..100 { w.push(&d(Some(7.0))) }
        let m = w.mean(&d(Some(9.0)), 60);
        assert_eq!((w.0.len(), m.cpu_w, m.fps), (60, Some(7.0), Some(9.0)));
    }
    #[test]
    fn riepilogo() {
        let mut r = Recorder::new(1);
        let d = Data { fps: Some(98.0), gpu_t: Some(64.0), gpu_w: Some(220.0), cpu_w: Some(60.0), ..Default::default() };
        let f: Vec<f32> = (0..100).map(|i| if i % 50 == 0 { 20.0 } else { 10.0 }).collect();
        for _ in 0..3000 { r.add(&d, &f) }
        let s = r.summary();
        assert!((s.avg - 98.0).abs() < 0.5 && (s.low - 50.0).abs() < 0.5, "{} {}", s.avg, s.low);
        assert!(s.watt == 280.0 && s.gpu == 64.0 && s.fps.len() < 400 && s.secs == 3000);
        assert_eq!(Summary::parse(&s.render()).unwrap().fps, s.fps);
        assert!(Summary::parse("").is_none() && Summary::parse("a;b\n").is_none());
    }
}
