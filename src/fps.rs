//! FPS senza toccare il gioco: Windows segnala (ETW) ogni fotogramma presentato, qui li contiamo.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::{Diagnostics::Etw::*, Performance::*, Threading::*};

const DXGI: GUID = GUID::from_u128(0xca11c036_0102_4a2d_a6ad_f03cfed5d3c9);
const D3D9: GUID = GUID::from_u128(0x783aca0a_790e_4d7f_8451_aa850511c6b9);
const KRNL: GUID = GUID::from_u128(0x802ec45a_1e99_4b83_9920_87c98277ba9d);
/// Traffico di rete: serve solo a sapere con quale server parla il gioco.
const NET: GUID = GUID::from_u128(0x7dd42a49_5329_4832_8dfd_43d979153a88);
const NAME: PCWSTR = w!("HUD-FPS");

/// Fotogramma: istante e chi lo ha presentato (la swapchain DirectX, oppure `KERNEL`).
pub type Frame = (i64, u64);
/// Visto dal kernel: è l'unica fonte per Vulkan e OpenGL.
const KERNEL: u64 = 0;

static TARGET: AtomicU32 = AtomicU32::new(0);
static FRAMES: Mutex<Vec<Frame>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status { Ok, NeedAdmin, Error(u32) }

pub fn set_target(pid: u32) {
    if TARGET.swap(pid, Relaxed) != pid { FRAMES.lock().unwrap().clear() }
}
pub fn target() -> u32 { TARGET.load(Relaxed) }
/// Fotogrammi arrivati dall'ultima chiamata, non per forza in ordine.
pub fn drain() -> Vec<Frame> { std::mem::take(&mut *FRAMES.lock().unwrap()) }

unsafe extern "system" fn on_event(r: *mut EVENT_RECORD) {
    let r = &*r;
    let h = &r.EventHeader;
    if h.ProviderId == NET {
        // Processo, dimensione, destinazione, origine: il processo è nei dati, chi scrive l'evento può essere un altro.
        if r.UserDataLength >= 16 { let d = (r.UserData as *const [u32; 4]).read_unaligned(); if d[0] != 0 && d[0] == TARGET.load(Relaxed) { crate::net::packet(d[2], d[3]) } }
        return
    }
    if h.ProcessId != TARGET.load(Relaxed) || h.ProcessId == 0 { return }
    let mut chain = KERNEL;
    if h.ProviderId != KRNL {
        // DXGI: le chiamate di prova (flag TEST) non sono fotogrammi.
        if h.ProviderId == DXGI && r.UserDataLength >= 12 && *(r.UserData as *const u8).add(8) & 1 != 0 { return }
        // Il primo campo è l'indirizzo della swapchain.
        chain = if r.UserDataLength >= 8 { (r.UserData as *const u64).read_unaligned().max(1) } else { 1 };
    }
    if let Ok(mut f) = FRAMES.lock() { if f.len() < 40_000 { f.push((h.TimeStamp, chain)) } }
}

#[repr(C)]
struct Props { p: EVENT_TRACE_PROPERTIES, name: [u16; 64] }
fn props() -> Props {
    let mut x = Props { p: Default::default(), name: [0; 64] };
    x.p.Wnode.BufferSize = size_of::<Props>() as u32;
    x.p.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
    x.p.Wnode.ClientContext = 1; // orologio QPC
    x.p.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
    x.p.BufferSize = 32;
    x.p.FlushTimer = 1;
    x.p.LoggerNameOffset = size_of::<EVENT_TRACE_PROPERTIES>() as u32;
    x
}

/// Sessione aperta, per accendere e spegnere la rete.
static HANDLE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn enable(h: CONTROLTRACE_HANDLE, g: &GUID, key: u64, ids: [u16; 4], n: u16, on: bool) {
    #[repr(C)]
    struct Ids { on: u8, res: u8, n: u16, ids: [u16; 4] }
    let f = Ids { on: 1, res: 0, n, ids };
    let mut fd = EVENT_FILTER_DESCRIPTOR { Ptr: &f as *const _ as u64, Size: 4 + 2 * n as u32, Type: EVENT_FILTER_TYPE_EVENT_ID };
    let p = ENABLE_TRACE_PARAMETERS { Version: ENABLE_TRACE_PARAMETERS_VERSION_2, EnableFilterDesc: &mut fd, FilterDescCount: 1, ..Default::default() };
    unsafe { let _ = EnableTraceEx2(h, g, if on { EVENT_CONTROL_CODE_ENABLE_PROVIDER.0 } else { EVENT_CONTROL_CODE_DISABLE_PROVIDER.0 }, TRACE_LEVEL_INFORMATION as u8, key, 0, 0, Some(&p)); }
}
/// Traffico del gioco: UDP nei due versi e TCP in uscita. Quello in entrata no: durante uno scaricamento sarebbero decine di migliaia di eventi.
pub fn network(on: bool) {
    let h = HANDLE.load(Relaxed);
    if h != 0 { enable(CONTROLTRACE_HANDLE { Value: h }, &NET, 0x10, [10, 42, 43, 0], 3, on) }
}

pub fn start() -> Status {
    unsafe {
        stop();
        let mut h = CONTROLTRACE_HANDLE::default();
        let e = StartTraceW(&mut h, NAME, &mut props().p);
        if e == ERROR_ACCESS_DENIED { return Status::NeedAdmin }
        if e != ERROR_SUCCESS { return Status::Error(e.0) }
        // Solo gli eventi "fotogramma presentato": filtrati da Windows alla fonte.
        for (g, key, ids, n) in [(DXGI, 0u64, [42u16, 55, 0, 0], 2u16), (D3D9, 0, [1, 0, 0, 0], 1), (KRNL, 0x8000000, [184, 0, 0, 0], 1)] { enable(h, &g, key, ids, n, true) }
        HANDLE.store(h.Value, Relaxed);
        std::thread::Builder::new().name("fps".into()).stack_size(256 * 1024).spawn(|| {
            // Il programma ha priorità bassa: con la CPU piena questo thread resterebbe indietro e si perderebbero eventi.
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
            let mut name: Vec<u16> = NAME.as_wide().iter().copied().chain([0]).collect();
            let mut l = EVENT_TRACE_LOGFILEW { LoggerName: PWSTR(name.as_mut_ptr()), ..Default::default() };
            l.Anonymous1.ProcessTraceMode = PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD | PROCESS_TRACE_MODE_RAW_TIMESTAMP;
            l.Anonymous2.EventRecordCallback = Some(on_event);
            let t = OpenTraceW(&mut l);
            if t.Value != u64::MAX { let _ = ProcessTrace(&[t], None, None); let _ = CloseTrace(t); }
        }).ok();
        Status::Ok
    }
}
fn control(c: EVENT_TRACE_CONTROL) { unsafe { let _ = ControlTraceW(CONTROLTRACE_HANDLE::default(), NAME, &mut props().p, c); } }
pub fn stop() { control(EVENT_TRACE_CONTROL_STOP) }

fn now() -> i64 { let mut t = 0; unsafe { let _ = QueryPerformanceCounter(&mut t); } t }

/// Trasforma gli istanti in FPS correnti e 1% più lento dell'ultimo minuto.
///
/// Windows raccoglie gli eventi in blocchi separati per core e non ne garantisce l'ordine di consegna. Perciò a ogni giro si chiede di
/// consegnare tutto e si contano solo i fotogrammi precedenti alla richiesta del giro prima: quelli ci sono di sicuro.
pub struct Meter { freq: f64, last: Option<i64>, chain: u64, wait: Vec<Frame>, asked: i64, times: std::collections::VecDeque<f32>, quiet: u32, shown: Option<f32> }
impl Meter {
    pub fn new() -> Meter {
        let mut f = 0;
        unsafe { let _ = QueryPerformanceFrequency(&mut f); }
        Meter::with(f as f64)
    }
    fn with(freq: f64) -> Meter { Meter { freq, last: None, chain: KERNEL, wait: vec![], asked: 0, times: Default::default(), quiet: 0, shown: None } }
    pub fn reset(&mut self) { *self = Meter::with(self.freq) }
    /// Un giro al secondo: restituisce gli FPS e i tempi (ms) dei fotogrammi nuovi.
    pub fn tick(&mut self) -> (Option<f32>, Vec<f32>) {
        let r = self.push(drain(), self.asked);
        self.asked = now();
        control(EVENT_TRACE_CONTROL_FLUSH);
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
