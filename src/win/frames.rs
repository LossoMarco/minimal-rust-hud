//! Fotogrammi presentati dai giochi: li segnala Windows (ETW), senza toccare il gioco.
use crate::fps::{self, Status, KERNEL};
use std::sync::atomic::Ordering::Relaxed;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::{Diagnostics::Etw::*, Performance::*, Threading::*};

const DXGI: GUID = GUID::from_u128(0xca11c036_0102_4a2d_a6ad_f03cfed5d3c9);
const D3D9: GUID = GUID::from_u128(0x783aca0a_790e_4d7f_8451_aa850511c6b9);
const KRNL: GUID = GUID::from_u128(0x802ec45a_1e99_4b83_9920_87c98277ba9d);
/// Traffico di rete: serve solo a sapere con quale server parla il gioco.
const NET: GUID = GUID::from_u128(0x7dd42a49_5329_4832_8dfd_43d979153a88);
const NAME: PCWSTR = w!("HUD-FPS");

unsafe extern "system" fn on_event(r: *mut EVENT_RECORD) {
    let r = &*r;
    let h = &r.EventHeader;
    if h.ProviderId == NET {
        // Processo, dimensione, destinazione, origine: il processo è nei dati, chi scrive l'evento può essere un altro.
        if r.UserDataLength >= 16 { let d = (r.UserData as *const [u32; 4]).read_unaligned(); if d[0] != 0 && d[0] == fps::target() { crate::net::packet(d[2], d[3]) } }
        return
    }
    if h.ProcessId != fps::target() || h.ProcessId == 0 { return }
    let mut chain = KERNEL;
    if h.ProviderId != KRNL {
        // DXGI: le chiamate di prova (flag TEST) non sono fotogrammi.
        if h.ProviderId == DXGI && r.UserDataLength >= 12 && *(r.UserData as *const u8).add(8) & 1 != 0 { return }
        // Il primo campo è l'indirizzo della swapchain.
        chain = if r.UserDataLength >= 8 { (r.UserData as *const u64).read_unaligned().max(1) } else { 1 };
    }
    fps::seen(h.TimeStamp, chain)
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

pub fn freq() -> f64 { let mut f = 0; unsafe { let _ = QueryPerformanceFrequency(&mut f); } f as f64 }
/// Gli eventi arrivano da soli, in un altro thread.
pub fn pull() {}
/// Chiede a Windows di consegnare tutto; restituisce l'istante della richiesta: ciò che viene prima sarà arrivato di sicuro al prossimo giro.
pub fn ask() -> i64 { let t = now(); control(EVENT_TRACE_CONTROL_FLUSH); t }
