//! Uscita audio di Windows.
use windows::core::{PCWSTR, PSTR};
use windows::Win32::Media::{Audio::*, MMTIME, TIME_BYTES};
use crate::sound::RATE;

/// Suona un WAV che resta in memoria; uno nuovo ferma quello di prima.
pub fn play(wav: &[u8]) { unsafe { let _ = PlaySoundW(PCWSTR(wav.as_ptr() as _), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); } }
pub fn stop() { unsafe { let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0)); } }

/// Cuffie Bluetooth e monitor si addormentano tra un colpetto e l'altro, e al risveglio si mangiano quelli dopo.
/// Un secondo di fruscio al limite dello zero, ripetuto da Windows senza fine, li tiene svegli e non si sente.
pub struct Awake { h: HWAVEOUT, head: Box<WAVEHDR>, _hiss: Vec<i16>, at: u32 }
impl Awake {
    pub fn new() -> Option<Awake> {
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
    pub fn runs(&mut self) -> bool {
        let mut t = MMTIME { wType: TIME_BYTES, ..Default::default() };
        let ok = unsafe { waveOutGetPosition(self.h, &mut t, size_of::<MMTIME>() as u32) } == 0;
        let at = unsafe { t.u.cb };
        ok && std::mem::replace(&mut self.at, at) != at
    }
}
const HEAD: u32 = size_of::<WAVEHDR>() as u32;
impl Drop for Awake { fn drop(&mut self) { unsafe { waveOutReset(self.h); waveOutUnprepareHeader(self.h, &mut *self.head, HEAD); waveOutClose(self.h); } } }

