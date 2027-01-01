//! Sensori di Linux, letti una volta al secondo dai file che il kernel tiene in `/proc` e `/sys`: nessun permesso speciale.
//! GPU: NVML (libreria del driver NVIDIA), oppure i file del driver AMD o Intel. I watt della CPU si leggono solo se il sistema lo permette.
use crate::sensors::{short_cpu, Data, Nvml};
use std::{ffi::{c_void, CStr}, fs, path::{Path, PathBuf}, time::Instant};

const GB: f32 = 1073741824.0;
fn text(p: &Path) -> Option<String> { fs::read_to_string(p).ok().map(|s| s.trim().to_string()) }
fn num(p: &Path) -> Option<f64> { text(p)?.parse().ok() }
fn list(p: impl AsRef<Path>) -> Vec<PathBuf> { let mut v: Vec<_> = fs::read_dir(p).into_iter().flatten().flatten().map(|f| f.path()).collect(); v.sort(); v }
fn name(p: &Path) -> String { p.file_name().unwrap_or_default().to_string_lossy().into_owned() }

/// Cerca le funzioni nella libreria del driver NVIDIA.
fn nvml() -> Option<impl Fn(&CStr) -> Option<*const c_void>> {
    let h = unsafe { libc::dlopen(c"libnvidia-ml.so.1".as_ptr(), libc::RTLD_NOW) };
    (!h.is_null()).then_some(move |n: &CStr| { let f = unsafe { libc::dlsym(h, n.as_ptr()) }; (!f.is_null()).then_some(f as *const c_void) })
}

/// Scheda AMD o Intel: cartella del dispositivo e dei suoi sensori.
struct Card { dev: PathBuf, hw: Option<PathBuf>, name: String, last: Option<(f64, Instant)> }
impl Card {
    /// Tra più schede si sceglie quella con più memoria propria.
    fn new() -> Option<Card> {
        list("/sys/class/drm").into_iter().filter(|p| { let n = name(p); n.starts_with("card") && !n.contains('-') }).map(|p| p.join("device")).filter(|d| matches!(text(&d.join("vendor")).as_deref(), Some("0x1002" | "0x8086")))
            .max_by_key(|d| num(&d.join("mem_info_vram_total")).unwrap_or(0.0) as u64)
            .map(|dev| Card { hw: list(dev.join("hwmon")).into_iter().next(), name: card_name(&dev), dev, last: None })
    }
    fn read(&mut self, d: &mut Data) {
        d.gpu_u = num(&self.dev.join("gpu_busy_percent")).map(|v| v as f32);
        if let (Some(u), Some(t)) = (num(&self.dev.join("mem_info_vram_used")), num(&self.dev.join("mem_info_vram_total"))) { (d.vram, d.vram_tot) = (Some(u as f32 / GB), Some(t as f32 / GB)) }
        let gt = self.dev.parent().map(|p| p.join("gt_act_freq_mhz"));
        d.gpu_mhz = gt.and_then(|p| num(&p)).map(|v| v as f32).filter(|v| *v > 0.0);
        let Some(h) = &self.hw else { return };
        let get = |f: &str| num(&h.join(f));
        d.gpu_t = get("temp1_input").map(|v| v as f32 / 1000.0);
        d.gpu_w = get("power1_average").or_else(|| get("power1_input")).map(|v| v as f32 / 1e6);
        if let Some(f) = get("freq1_input") { d.gpu_mhz = Some((f / 1e6) as f32) }
        // Le schede Intel contano l'energia consumata, in milionesimi di joule.
        if d.gpu_w.is_none() { if let Some(e) = get("energy1_input") { d.gpu_w = power(&mut self.last, e) } }
    }
}
/// Watt da un contatore di energia in milionesimi di joule.
fn power(last: &mut Option<(f64, Instant)>, e: f64) -> Option<f32> {
    let now = Instant::now();
    let (e0, t0) = last.replace((e, now))?;
    let (w, s) = ((e - e0) / 1e6 / (now - t0).as_secs_f64(), (now - t0).as_secs_f64());
    (s > 0.05 && w > 0.0 && w < 2000.0).then_some(w as f32)
}
/// Nome della scheda dagli elenchi che i sistemi tengono già: prima quello di AMD, più preciso, poi quello di tutti i dispositivi.
fn card_name(dev: &Path) -> String {
    let id = |f: &str| text(&dev.join(f)).map(|s| s.trim_start_matches("0x").to_lowercase()).unwrap_or_default();
    let (v, d, r) = (id("vendor"), id("device"), id("revision"));
    let amd = || fs::read_to_string("/usr/share/libdrm/amdgpu.ids").ok().and_then(|s| amd_name(&s, &d, &r));
    let pci = || ["/usr/share/misc/pci.ids", "/usr/share/hwdata/pci.ids"].iter().find_map(|p| pci_name(&String::from_utf8_lossy(&fs::read(p).ok()?), &v, &d));
    (if v == "1002" { amd() } else { None }).or_else(pci).map(|s| short_gpu(&s)).filter(|s| !s.is_empty()).unwrap_or_else(|| "GPU".into())
}
fn amd_name(s: &str, dev: &str, rev: &str) -> Option<String> {
    s.lines().filter_map(|l| { let mut p = l.split(',').map(str::trim); Some((p.next()?, p.next()?, p.next()?)) }).find(|x| x.0.eq_ignore_ascii_case(dev) && u32::from_str_radix(x.1, 16).ok() == u32::from_str_radix(rev, 16).ok()).map(|x| x.2.to_string())
}
/// Righe "1002  Produttore", poi "\t747e  Chip [Nome commerciale]".
fn pci_name(s: &str, vendor: &str, dev: &str) -> Option<String> {
    let mut l = s.lines().skip_while(|l| !l.starts_with(vendor)).skip(1).take_while(|l| l.starts_with(['\t', '#']));
    let n = l.find_map(|l| l.strip_prefix('\t')?.strip_prefix(dev))?.trim();
    Some(n.split_once('[').and_then(|x| x.1.split_once(']')).map_or(n, |x| x.0).split(" / ").next()?.to_string())
}
fn short_gpu(s: &str) -> String {
    s.replace("(TM)", "").replace("(R)", "").split_whitespace().filter(|w| !matches!(*w, "AMD" | "Intel" | "NVIDIA" | "GeForce" | "Graphics")).collect::<Vec<_>>().join(" ")
}

/// Temperatura della CPU: quale sensore la dà dipende dal driver.
fn cpu_heat() -> Option<PathBuf> {
    let all = list("/sys/class/hwmon");
    ["k10temp", "zenpower", "coretemp", "cpu_thermal"].iter().find_map(|n| all.iter().find(|h| text(&h.join("name")).as_deref() == Some(n))).map(|h| h.join("temp1_input")).filter(|p| p.exists())
}
/// Velocità della RAM: la legge dal BIOS il gestore dei dispositivi, all'avvio, e la lascia in un file che possono leggere tutti.
fn ram_speed(s: &str) -> Option<f32> {
    s.lines().filter_map(|l| l.strip_prefix("E:MEMORY_DEVICE_")?.split_once("_CONFIGURED_SPEED_MTS=")?.1.parse::<u32>().ok()).filter(|v| *v >= 100).min().map(|v| v as f32)
}
/// Tempo fermo e tempo totale di tutti i core.
fn times(s: &str) -> Option<(u64, u64)> {
    let v: Vec<u64> = s.lines().next()?.strip_prefix("cpu ")?.split_whitespace().take(8).filter_map(|x| x.parse().ok()).collect();
    (v.len() >= 5).then(|| (v[3] + v[4], v.iter().sum()))
}
fn memory(s: &str) -> Option<(f32, f32)> {
    let get = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(':')?.split_whitespace().next()?.parse::<f64>().ok()).map(|v| (v / 1048576.0) as f32);
    let (all, free) = (get("MemTotal")?, get("MemAvailable")?);
    Some((all - free, all))
}

pub struct Sensors { nv: Option<Nvml>, card: Option<Card>, heat: Option<PathBuf>, rapl: Option<PathBuf>, clocks: Vec<PathBuf>, cpu: Option<(u64, u64)>, joule: Option<(f64, Instant)>, names: (String, String), ram_mhz: Option<f32> }
impl Sensors {
    pub fn new(_: bool) -> Sensors {
        let (nv, gpu) = match nvml().and_then(Nvml::new) { Some((n, s)) => (Some(n), s), None => (None, "GPU".into()) };
        let card = if nv.is_none() { Card::new() } else { None };
        let gpu = card.as_ref().map_or(gpu, |c| c.name.clone());
        let info = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let cpu = info.lines().find_map(|l| l.strip_prefix("model name")?.split_once(':')).map_or("CPU".into(), |x| short_cpu(x.1));
        let clocks = list("/sys/devices/system/cpu").into_iter().map(|p| p.join("cpufreq/scaling_cur_freq")).filter(|p| p.exists()).collect();
        let rapl = Some(PathBuf::from("/sys/class/powercap/intel-rapl:0/energy_uj")).filter(|p| num(p).is_some());
        Sensors { nv, card, heat: cpu_heat(), rapl, clocks, cpu: None, joule: None, names: (gpu, cpu), ram_mhz: fs::read_to_string("/run/udev/data/+dmi:id").ok().and_then(|s| ram_speed(&s)) }
    }
    /// Qui non servono né permessi né driver in più.
    pub fn wants_driver(&self) -> bool { false }
    pub fn retry_driver(&mut self) {}
    pub fn read(&mut self) -> Data {
        let mut d = Data { gpu_name: self.names.0.clone(), cpu_name: self.names.1.clone(), ram_mhz: self.ram_mhz, time: super::now(), ..Default::default() };
        if let Some(n) = &self.nv { n.read(&mut d) } else if let Some(c) = &mut self.card { c.read(&mut d) }
        if let Some((idle, all)) = fs::read_to_string("/proc/stat").ok().and_then(|s| times(&s)) {
            if let Some((i0, a0)) = self.cpu { if all > a0 { d.cpu_u = Some((100.0 - idle.saturating_sub(i0) as f32 / (all - a0) as f32 * 100.0).clamp(0.0, 100.0)) } }
            self.cpu = Some((idle, all));
        }
        if let Some((used, all)) = fs::read_to_string("/proc/meminfo").ok().and_then(|s| memory(&s)) { (d.ram, d.ram_tot) = (Some(used), Some(all)) }
        d.cpu_t = self.heat.as_ref().and_then(|p| num(p)).map(|v| v as f32 / 1000.0).filter(|t| (1.0..130.0).contains(t));
        d.cpu_w = self.rapl.as_ref().and_then(|p| num(p)).and_then(|e| power(&mut self.joule, e));
        // I core fermi rallentano da soli: conta il più veloce, quello che sta lavorando. I file sono in migliaia di hertz.
        d.cpu_ghz = self.clocks.iter().filter_map(|p| num(p)).reduce(f64::max).map(|v| (v / 1e6) as f32).filter(|v| *v > 0.1);
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nomi_delle_schede() {
        let pci = "# elenco\n1001  Altri\n\t747e  Sbagliata\n1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\t1900  Phoenix3\n\t747e  Navi 32 [Radeon RX 7700 XT / 7800 XT]\n\t\t1002 0b36  Variante\n8086  Intel Corporation\n\t56a0  DG2 [Arc A770]\n";
        assert_eq!((pci_name(pci, "1002", "747e").as_deref(), pci_name(pci, "8086", "56a0").as_deref(), pci_name(pci, "1002", "1900").as_deref(), pci_name(pci, "1002", "56a0")), (Some("Radeon RX 7700 XT"), Some("Arc A770"), Some("Phoenix3"), None));
        let amd = "# elenco\n1.0.0\n747E,\tC8,\tAMD Radeon RX 7800 XT\n747E,\tFF,\tAMD Radeon RX 7700 XT\n";
        assert_eq!((amd_name(amd, "747e", "c8").map(|s| short_gpu(&s)).as_deref(), amd_name(amd, "747e", "01")), (Some("Radeon RX 7800 XT"), None));
    }
    #[test]
    fn file_del_kernel() {
        assert_eq!(times("cpu  100 0 50 800 50 0 0 0 10 0\ncpu0 1 1 1 1 1\n"), Some((850, 1000)));
        assert_eq!((times("cpu  1 2"), times("")), (None, None));
        let (used, all) = memory("MemTotal:       32768000 kB\nMemFree:  100 kB\nMemAvailable:   16384000 kB\n").unwrap();
        assert_eq!((used, all), (15.625, 31.25));
        assert_eq!(ram_speed("E:MEMORY_DEVICE_0_SPEED_MTS=7200\nE:MEMORY_DEVICE_0_CONFIGURED_SPEED_MTS=6000\nE:MEMORY_DEVICE_2_CONFIGURED_SPEED_MTS=6400\n"), Some(6000.0));
        assert_eq!(ram_speed("E:MEMORY_DEVICE_0_CONFIGURED_SPEED_MTS=0\n"), None);
    }
    /// Una scheda AMD finta, con i file come li scrive il suo driver.
    #[test]
    fn scheda_amd() {
        let dev = std::env::temp_dir().join(format!("hud-amd-{}", std::process::id()));
        let hw = dev.join("hwmon/hwmon3");
        fs::create_dir_all(&hw).unwrap();
        for (f, v) in [("gpu_busy_percent", "97\n"), ("mem_info_vram_used", "8589934592\n"), ("mem_info_vram_total", "17163091968\n"), ("hwmon/hwmon3/temp1_input", "64000\n"), ("hwmon/hwmon3/power1_average", "221000000\n"), ("hwmon/hwmon3/freq1_input", "2438000000\n")] { fs::write(dev.join(f), v).unwrap() }
        let (mut c, mut d) = (Card { dev: dev.clone(), hw: Some(hw.clone()), name: String::new(), last: None }, Data::default());
        c.read(&mut d);
        assert_eq!((d.gpu_u, d.gpu_t, d.gpu_w, d.gpu_mhz, d.vram, d.vram_tot.map(f32::round)), (Some(97.0), Some(64.0), Some(221.0), Some(2438.0), Some(8.0), Some(16.0)));
        // Le schede più nuove danno solo la potenza del momento; senza file non c'è nessun valore.
        fs::rename(hw.join("power1_average"), hw.join("power1_input")).unwrap();
        fs::remove_file(dev.join("gpu_busy_percent")).unwrap();
        let mut d = Data::default();
        c.read(&mut d);
        assert_eq!((d.gpu_w, d.gpu_u), (Some(221.0), None));
        fs::remove_dir_all(&dev).unwrap();
        let mut last = None;
        assert!(power(&mut last, 1e6).is_none());
        std::thread::sleep(std::time::Duration::from_millis(100));
        let w = power(&mut last, 1e6 + 5e6).unwrap();
        assert!((40.0..=50.5).contains(&w), "{w}");
    }
}
