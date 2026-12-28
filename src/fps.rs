//! FPS senza toccare il gioco: Windows segnala (ETW) ogni fotogramma presentato, qui li contiamo.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::{Diagnostics::Etw::*, Performance::*};

const DXGI: GUID = GUID::from_u128(0xca11c036_0102_4a2d_a6ad_f03cfed5d3c9);
const D3D9: GUID = GUID::from_u128(0x783aca0a_790e_4d7f_8451_aa850511c6b9);
const KRNL: GUID = GUID::from_u128(0x802ec45a_1e99_4b83_9920_87c98277ba9d);
const NAME: PCWSTR = w!("HUD-FPS");

static TARGET: AtomicU32 = AtomicU32::new(0);
/// Istanti dei fotogrammi: [DirectX, kernel (Vulkan/OpenGL)].
static FRAMES: Mutex<[Vec<i64>; 2]> = Mutex::new([Vec::new(), Vec::new()]);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status { Ok, NeedAdmin, Error(u32) }

pub fn set_target(pid: u32) {
    if TARGET.swap(pid, Relaxed) != pid { *FRAMES.lock().unwrap() = [Vec::new(), Vec::new()] }
}
pub fn target() -> u32 { TARGET.load(Relaxed) }
/// Fotogrammi arrivati dall'ultima chiamata; DirectX ha la precedenza, altrimenti il kernel.
pub fn drain() -> Vec<i64> {
    let mut f = FRAMES.lock().unwrap();
    let [dx, k] = std::mem::take(&mut *f);
    if dx.is_empty() { k } else { dx }
}

unsafe extern "system" fn on_event(r: *mut EVENT_RECORD) {
    let r = &*r;
    let h = &r.EventHeader;
    if h.ProcessId != TARGET.load(Relaxed) || h.ProcessId == 0 { return }
    // DXGI: le chiamate di prova (flag TEST) non sono fotogrammi.
    if h.ProviderId == DXGI && r.UserDataLength >= 12 && *(r.UserData as *const u8).add(8) & 1 != 0 { return }
    let i = (h.ProviderId == KRNL) as usize;
    if let Ok(mut f) = FRAMES.lock() { if f[i].len() < 20_000 { f[i].push(h.TimeStamp) } }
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

pub fn start() -> Status {
    #[repr(C)]
    struct Ids { on: u8, res: u8, n: u16, ids: [u16; 2] }
    unsafe {
        stop();
        let mut h = CONTROLTRACE_HANDLE::default();
        let e = StartTraceW(&mut h, NAME, &mut props().p);
        if e == ERROR_ACCESS_DENIED { return Status::NeedAdmin }
        if e != ERROR_SUCCESS { return Status::Error(e.0) }
        // Solo gli eventi "fotogramma presentato": filtrati da Windows alla fonte.
        for (g, key, ids, n) in [(DXGI, 0u64, [42u16, 55], 2u16), (D3D9, 0, [1, 0], 1), (KRNL, 0x8000000, [184, 0], 1)] {
            let f = Ids { on: 1, res: 0, n, ids };
            let mut fd = EVENT_FILTER_DESCRIPTOR { Ptr: &f as *const _ as u64, Size: 4 + 2 * n as u32, Type: EVENT_FILTER_TYPE_EVENT_ID };
            let p = ENABLE_TRACE_PARAMETERS { Version: ENABLE_TRACE_PARAMETERS_VERSION_2, EnableFilterDesc: &mut fd, FilterDescCount: 1, ..Default::default() };
            let _ = EnableTraceEx2(h, &g, EVENT_CONTROL_CODE_ENABLE_PROVIDER.0, TRACE_LEVEL_INFORMATION as u8, key, 0, 0, Some(&p));
        }
        std::thread::Builder::new().name("fps".into()).stack_size(256 * 1024).spawn(|| {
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
pub fn stop() { unsafe { let _ = ControlTraceW(CONTROLTRACE_HANDLE::default(), NAME, &mut props().p, EVENT_TRACE_CONTROL_STOP); } }

/// Trasforma gli istanti in FPS correnti e 1% più lento dell'ultimo minuto.
pub struct Meter { freq: f64, last: Option<i64>, times: std::collections::VecDeque<f32>, quiet: u32, shown: Option<f32> }
impl Meter {
    pub fn new() -> Meter {
        let mut f = 0;
        unsafe { let _ = QueryPerformanceFrequency(&mut f); }
        Meter::with(f as f64)
    }
    fn with(freq: f64) -> Meter { Meter { freq, last: None, times: Default::default(), quiet: 0, shown: None } }
    pub fn reset(&mut self) { *self = Meter::with(self.freq) }
    /// Restituisce gli FPS e i tempi (ms) dei fotogrammi nuovi.
    pub fn push(&mut self, mut t: Vec<i64>) -> (Option<f32>, Vec<f32>) {
        t.sort_unstable();
        let mut new = Vec::with_capacity(t.len());
        for x in t {
            if let Some(l) = self.last { let ms = ((x - l) as f64 / self.freq * 1000.0) as f32; if ms > 0.05 && ms < 1000.0 { new.push(ms) } }
            self.last = Some(x);
        }
        if new.is_empty() {
            self.quiet += 1;
            // Windows consegna gli eventi a blocchi: un secondo vuoto non vuol dire gioco fermo.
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
    #[test]
    fn conta_fps_e_un_percento() {
        let mut m = Meter::with(10_000_000.0);
        let (mut t, mut fps) = (0i64, None);
        for _ in 0..5 {
            let mut v = vec![];
            for i in 0..100 { t += if i % 50 == 0 { 200_000 } else { 100_000 }; v.push(t) }
            fps = m.push(v).0;
        }
        assert!((fps.unwrap() - 98.0).abs() < 1.0, "{fps:?}");
        assert!((m.low().unwrap() - 50.0).abs() < 1.0, "{:?}", m.low());
        for _ in 0..3 { fps = m.push(vec![]).0 }
        assert_eq!(fps, None);
    }
}
