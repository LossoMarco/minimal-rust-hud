//! Storico dell'ultimo minuto e riepilogo della sessione di gioco.
use crate::{config, sensors::Data};
use std::{collections::VecDeque, fs, os::windows::fs::MetadataExt, path::Path};
use windows::Win32::{Foundation::{FILETIME, SYSTEMTIME}, Storage::FileSystem::FileTimeToLocalFileTime, System::Time::FileTimeToSystemTime};

#[derive(Default)]
pub struct History {
    pub fps: VecDeque<f32>, pub gpu: VecDeque<f32>, pub cpu: VecDeque<f32>, pub ram: VecDeque<f32>, pub watt: VecDeque<f32>, pub vram: VecDeque<f32>,
    /// Durata (ms) dei fotogrammi dell'ultimo secondo e, per ogni secondo dell'ultimo minuto, lo scatto peggiore da 0 a 1.
    pub beat: Vec<f32>, pub worst: VecDeque<f32>,
}
/// Durata tipica e soglia oltre cui un fotogramma è uno scatto visibile.
pub fn pace(f: &[f32]) -> Option<(f32, f32)> {
    let mut v = f.to_vec();
    if v.is_empty() { return None }
    let i = v.len() / 2;
    let m = *v.select_nth_unstable_by(i, f32::total_cmp).1;
    Some((m, (m * 1.6).max(m + 4.0)))
}
impl History {
    pub fn rhythm(&mut self, frames: &[f32]) {
        let w = pace(frames).map_or(0.0, |(_, slow)| { let m = frames.iter().fold(0.0, |a: f32, b| a.max(*b)); if m > slow { (m / 90.0).clamp(0.25, 1.0) } else { 0.0 } });
        if self.worst.len() == 60 { self.worst.pop_front(); }
        self.worst.push_back(w);
        self.beat = frames.to_vec();
    }
    pub fn push(&mut self, d: &Data) {
        for (q, v) in [(&mut self.fps, d.fps), (&mut self.gpu, d.gpu_u), (&mut self.cpu, d.cpu_u), (&mut self.ram, d.ram), (&mut self.watt, d.watt()), (&mut self.vram, d.vram)] {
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
        // I primi otto nell'ordine di `config::METRIC_KEYS`.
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

/// Chi ha tenuto bassi gli FPS, in secondi: GPU, CPU (o il gioco stesso), limite di FPS.
pub type Held = [u32; 3];
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Summary {
    pub secs: u32, pub avg: f32, pub low: f32, pub gpu: f32, pub cpu: f32, pub watt: f32, pub fps: Vec<f32>,
    /// Nome del gioco e data (anno, mese, giorno); vuoti nelle sessioni registrate dalle prime versioni.
    pub game: String, pub day: [u16; 3], pub held: Held,
    /// Colori della HUD in quella partita.
    pub look: config::Palette,
}
impl Summary {
    /// Una riga: cifre, data, freni, gioco, grafico, colori.
    pub fn render(&self) -> String {
        format!("{};{:.1};{:.1};{:.1};{:.1};{:.1}|{}|{}|{}|{}|{}", self.secs, self.avg, self.low, self.gpu, self.cpu, self.watt, self.day.map(|x| x.to_string()).join("-"), self.held.map(|x| x.to_string()).join(","),
            self.game.replace(['|', '\n', '\r'], " "), self.fps.iter().map(|f| format!("{f:.0}")).collect::<Vec<_>>().join(","), self.look.map(|c| format!("{c:06x}")).join(","))
    }
    pub fn parse(s: &str) -> Option<Summary> {
        fn nums<T: std::str::FromStr, const N: usize>(s: &str, by: char) -> Option<[T; N]> { s.split(by).map(|x| x.trim().parse().ok()).collect::<Option<Vec<T>>>()?.try_into().ok() }
        let p: Vec<&str> = s.trim_end().split('|').collect();
        let h: [f32; 6] = nums(p[0], ';')?;
        let [day, held, game, fps] = p.get(1..5)? else { return None };
        Some(Summary { secs: h[0] as u32, avg: h[1], low: h[2], gpu: h[3], cpu: h[4], watt: h[5], fps: fps.split(',').filter_map(|x| x.parse().ok()).collect(), game: game.to_string(), day: nums(day, '-')?, held: nums(held, ',')?,
            look: p.get(5).and_then(|s| s.split(',').map(|c| u32::from_str_radix(c, 16).ok().filter(|c| *c <= 0xffffff)).collect::<Option<Vec<_>>>()?.try_into().ok()).unwrap_or_default() })
    }
    /// Percentuali di `held`: la somma fa sempre 100. `None` se non c'è niente di registrato.
    pub fn held_pct(&self) -> Option<[u32; 3]> {
        let t: u32 = self.held.iter().sum();
        if t == 0 { return None }
        let mut p = self.held.map(|x| (x * 100 + t / 2) / t);
        let i = (0..3).max_by_key(|i| p[*i])?;
        p[i] = 100 - (p.iter().sum::<u32>() - p[i]);
        Some(p)
    }
}
/// Giorno in cui un file è stato scritto.
fn file_day(p: &Path) -> Option<[u16; 3]> {
    let t = fs::metadata(p).ok()?.last_write_time();
    let (f, mut l, mut s) = (FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 }, FILETIME::default(), SYSTEMTIME::default());
    unsafe { FileTimeToLocalFileTime(&f, &mut l).ok()?; FileTimeToSystemTime(&l, &mut s).ok()? }
    Some([s.wYear, s.wMonth, s.wDay])
}
/// Le partite registrate, dalla più recente.
pub struct Log(pub Vec<Summary>);
/// Quante se ne tengono.
const KEEP: usize = 200;
impl Log {
    fn path() -> std::path::PathBuf { config::dir().join("storico.txt") }
    pub fn load() -> Log {
        if let Ok(s) = fs::read_to_string(Self::path()) { return Log(s.lines().filter_map(Summary::parse).collect()) }
        // Prima versione: solo l'ultima sessione, senza gioco né data. La data è quella del file.
        let old = config::dir().join("sessione.txt");
        let day = file_day(&old).unwrap_or_default();
        Log(fs::read_to_string(&old).ok().and_then(|s| { let (a, b) = s.split_once('\n')?; Summary::parse(&format!("{}|0-0-0|0,0,0||{}", a.trim(), b.trim())) }).map(|s| Summary { day, ..s }).into_iter().collect())
    }
    pub fn add(&mut self, s: Summary, save: bool) {
        self.0.insert(0, s);
        self.0.truncate(KEEP);
        if save { config::replace(&Self::path(), &self.0.iter().map(|s| s.render() + "\n").collect::<String>()) }
    }
}

/// Registra una sessione in poca memoria: istogramma dei tempi, un punto grafico ogni `step` secondi.
pub struct Recorder { secs: u32, bins: Vec<u32>, ms: f64, n: u64, gpu: f32, cpu: f32, w: (f64, u32), pts: Vec<f32>, step: u32, acc: (f32, u32), held: Held, recent: VecDeque<f32>, pub game: String }
/// Chi frena in questo secondo. GPU quasi piena: lei. FPS inchiodati su un valore: un limite. Altrimenti la CPU, o il gioco stesso.
fn holder(gpu: Option<f32>, recent: &VecDeque<f32>) -> Option<usize> {
    if gpu? >= 95.0 { return Some(0) }
    if recent.len() < 6 { return None }
    let (lo, hi) = recent.iter().fold((f32::MAX, 0f32), |(a, b), x| (a.min(*x), b.max(*x)));
    Some(if hi - lo <= (hi * 0.025).max(1.0) { 2 } else { 1 })
}
impl Recorder {
    pub fn new(game: String) -> Recorder {
        Recorder { held: [0; 3], recent: VecDeque::new(), game, secs: 0, bins: vec![0; 2000], ms: 0.0, n: 0, gpu: 0.0, cpu: 0.0, w: (0.0, 0), pts: vec![], step: 1, acc: (0.0, 0) }
    }
    pub fn add(&mut self, d: &Data, frames: &[f32]) {
        self.secs += 1;
        for f in frames { self.bins[((f * 10.0) as usize).min(1999)] += 1; self.ms += *f as f64; self.n += 1 }
        self.gpu = self.gpu.max(d.gpu_t.unwrap_or(0.0));
        self.cpu = self.cpu.max(d.cpu_t.unwrap_or(0.0));
        if let Some(w) = d.watt() { self.w.0 += w as f64; self.w.1 += 1 }
        if let Some(f) = d.fps {
            if self.recent.len() == 6 { self.recent.pop_front(); }
            self.recent.push_back(f);
            if let Some(i) = holder(d.gpu_u, &self.recent) { self.held[i] += 1 }
            self.acc.0 += f; self.acc.1 += 1;
            if self.acc.1 >= self.step { self.pts.push(self.acc.0 / self.acc.1 as f32); self.acc = (0.0, 0) }
            if self.pts.len() >= 240 { self.pts = self.pts.chunks(2).map(|c| c.iter().sum::<f32>() / c.len() as f32).collect(); self.step *= 2 }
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
            watt: if self.w.1 > 0 { (self.w.0 / self.w.1 as f64) as f32 } else { 0.0 }, fps: self.pts.clone(),
            game: self.game.clone(), day: { let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() }; [t.wYear, t.wMonth, t.wDay] }, held: self.held, look: Default::default() }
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
        let mut r = Recorder::new("Prova | uno".into());
        let d = Data { fps: Some(98.0), gpu_u: Some(97.0), gpu_t: Some(64.0), gpu_w: Some(220.0), cpu_w: Some(60.0), ..Default::default() };
        let f: Vec<f32> = (0..100).map(|i| if i % 50 == 0 { 20.0 } else { 10.0 }).collect();
        for _ in 0..3000 { r.add(&d, &f) }
        let s = r.summary();
        assert!((s.avg - 98.0).abs() < 0.5 && (s.low - 50.0).abs() < 0.5, "{} {}", s.avg, s.low);
        assert!(s.watt == 280.0 && s.gpu == 64.0 && s.fps.len() < 240 && s.secs == 3000);
        let s = Summary { look: [1, 2, 3, 0xffffff, 5, 6, 7, 8], ..s };
        let p = Summary::parse(&s.render()).unwrap();
        assert_eq!((p.look, Summary::parse("60;1;2;3;4;5|2026-1-2|0,0,0|x|1,2").unwrap().look), (s.look, [0; 8]));
        assert_eq!((p.fps, p.game.as_str(), p.day, p.held), (s.fps.clone(), "Prova   uno", s.day, [3000, 0, 0]));
        assert!(Summary::parse("").is_none() && Summary::parse("a;b\n").is_none() && Summary::parse("1;2;3;4;5;6|1-2|0,0,0|x|1").is_none());
    }
    #[test]
    fn chi_frena() {
        let q = |v: &[f32]| v.iter().copied().collect::<VecDeque<f32>>();
        let (flat, wild) = (q(&[60.0, 59.8, 60.1, 60.0, 59.9, 60.0]), q(&[90.0, 81.0, 97.0, 74.0, 88.0, 92.0]));
        assert_eq!((holder(Some(98.0), &flat), holder(Some(55.0), &flat), holder(Some(55.0), &wild), holder(None, &flat), holder(Some(55.0), &q(&[60.0]))), (Some(0), Some(2), Some(1), None, None));
        let s = |held| Summary { held, ..Default::default() }.held_pct();
        assert_eq!((s([1, 1, 1]).map(|p| p.iter().sum::<u32>()), s([81, 12, 7]), s([0, 0, 0])), (Some(100), Some([81, 12, 7]), None));
    }
    #[test]
    fn ritmo() {
        let mut h = History::default();
        h.rhythm(&[7.0; 140]);
        let mut f = vec![7.0; 140]; f[70] = 45.0;
        h.rhythm(&f);
        h.rhythm(&[]);
        assert_eq!(h.worst.iter().copied().collect::<Vec<_>>(), [0.0, 0.5, 0.0]);
    }
    #[test]
    fn data_da_un_file() {
        let p = std::env::temp_dir().join(format!("hud-prova-data-{}", std::process::id()));
        fs::write(&p, "x").unwrap();
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        assert_eq!(file_day(&p), Some([t.wYear, t.wMonth, t.wDay]));
        fs::remove_file(&p).unwrap();
        assert_eq!(file_day(&p), None);
    }
}
