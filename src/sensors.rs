//! Cosa si misura, una volta al secondo. Da dove arriva ogni valore lo sa `sys::sensors`; la libreria del driver NVIDIA è la stessa dappertutto.
pub use crate::sys::sensors::Sensors;
use crate::sys::Time;
use std::ffi::{c_void, CStr};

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
    pub time: Time,
    /// Ora mostrata prima e quanto manca alla fine del ribaltamento delle palette: 1 appena iniziato, 0 ferme.
    pub old: Time, pub flip: f32,
    /// Timer: cifre al posto dell'ora (nuove e precedenti). `ring` mentre scade: colori invertiti.
    pub digits: Option<[[u8; 6]; 2]>, pub ring: bool,
    /// Brano in corso su Spotify.
    pub song: Option<crate::music::Song>,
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
pub struct Nvml {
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
    /// `find` cerca una funzione nella libreria del driver. Restituisce anche il nome della scheda.
    pub fn new(find: impl Fn(&CStr) -> Option<*const c_void>) -> Option<(Nvml, String)> {
        unsafe {
            macro_rules! f { ($n:literal) => { std::mem::transmute(find($n)?) } }
            let init: unsafe extern "C" fn() -> i32 = f!(c"nvmlInit_v2");
            let by_index: unsafe extern "C" fn(u32, *mut Dev) -> i32 = f!(c"nvmlDeviceGetHandleByIndex_v2");
            let name: unsafe extern "C" fn(Dev, *mut u8, u32) -> i32 = f!(c"nvmlDeviceGetName");
            if init() != 0 { return None }
            let mut dev = std::ptr::null_mut();
            if by_index(0, &mut dev) != 0 { return None }
            let mut b = [0u8; 96];
            name(dev, b.as_mut_ptr(), 96);
            let n = String::from_utf8_lossy(&b[..b.iter().position(|x| *x == 0).unwrap_or(0)]).replace("NVIDIA ", "").replace("GeForce ", "");
            Some((Nvml {
                dev, util: f!(c"nvmlDeviceGetUtilizationRates"), temp: f!(c"nvmlDeviceGetTemperature"), power: f!(c"nvmlDeviceGetPowerUsage"),
                clock: f!(c"nvmlDeviceGetClockInfo"), mem: f!(c"nvmlDeviceGetMemoryInfo"),
                mem2: find(c"nvmlDeviceGetMemoryInfo_v2").map(|f| std::mem::transmute(f)),
            }, n))
        }
    }
    pub fn read(&self, d: &mut Data) {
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

/// Solo la parte del nome che distingue una CPU dall'altra.
pub fn short_cpu(s: &str) -> String {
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
    #[test]
    fn sensori_di_questo_pc() {
        let mut s = Sensors::new(false);
        s.read();
        std::thread::sleep(std::time::Duration::from_millis(600));
        let d = s.read();
        println!("{d:?}");
        assert!(d.cpu_u.is_some() && d.ram.unwrap() < d.ram_tot.unwrap() && d.cpu_ghz.is_none_or(|x| x < 7.0));
    }
}
