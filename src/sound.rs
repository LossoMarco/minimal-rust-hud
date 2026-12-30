//! Suono delle palette: un colpetto secco di plastica, calcolato all'avvio. Nessun file audio.
use std::{cell::OnceCell, sync::mpsc::{channel, Sender}};
use windows::core::{PCWSTR, PSTR};
use windows::Win32::Media::{Audio::*, MMTIME, TIME_BYTES};

const RATE: usize = 44_100;
/// Suoni pronti in memoria: un secondo, un cambio di minuto, la fine di timer e sveglia.
pub struct Sound { wav: [Vec<u8>; 3], volume: u32, awake: OnceCell<Sender<bool>> }

/// Cuffie Bluetooth e monitor si addormentano tra un colpetto e l'altro, e al risveglio si mangiano quelli dopo.
/// Un secondo di fruscio al limite dello zero, ripetuto da Windows senza fine, li tiene svegli e non si sente.
struct Awake { h: HWAVEOUT, head: Box<WAVEHDR>, _hiss: Vec<i16>, at: u32 }
impl Awake {
    fn new() -> Option<Awake> {
        let mut seed = 11u32;
        let mut hiss: Vec<i16> = (0..RATE).map(|_| { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 30) as i16 % 3 - 1 }).collect();
        let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: RATE as u32, nAvgBytesPerSec: RATE as u32 * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
        let mut h = HWAVEOUT::default();
        unsafe {
            if waveOutOpen(Some(&mut h), WAVE_MAPPER, &f, None, None, CALLBACK_NULL) != 0 { return None }
            let mut a = Awake { h, head: Box::new(WAVEHDR { lpData: PSTR(hiss.as_mut_ptr() as _), dwBufferLength: RATE as u32 * 2, ..Default::default() }), _hiss: hiss, at: u32::MAX };
            if waveOutPrepareHeader(h, &mut *a.head, HEAD) != 0 { return None }
            a.head.dwFlags |= WHDR_BEGINLOOP | WHDR_ENDLOOP;
            a.head.dwLoops = u32::MAX;
            (waveOutWrite(h, &mut *a.head, HEAD) == 0).then_some(a)
        }
    }
    /// Falso se l'uscita non avanza più, per esempio perché le cuffie sono state spente.
    fn runs(&mut self) -> bool {
        let mut t = MMTIME { wType: TIME_BYTES, ..Default::default() };
        let ok = unsafe { waveOutGetPosition(self.h, &mut t, size_of::<MMTIME>() as u32) } == 0;
        let at = unsafe { t.u.cb };
        ok && std::mem::replace(&mut self.at, at) != at
    }
}
const HEAD: u32 = size_of::<WAVEHDR>() as u32;
impl Drop for Awake { fn drop(&mut self) { unsafe { waveOutReset(self.h); waveOutUnprepareHeader(self.h, &mut *self.head, HEAD); waveOutClose(self.h); } } }

/// Rumore filtrato attorno a `freq`, che si spegne in `len` secondi.
fn burst(out: &mut [f32], at: f32, freq: f32, q: f32, len: f32, gain: f32, seed: &mut u32) {
    let (w, s) = ((std::f32::consts::TAU * freq / RATE as f32), (at * RATE as f32) as usize);
    let alpha = w.sin() / (2.0 * q);
    let (b, a1, a2) = (alpha / (1.0 + alpha), -2.0 * w.cos() / (1.0 + alpha), (1.0 - alpha) / (1.0 + alpha));
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    for (i, o) in out.iter_mut().skip(s).take((len * RATE as f32) as usize).enumerate() {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let x = (*seed >> 16) as f32 / 32768.0 - 1.0;
        let y = b * (x - x2) - a1 * y1 - a2 * y2;
        (x2, x1, y2, y1) = (x1, x, y1, y);
        *o += y * gain * (-6.0 * i as f32 / (len * RATE as f32)).exp();
    }
}
/// `times` sono gli istanti di ogni paletta che batte.
fn wav(times: &[f32], volume: u32) -> Vec<u8> {
    let mut s = vec![0f32; ((times.last().unwrap_or(&0.0) + 0.09) * RATE as f32) as usize];
    let mut seed = 7;
    for (i, t) in times.iter().enumerate() {
        // Ogni paletta è un po' diversa dalle altre, come nei tabelloni veri.
        let k = 1.0 + 0.07 * ((i * 5 % 7) as f32 / 3.0 - 1.0);
        burst(&mut s, *t, 2600.0 * k, 1.1, 0.020, 1.0, &mut seed);
        burst(&mut s, *t + 0.001, 820.0 * k, 1.6, 0.042, 1.3, &mut seed);
    }
    let top = s.iter().fold(0.001f32, |m, x| m.max(x.abs()));
    let k = (volume as f32 / 100.0).powf(1.6) * 0.7 / top * 32767.0;
    let n = s.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + n as usize);
    b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend((RATE as u32).to_le_bytes()); b.extend((RATE as u32 * 2).to_le_bytes()); b.extend(2u16.to_le_bytes()); b.extend(16u16.to_le_bytes());
    b.extend(b"data"); b.extend(n.to_le_bytes());
    for x in s { b.extend(((x * k) as i16).to_le_bytes()) }
    b
}
impl Sound {
    pub fn new(volume: u32) -> Sound {
        let ring: Vec<f32> = (0..7).flat_map(|k| (0..4).map(move |i| k as f32 * 0.46 + i as f32 * 0.045)).collect();
        Sound { wav: [wav(&[0.0], volume), wav(&[0.0, 0.05, 0.085, 0.14], volume), wav(&ring, volume)], volume, awake: OnceCell::new() }
    }
    /// Il suono riparte dalla memoria del programma: prima di cambiarla lo si ferma.
    pub fn set(&mut self, volume: u32) { if volume != self.volume { self.stop(); *self = Sound::new(volume) } }
    pub fn play(&self, i: usize) { if self.volume > 0 { unsafe { let _ = PlaySoundW(PCWSTR(self.wav[i].as_ptr() as _), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); } } }
    /// Un giro al secondo: tiene sveglia l'uscita audio finché `on`. Aprirla può richiedere tempo: lo fa un altro thread.
    pub fn keep(&self, on: bool) {
        let on = on && self.volume > 0;
        if !on && self.awake.get().is_none() { return }
        let _ = self.awake.get_or_init(|| {
            let (tx, rx) = channel();
            let _ = std::thread::Builder::new().name("audio".into()).stack_size(128 * 1024).spawn(move || {
                let mut a: Option<Awake> = None;
                while let Ok(on) = rx.recv() {
                    if !on || a.as_mut().is_some_and(|a| !a.runs()) { a = None }
                    if on && a.is_none() { a = Awake::new() }
                }
            });
            tx
        }).send(on);
    }
    fn stop(&self) { unsafe { let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0)); } }
}
impl Drop for Sound { fn drop(&mut self) { self.stop() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn volume_e_durata() {
        let peak = |w: &[u8]| w[44..].chunks_exact(2).map(|b| (i16::from_le_bytes([b[0], b[1]]) as i32).abs()).max().unwrap();
        let (hi, lo) = (wav(&[0.0], 100), wav(&[0.0], 30));
        assert!((22_000..23_500).contains(&peak(&hi)) && peak(&lo) > 1000 && peak(&lo) < peak(&hi) / 4, "{} {}", peak(&hi), peak(&lo));
        assert_eq!(peak(&wav(&[0.0], 0)), 0);
        assert_eq!(hi.len() as u32 - 8, u32::from_le_bytes(hi[4..8].try_into().unwrap()));
        assert!(hi.len() < 10_000);
    }
}
