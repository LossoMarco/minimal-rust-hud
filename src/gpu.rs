//! GPU di qualsiasi marca attraverso Windows (la stessa fonte di Gestione attività): serve quando non c'è una NVIDIA.
//! I watt non ci sono: Windows li dà solo in percentuale del limite della scheda.
use crate::sensors::Data;
use std::{mem::zeroed, time::Instant};
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Foundation::LUID;

const GB: f32 = 1073741824.0;

pub struct Kmt { h: u32, luid: LUID, pub name: String, nodes: u32, segments: u32, total: u64, last: Option<(Instant, Vec<i64>)> }

fn info<T>(h: u32, kind: KMTQUERYADAPTERINFOTYPE, x: &mut T) -> bool {
    let mut q = D3DKMT_QUERYADAPTERINFO { hAdapter: h, Type: kind, pPrivateDriverData: x as *mut T as _, PrivateDriverDataSize: size_of::<T>() as u32 };
    unsafe { D3DKMTQueryAdapterInfo(&mut q).is_ok() }
}
fn close(h: u32) { unsafe { let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: h }); } }

impl Kmt {
    /// Sceglie la scheda con più memoria dedicata, saltando quelle simulate via software.
    pub fn new() -> Option<Kmt> {
        unsafe {
            let mut list: [D3DKMT_ADAPTERINFO; 16] = zeroed();
            let mut e = D3DKMT_ENUMADAPTERS2 { NumAdapters: 16, pAdapters: list.as_mut_ptr() };
            if D3DKMTEnumAdapters2(&mut e).is_err() { return None }
            let mut best: Option<Kmt> = None;
            for a in &list[..(e.NumAdapters as usize).min(16)] {
                let (mut kind, mut seg): (u32, D3DKMT_SEGMENTSIZEINFO) = (0, zeroed());
                // Bit 0: sa disegnare; bit 2: è un dispositivo software.
                let good = info(a.hAdapter, KMTQAITYPE_ADAPTERTYPE, &mut kind) && kind & 0b101 == 1 && info(a.hAdapter, KMTQAITYPE_GETSEGMENTSIZE, &mut seg);
                let mut k = Kmt { h: a.hAdapter, luid: a.AdapterLuid, name: "GPU".into(), nodes: 0, segments: 0, total: seg.DedicatedVideoMemorySize, last: None };
                if !good || best.as_ref().is_some_and(|b| b.total >= k.total) { continue }
                let Some(r) = k.stats(D3DKMT_QUERYSTATISTICS_ADAPTER, 0) else { continue };
                (k.nodes, k.segments) = (r.AdapterInformation.NodeCount.min(64), r.AdapterInformation.NbSegments.min(64));
                let mut reg: Box<D3DKMT_ADAPTERREGISTRYINFO> = Box::new(zeroed());
                if info(k.h, KMTQAITYPE_ADAPTERREGISTRYINFO, &mut *reg) {
                    let s = String::from_utf16_lossy(&reg.AdapterString);
                    let s = short_gpu(s.split('\0').next().unwrap_or(""));
                    if !s.is_empty() { k.name = s }
                }
                best = Some(k);
            }
            best
        }
    }
    fn stats(&self, kind: D3DKMT_QUERYSTATISTICS_TYPE, i: u32) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
        unsafe {
            let mut q: D3DKMT_QUERYSTATISTICS = zeroed();
            (q.Type, q.AdapterLuid) = (kind, self.luid);
            // Stessa posizione in memoria per il numero di motore e di segmento.
            q.Anonymous.QueryNode.NodeId = i;
            // Windows scrive il risultato nella struttura passata: serve un puntatore modificabile.
            D3DKMTQueryStatistics(&raw mut q).is_ok().then_some(q.QueryResult)
        }
    }
    /// `false` se la scheda non risponde più (driver aggiornato o riavviato): va riaperta.
    pub fn read(&mut self, d: &mut Data) -> bool {
        unsafe {
            let now = Instant::now();
            let mut run = Vec::with_capacity(self.nodes as usize);
            for i in 0..self.nodes {
                let Some(r) = self.stats(D3DKMT_QUERYSTATISTICS_NODE, i) else { return false };
                run.push(r.NodeInformation.GlobalInformation.RunningTime);
            }
            // Uso = il motore più impegnato, come in Gestione attività. I tempi sono in unità da 100 ns.
            if let Some((t, old)) = &self.last { d.gpu_u = busiest(old, &run, (now - *t).as_secs_f64()) }
            self.last = Some((now, run));
            let mut used = 0;
            for i in 0..self.segments {
                if let Some(r) = self.stats(D3DKMT_QUERYSTATISTICS_SEGMENT, i) { if r.SegmentInformation.Aperture == 0 { used += r.SegmentInformation.BytesResident } }
            }
            if self.total > 0 { d.vram = Some(used as f32 / GB); d.vram_tot = Some(self.total as f32 / GB) }
            let mut p: D3DKMT_ADAPTER_PERFDATA = zeroed();
            if info(self.h, KMTQAITYPE_ADAPTERPERFDATA, &mut p) { d.gpu_t = Some(p.Temperature as f32 / 10.0).filter(|t| (1.0..150.0).contains(t)) }
            let mut n: D3DKMT_NODE_PERFDATA = zeroed();
            if info(self.h, KMTQAITYPE_NODEPERFDATA, &mut n) { d.gpu_mhz = Some(n.Frequency as f32 / 1e6).filter(|m| (1.0..10_000.0).contains(m)) }
            true
        }
    }
}
impl Drop for Kmt { fn drop(&mut self) { close(self.h) } }

fn busiest(old: &[i64], new: &[i64], secs: f64) -> Option<f32> {
    if secs < 0.05 || old.len() != new.len() { return None }
    let m = old.iter().zip(new).map(|(a, b)| b - a).max()?;
    Some((m as f64 / 1e7 / secs * 100.0).clamp(0.0, 100.0) as f32)
}
fn short_gpu(s: &str) -> String {
    s.replace("(TM)", "").replace("(R)", "").split_whitespace().filter(|w| !matches!(*w, "AMD" | "NVIDIA" | "GeForce" | "Graphics")).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nomi_gpu() {
        assert_eq!(short_gpu("AMD Radeon(TM) 860M Graphics"), "Radeon 860M");
        assert_eq!(short_gpu("NVIDIA GeForce RTX 5070"), "RTX 5070");
    }
    #[test]
    fn motore_piu_impegnato() {
        assert_eq!(busiest(&[0, 100], &[3_000_000, 1_000_100], 1.0), Some(30.0));
        assert_eq!(busiest(&[0], &[99_000_000], 1.0), Some(100.0));
        assert_eq!(busiest(&[0], &[1, 2], 1.0), None);
    }
    /// Su questo PC, con qualsiasi scheda reale: valori presenti e sensati.
    #[test]
    fn gpu_di_questo_pc() {
        let Some(mut k) = Kmt::new() else { return println!("nessuna GPU reale") };
        for _ in 0..3 {
            let mut d = Data::default();
            assert!(k.read(&mut d));
            println!("{}: uso {:?} temp {:?} vram {:?}/{:?} MHz {:?}", k.name, d.gpu_u, d.gpu_t, d.vram, d.vram_tot, d.gpu_mhz);
            if let (Some(a), Some(b)) = (d.vram, d.vram_tot) { assert!(a <= b * 1.05) }
            std::thread::sleep(std::time::Duration::from_millis(900));
        }
    }
}
