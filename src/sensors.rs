//! Lettura dei sensori, una volta al secondo.
//! GPU: NVML (libreria del driver NVIDIA) oppure, per le altre marche, Windows (`gpu.rs`). CPU: contatori di Windows; temperatura e watt dal driver PawnIO, se installato.
use crate::gpu::Kmt;
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::{LibraryLoader::*, Performance::*, SystemInformation::*, Threading::*, IO::DeviceIoControl};

#[derive(Clone, Default, Debug)]
pub struct Data {
    pub fps: Option<f32>, pub low: Option<f32>,
    pub gpu_name: String, pub gpu_u: Option<f32>, pub gpu_t: Option<f32>, pub gpu_w: Option<f32>, pub gpu_mhz: Option<f32>,
    pub vram: Option<f32>, pub vram_tot: Option<f32>,
    pub cpu_name: String, pub cpu_u: Option<f32>, pub cpu_t: Option<f32>, pub cpu_w: Option<f32>, pub cpu_ghz: Option<f32>,
    pub ram: Option<f32>, pub ram_tot: Option<f32>,
    /// Velocità a cui lavora la RAM: la decide il BIOS e non cambia mentre il PC è acceso.
    pub ram_mhz: Option<f32>,
    /// Ping in ms e percentuale di pacchetti persi, solo se il gioco è online.
    pub ping: Option<f32>, pub loss: Option<f32>,
    /// Minimo e massimo nel tempo della media, nell'ordine di `config::METRIC_KEYS`.
    pub mm: [Option<(f32, f32)>; 8],
    /// Ora locale.
    pub time: SYSTEMTIME,
    /// Ora mostrata prima e quanto manca alla fine del ribaltamento delle palette: 1 appena iniziato, 0 ferme.
    pub old: SYSTEMTIME, pub flip: f32,
    /// Timer: cifre al posto dell'ora (nuove e precedenti). `ring` mentre scade: colori invertiti.
    pub digits: Option<[[u8; 6]; 2]>, pub ring: bool,
    /// Avviso da mostrare adesso, nell'ordine di `config::ALERTS`.
    pub alert: Option<usize>,
}
impl Data {
    pub fn watt(&self) -> Option<f32> {
        match (self.gpu_w, self.cpu_w) { (None, None) => None, (a, b) => Some(a.unwrap_or(0.0) + b.unwrap_or(0.0)) }
    }
}

// ---------- NVIDIA ----------
type Dev = *mut c_void;
struct Nvml {
    dev: Dev,
    util: unsafe extern "C" fn(Dev, *mut [u32; 2]) -> i32,
    temp: unsafe extern "C" fn(Dev, u32, *mut u32) -> i32,
    power: unsafe extern "C" fn(Dev, *mut u32) -> i32,
    clock: unsafe extern "C" fn(Dev, u32, *mut u32) -> i32,
    mem: unsafe extern "C" fn(Dev, *mut [u64; 3]) -> i32,
    /// Versione, totale, riservata, libera, usata. Manca nei driver più vecchi.
    mem2: Option<unsafe extern "C" fn(Dev, *mut [u64; 5]) -> i32>,
}
impl Nvml {
    fn new() -> Option<(Nvml, String)> {
        unsafe {
            let h = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            macro_rules! f { ($n:literal) => { std::mem::transmute(GetProcAddress(h, s!($n))?) } }
            let init: unsafe extern "C" fn() -> i32 = f!("nvmlInit_v2");
            let by_index: unsafe extern "C" fn(u32, *mut Dev) -> i32 = f!("nvmlDeviceGetHandleByIndex_v2");
            let name: unsafe extern "C" fn(Dev, *mut u8, u32) -> i32 = f!("nvmlDeviceGetName");
            if init() != 0 { return None }
            let mut dev = std::ptr::null_mut();
            if by_index(0, &mut dev) != 0 { return None }
            let mut b = [0u8; 96];
            name(dev, b.as_mut_ptr(), 96);
            let n = String::from_utf8_lossy(&b[..b.iter().position(|x| *x == 0).unwrap_or(0)]).replace("NVIDIA ", "").replace("GeForce ", "");
            Some((Nvml {
                dev, util: f!("nvmlDeviceGetUtilizationRates"), temp: f!("nvmlDeviceGetTemperature"), power: f!("nvmlDeviceGetPowerUsage"),
                clock: f!("nvmlDeviceGetClockInfo"), mem: f!("nvmlDeviceGetMemoryInfo"),
                mem2: GetProcAddress(h, s!("nvmlDeviceGetMemoryInfo_v2")).map(|f| std::mem::transmute(f)),
            }, n))
        }
    }
    fn read(&self, d: &mut Data) {
        const GB: f32 = 1073741824.0;
        unsafe {
            let (mut u, mut m, mut x) = ([0u32; 2], [0u64; 3], 0u32);
            d.gpu_u = ((self.util)(self.dev, &mut u) == 0).then(|| u[0] as f32);
            d.gpu_t = ((self.temp)(self.dev, 0, &mut x) == 0).then_some(x as f32);
            d.gpu_w = ((self.power)(self.dev, &mut x) == 0).then(|| x as f32 / 1000.0);
            d.gpu_mhz = ((self.clock)(self.dev, 0, &mut x) == 0).then(|| x as f32);
            // La prima lettura conta come usata anche la memoria che il driver riserva per sé; la seconda no, come nvidia-smi.
            let mut m2 = [2 << 24 | size_of::<[u64; 5]>() as u64, 0, 0, 0, 0];
            if self.mem2.is_some_and(|f| f(self.dev, &mut m2) == 0) { d.vram_tot = Some(m2[1] as f32 / GB); d.vram = Some(m2[4] as f32 / GB) }
            else if (self.mem)(self.dev, &mut m) == 0 { d.vram_tot = Some(m[0] as f32 / GB); d.vram = Some(m[2] as f32 / GB) }
        }
    }
}

// ---------- CPU AMD via PawnIO ----------
struct Pawn { h: HANDLE, unit: f64, last: Option<(u32, i64)>, freq: f64 }
const RSMB: FIRMWARE_TABLE_PROVIDER = FIRMWARE_TABLE_PROVIDER(u32::from_be_bytes(*b"RSMB"));
const PIO: u32 = 41394 << 16;
impl Pawn {
    fn new() -> Option<Pawn> {
        static MODULE: &[u8] = include_bytes!("../assets/AMDFamily17.bin");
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

pub struct Sensors { nv: Option<Nvml>, kmt: Option<Kmt>, pawn: Option<Pawn>, pdh: Option<Pdh>, cpu: Option<(u64, u64)>, names: (String, String), ram_mhz: Option<f32>, pub admin: bool }

impl Sensors {
    pub fn new(admin: bool) -> Sensors {
        let (nv, gpu) = match Nvml::new() { Some((n, s)) => (Some(n), s), None => (None, "GPU".into()) };
        let kmt = if nv.is_none() { Kmt::new() } else { None };
        let gpu = kmt.as_ref().map_or(gpu, |k| k.name.clone());
        Sensors { nv, kmt, pawn: if admin { Pawn::new() } else { None }, pdh: Pdh::new(), cpu: None, names: (gpu, cpu_name()), ram_mhz: ram_mhz(), admin }
    }
    pub fn has_cpu_temp(&self) -> bool { self.pawn.is_some() }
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
fn short_cpu(s: &str) -> String {
    let s = s.trim_matches(['\0', ' ']);
    let s = s.split(" w/").next().unwrap_or(s);
    s.split_whitespace().filter(|w| !matches!(*w, "AMD" | "Processor" | "Intel(R)" | "CPU") && !w.ends_with("-Core")).collect::<Vec<_>>().join(" ").replace("Core(TM)", "Core")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nomi_cpu() {
        assert_eq!(short_cpu("AMD Ryzen 7 7800X3D 8-Core Processor            \0"), "Ryzen 7 7800X3D");
        assert_eq!(short_cpu("AMD Ryzen AI 7 PRO 350 w/ Radeon 860M"), "Ryzen AI 7 PRO 350");
    }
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
    #[test]
    fn sensori_di_questo_pc() {
        let mut s = Sensors::new(false);
        s.read();
        std::thread::sleep(std::time::Duration::from_millis(600));
        let d = s.read();
        println!("{d:?}");
        assert!(d.cpu_u.is_some() && d.ram.unwrap() < d.ram_tot.unwrap() && d.cpu_ghz.unwrap() < 7.0);
    }
}
