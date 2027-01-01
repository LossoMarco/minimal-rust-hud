//! Sensori di Windows, letti una volta al secondo.
//! GPU: NVML (libreria del driver NVIDIA) oppure, per le altre marche, Windows (`gpu.rs`). CPU: contatori di Windows; temperatura e watt dal driver PawnIO, se installato.
use super::gpu::Kmt;
use crate::sensors::{short_cpu, Data, Nvml};
use std::ffi::{c_void, CStr};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::{LibraryLoader::*, Performance::*, SystemInformation::*, IO::DeviceIoControl};
use windows::Win32::System::Threading::GetSystemTimes;

/// Cerca le funzioni nella libreria del driver NVIDIA.
fn nvml() -> Option<impl Fn(&CStr) -> Option<*const c_void>> {
    let h = unsafe { LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()? };
    Some(move |n: &CStr| unsafe { GetProcAddress(h, PCSTR(n.as_ptr() as _)) }.map(|f| f as *const c_void))
}

// ---------- CPU AMD via PawnIO ----------
struct Pawn { h: HANDLE, unit: f64, last: Option<(u32, i64)>, freq: f64 }
const RSMB: FIRMWARE_TABLE_PROVIDER = FIRMWARE_TABLE_PROVIDER(u32::from_be_bytes(*b"RSMB"));
const PIO: u32 = 41394 << 16;
impl Pawn {
    fn new() -> Option<Pawn> {
        static MODULE: &[u8] = include_bytes!("../../assets/AMDFamily17.bin");
        unsafe {
            let h = CreateFileW(w!(r"\\?\GLOBALROOT\Device\PawnIO"), (GENERIC_READ | GENERIC_WRITE).0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None).ok()?;
            if DeviceIoControl(h, PIO | 0x821 << 2, Some(MODULE.as_ptr() as _), MODULE.len() as u32, None, 0, None, None).is_err() { let _ = CloseHandle(h); return None }
            let mut f = 0;
            let _ = QueryPerformanceFrequency(&mut f);
            let mut p = Pawn { h, unit: 0.0, last: None, freq: f as f64 };
            if let Some(v) = p.call(b"ioctl_read_msr", 0xC0010299) { p.unit = 0.5f64.powi((v >> 8 & 0x1F) as i32) }
            Some(p)
        }
    }
    fn call(&self, name: &[u8], arg: u64) -> Option<u64> {
        let (mut i, mut o, mut n) = ([0u8; 40], [0u8; 8], 0u32);
        i[..name.len()].copy_from_slice(name);
        i[32..].copy_from_slice(&arg.to_le_bytes());
        unsafe { DeviceIoControl(self.h, PIO | 0x841 << 2, Some(i.as_ptr() as _), 40, Some(o.as_mut_ptr() as _), 8, Some(&mut n), None).ok()? };
        (n == 8).then(|| u64::from_le_bytes(o))
    }
    fn read(&mut self, d: &mut Data) {
        d.cpu_t = self.call(b"ioctl_read_smn", 0x59800).and_then(|v| tctl(v as u32));
        let mut now = 0;
        unsafe { let _ = QueryPerformanceCounter(&mut now); }
        if let Some(e) = self.call(b"ioctl_read_msr", 0xC001029B).map(|v| v as u32) {
            if let Some((e0, t0)) = self.last { d.cpu_w = watts(e0, e, self.unit, (now - t0) as f64 / self.freq) }
            self.last = Some((e, now));
        }
    }
}
/// Registro termico Zen -> gradi: 1/8 di grado nei bit 31..21, con scala spostata di 49 °C quando segnalato.
fn tctl(v: u32) -> Option<f32> {
    let shifted = v & 1 << 19 != 0 || v & 3 << 16 == 3 << 16;
    let t = (v >> 21) as f32 * 0.125 - if shifted { 49.0 } else { 0.0 };
    (t > 0.0 && t < 125.0).then_some(t)
}
fn watts(e0: u32, e1: u32, unit: f64, secs: f64) -> Option<f32> {
    let w = e1.wrapping_sub(e0) as f64 * unit / secs;
    (secs > 0.05 && w > 0.0 && w < 1000.0).then_some(w as f32)
}

// ---------- Contatori di Windows ----------
struct Pdh { q: PDH_HQUERY, base: PDH_HCOUNTER, perf: PDH_HCOUNTER }
impl Pdh {
    fn new() -> Option<Pdh> {
        unsafe {
            let (mut q, mut base, mut perf) = Default::default();
            if PdhOpenQueryW(None, 0, &mut q) != 0 { return None }
            let ok = PdhAddEnglishCounterW(q, w!(r"\Processor Information(_Total)\Processor Frequency"), 0, &mut base) == 0
                && PdhAddEnglishCounterW(q, w!(r"\Processor Information(_Total)\% Processor Performance"), 0, &mut perf) == 0;
            PdhCollectQueryData(q);
            ok.then_some(Pdh { q, base, perf })
        }
    }
    /// Frequenza reale: 0x8000 = PDH_FMT_NOCAP100, il turbo supera il 100%.
    fn ghz(&self) -> Option<f32> {
        unsafe {
            if PdhCollectQueryData(self.q) != 0 { return None }
            let get = |c| {
                let mut v = PDH_FMT_COUNTERVALUE::default();
                (PdhGetFormattedCounterValue(c, PDH_FMT(PDH_FMT_DOUBLE.0 | 0x8000), None, &mut v) == 0 && v.CStatus <= 1).then(|| v.Anonymous.doubleValue)
            };
            Some((get(self.base)? * get(self.perf)? / 100_000.0) as f32).filter(|x| *x > 0.1)
        }
    }
}

pub struct Sensors { nv: Option<Nvml>, kmt: Option<Kmt>, pawn: Option<Pawn>, pdh: Option<Pdh>, cpu: Option<(u64, u64)>, names: (String, String), ram_mhz: Option<f32>, admin: bool }

impl Sensors {
    pub fn new(admin: bool) -> Sensors {
        let (nv, gpu) = match nvml().and_then(Nvml::new) { Some((n, s)) => (Some(n), s), None => (None, "GPU".into()) };
        let kmt = if nv.is_none() { Kmt::new() } else { None };
        let gpu = kmt.as_ref().map_or(gpu, |k| k.name.clone());
        Sensors { nv, kmt, pawn: if admin { Pawn::new() } else { None }, pdh: Pdh::new(), cpu: None, names: (gpu, cpu_name()), ram_mhz: ram_mhz(), admin }
    }
    pub fn admin(&self) -> bool { self.admin }
    /// Con il driver PawnIO si leggerebbero anche temperatura e watt della CPU.
    pub fn wants_driver(&self) -> bool { self.admin && self.pawn.is_none() && self.names.1.starts_with("Ryzen") }
    /// Il driver può essere installato a HUD aperta: si riprova senza riavviare.
    pub fn retry_driver(&mut self) { if self.admin && self.pawn.is_none() { self.pawn = Pawn::new() } }
    pub fn read(&mut self) -> Data {
        let mut d = Data { gpu_name: self.names.0.clone(), cpu_name: self.names.1.clone(), ram_mhz: self.ram_mhz, time: unsafe { GetLocalTime() }, ..Default::default() };
        if let Some(n) = &self.nv { n.read(&mut d) }
        else if !self.kmt.as_mut().is_some_and(|k| k.read(&mut d)) { self.kmt = Kmt::new() }
        if let Some(p) = &mut self.pawn { p.read(&mut d) }
        if let Some(p) = &self.pdh { d.cpu_ghz = p.ghz() }
        unsafe {
            let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
            if GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)).is_ok() {
                let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
                let (idle, tot) = (n(i), n(k) + n(u));
                if let Some((i0, t0)) = self.cpu { if tot > t0 { d.cpu_u = Some((100.0 - (idle - i0) as f32 / (tot - t0) as f32 * 100.0).clamp(0.0, 100.0)) } }
                self.cpu = Some((idle, tot));
            }
            let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
            if GlobalMemoryStatusEx(&mut m).is_ok() {
                const GB: f32 = 1073741824.0;
                d.ram = Some((m.ullTotalPhys - m.ullAvailPhys) as f32 / GB);
                d.ram_tot = Some(m.ullTotalPhys as f32 / GB);
            }
        }
        d
    }
}

/// Tabella hardware scritta dal BIOS (SMBIOS): la stessa fonte di Gestione attività.
fn ram_mhz() -> Option<f32> {
    unsafe {
        let n = GetSystemFirmwareTable(RSMB, 0, None);
        let mut b = vec![0u8; n as usize];
        let n = GetSystemFirmwareTable(RSMB, 0, Some(&mut b)) as usize;
        ram_speed(b.get(8..n.min(b.len()))?)
    }
}
/// Velocità configurata dei moduli (tipo 17), quella del più lento. È in milioni di trasferimenti al secondo, il numero che tutti chiamano MHz.
/// Conta quella vera e non la massima del modulo: senza XMP o EXPO sono diverse.
fn ram_speed(mut t: &[u8]) -> Option<f32> {
    let mut min = None;
    while let [kind, len, ..] = *t {
        let (len, word) = (len as usize, |i: usize| u16::from_le_bytes([t[i], t[i + 1]]) as u32);
        if len < 4 || len > t.len() || kind == 127 { break }
        // Uno slot vuoto ha misura zero.
        if kind == 17 && len >= 0x22 && word(0x0C) != 0 {
            let v = match word(0x20) { 0xFFFF if len >= 0x5C => word(0x58) | (word(0x5A) & 0x7FFF) << 16, v => v };
            if (100..0xFFFF).contains(&v) { min = Some(min.map_or(v, |m: u32| m.min(v))) }
        }
        // Dopo ogni voce ci sono i suoi testi, chiusi da due zeri.
        let end = t[len..].windows(2).position(|w| w == [0, 0])?;
        t = &t[len + end + 2..];
    }
    min.map(|v| v as f32)
}
fn cpu_name() -> String {
    use std::arch::x86_64::__cpuid;
    let mut b = Vec::new();
    #[allow(unused_unsafe)]
    for l in 0x80000002u32..=0x80000004 { let r = unsafe { __cpuid(l) }; for x in [r.eax, r.ebx, r.ecx, r.edx] { b.extend(x.to_le_bytes()) } }
    short_cpu(&String::from_utf8_lossy(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Moduli con velocità diverse, slot vuoto, campo lungo, tabella tagliata.
    #[test]
    fn velocita_ram() {
        let module = |size: u16, set: u16, long: u32| { let mut v = vec![0u8; 0x5C]; (v[0], v[1]) = (17, 0x5C); v[0x0C..0x0E].copy_from_slice(&size.to_le_bytes()); v[0x15..0x17].copy_from_slice(&7200u16.to_le_bytes()); v[0x20..0x22].copy_from_slice(&set.to_le_bytes()); v[0x58..0x5C].copy_from_slice(&long.to_le_bytes()); v.extend(b"DIMM 1\0Micron\0\0"); v };
        let bios = [0u8, 6, 1, 0, 9, 9, 0, 0];
        let all = [&bios[..], &module(0, 4800, 0), &module(16384, 6400, 0), &module(16384, 6000, 0), &[127, 4, 0, 0, 0, 0]].concat();
        assert_eq!(ram_speed(&all), Some(6000.0));
        assert_eq!(ram_speed(&module(16384, 0xFFFF, 70_000)), None);
        assert_eq!(ram_speed(&module(16384, 0xFFFF, 12_800)), Some(12_800.0));
        assert_eq!((ram_speed(&module(16384, 0, 0)), ram_speed(&[]), ram_speed(&[17, 92, 0]), ram_speed(&[1, 0, 0, 0])), (None, None, None, None));
        for n in 0..all.len() { ram_speed(&all[..n]); }
    }
    #[test]
    fn temperatura_zen() {
        assert_eq!(tctl(71 * 8 << 21), Some(71.0));
        assert_eq!(tctl((71 + 49) * 8 << 21 | 1 << 19), Some(71.0));
        assert_eq!(tctl((71 + 49) * 8 << 21 | 3 << 16), Some(71.0));
        assert_eq!(tctl(0), None);
    }
    #[test]
    fn potenza_anche_a_contatore_azzerato() {
        let unit = 0.5f64.powi(16);
        let j = (62.0 / unit) as u32;
        assert!((watts(1000, 1000 + j, unit, 1.0).unwrap() - 62.0).abs() < 0.1);
        assert!((watts(u32::MAX - 10, j.wrapping_sub(11), unit, 1.0).unwrap() - 62.0).abs() < 0.1);
    }
}
