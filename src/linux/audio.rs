//! Uscita audio con ALSA, che c'è sempre: anche PipeWire e PulseAudio rispondono a lei. Si carica solo al primo suono.
use crate::sound::RATE;
use std::{ffi::{c_char, c_int, c_long, c_uint, c_void, CStr}, sync::{mpsc::{channel, Receiver, RecvTimeoutError, Sender}, Mutex}, time::{Duration, Instant}};

enum Say { Play(Vec<i16>), Stop, Awake(bool) }
static LINE: Mutex<Option<Sender<Say>>> = Mutex::new(None);
fn tell(s: Say) {
    let mut l = LINE.lock().unwrap();
    let tx = l.get_or_insert_with(|| { let (tx, rx) = channel(); let _ = std::thread::Builder::new().name("audio".into()).stack_size(256 * 1024).spawn(move || run(rx)); tx });
    let _ = tx.send(s);
}
/// Suona un WAV; uno nuovo ferma quello di prima.
pub fn play(wav: &[u8]) { tell(Say::Play(wav[44.min(wav.len())..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect())) }
pub fn stop() { if LINE.lock().unwrap().is_some() { tell(Say::Stop) } }
/// Cuffie Bluetooth e monitor si addormentano tra un colpetto e l'altro, e al risveglio si mangiano quelli dopo.
/// Un fruscio al limite dello zero li tiene svegli e non si sente.
pub struct Awake;
impl Awake {
    pub fn new() -> Option<Awake> { tell(Say::Awake(true)); Some(Awake) }
    /// Se l'uscita si ferma la riapre chi suona.
    pub fn runs(&mut self) -> bool { true }
}
impl Drop for Awake { fn drop(&mut self) { tell(Say::Awake(false)) } }

type Pcm = *mut c_void;
struct Alsa {
    open: unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int,
    setup: unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int,
    write: unsafe extern "C" fn(Pcm, *const i16, usize) -> c_long,
    recover: unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int,
    drop: unsafe extern "C" fn(Pcm) -> c_int,
    prepare: unsafe extern "C" fn(Pcm) -> c_int,
    close: unsafe extern "C" fn(Pcm) -> c_int,
}
impl Alsa {
    fn load() -> Option<Alsa> {
        unsafe extern "C" fn quiet(_: *const c_char, _: c_int, _: *const c_char, _: c_int, _: *const c_char) {}
        unsafe {
            let h = libc::dlopen(c"libasound.so.2".as_ptr(), libc::RTLD_NOW);
            if h.is_null() { return None }
            let find = |n: &CStr| { let f = libc::dlsym(h, n.as_ptr()); (!f.is_null()).then_some(f) };
            macro_rules! f { ($n:literal) => { std::mem::transmute(find($n)?) } }
            // Senza questo scriverebbe i suoi errori nel terminale.
            if let Some(f) = find(c"snd_lib_error_set_handler") { let f: unsafe extern "C" fn(*const c_void) -> c_int = std::mem::transmute(f); f(quiet as *const c_void); }
            Some(Alsa { open: f!(c"snd_pcm_open"), setup: f!(c"snd_pcm_set_params"), write: f!(c"snd_pcm_writei"), recover: f!(c"snd_pcm_recover"), drop: f!(c"snd_pcm_drop"), prepare: f!(c"snd_pcm_prepare"), close: f!(c"snd_pcm_close") })
        }
    }
    fn start(&self) -> Option<Pcm> {
        unsafe {
            let mut p = std::ptr::null_mut();
            if (self.open)(&mut p, c"default".as_ptr(), 0, 0) < 0 { return None }
            // 16 bit, un canale, 80 millesimi di riserva: il colpetto resta insieme alla paletta.
            if (self.setup)(p, 2, 3, 1, RATE as u32, 1, 80_000) < 0 { (self.close)(p); return None }
            Some(p)
        }
    }
}
fn run(rx: Receiver<Say>) {
    let Some(a) = Alsa::load() else { return };
    let (mut pcm, mut awake, mut wave, mut at, mut seed): (Option<Pcm>, _, Vec<i16>, _, _) = (None, false, vec![], 0, 11u32);
    const BLOCK: usize = RATE / 25;
    // A che punto sarebbe un'uscita vera: una finta accetta tutto subito, e senza freno si scriverebbe all'infinito.
    let mut due = Instant::now();
    loop {
        let still = !awake && at >= wave.len();
        // Fermo: dopo due secondi l'uscita si chiude e il thread dorme.
        let m = if !still { rx.try_recv().map_err(|e| if e == std::sync::mpsc::TryRecvError::Disconnected { RecvTimeoutError::Disconnected } else { RecvTimeoutError::Timeout }) }
            else if pcm.is_some() { rx.recv_timeout(Duration::from_secs(2)) } else { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) };
        match m {
            Ok(Say::Play(w)) => (wave, at) = (w, 0),
            Ok(Say::Stop) => { at = wave.len(); if let Some(p) = pcm { unsafe { (a.drop)(p); (a.prepare)(p); } } }
            Ok(Say::Awake(on)) => awake = on,
            Err(RecvTimeoutError::Disconnected) => return,
            Err(_) if still => { if let Some(p) = pcm.take() { unsafe { (a.close)(p); } } continue }
            Err(_) => {}
        }
        if !awake && at >= wave.len() { continue }
        if pcm.is_none() { pcm = a.start() }
        let Some(p) = pcm else { at = wave.len(); std::thread::sleep(Duration::from_secs(1)); continue };
        let b: Vec<i16> = (0..BLOCK).map(|i| wave.get(at + i).copied().unwrap_or_else(|| { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 30) as i16 % 3 - 1 })).collect();
        at += BLOCK;
        due = due.max(Instant::now()) + Duration::from_millis(40);
        let early = due.saturating_duration_since(Instant::now());
        if early > Duration::from_millis(200) { std::thread::sleep(Duration::from_millis(40)) }
        unsafe {
            let r = (a.write)(p, b.as_ptr(), b.len());
            if r < 0 && ((a.recover)(p, r as c_int, 1) < 0 || (a.write)(p, b.as_ptr(), b.len()) < 0) { (a.close)(p); pcm = None; std::thread::sleep(Duration::from_millis(500)) }
        }
    }
}
