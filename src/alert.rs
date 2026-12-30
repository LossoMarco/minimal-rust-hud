//! Avvisi: compaiono una volta per pochi secondi e non si ripetono finché il valore non è rientrato.
use crate::{config::{Config, ALERTS}, sensors::Data};
use std::collections::VecDeque;

/// Secondi per cui un avviso resta visibile.
const SHOW: u32 = 8;
/// Secondi di fila sopra la soglia prima di avvisare, nell'ordine di `ALERTS`.
const WAIT: [u32; 6] = [30, 30, 20, 20, 1, 10];
/// Secondi di fila sotto la soglia prima di poter avvisare di nuovo.
const CALM: u32 = 60;

#[derive(Default)]
pub struct Alerts { over: [u32; 6], calm: [u32; 6], told: [bool; 6], now: Option<(usize, u32)>, frames: VecDeque<Vec<f32>> }
impl Alerts {
    /// 1% più lento degli ultimi 10 secondi rispetto alla loro media, in percentuale.
    fn smooth(&self) -> Option<f32> {
        if self.frames.len() < 10 { return None }
        let mut v: Vec<f32> = self.frames.iter().flatten().copied().collect();
        if v.len() < 200 { return None }
        let avg = v.iter().sum::<f32>() / v.len() as f32;
        let i = v.len() * 99 / 100;
        Some(avg / *v.select_nth_unstable_by(i, f32::total_cmp).1 * 100.0)
    }
    /// Un giro al secondo: l'avviso da mostrare adesso.
    pub fn tick(&mut self, cfg: &Config, d: &Data, frames: &[f32], playing: bool) -> Option<usize> {
        if self.frames.len() == 10 { self.frames.pop_front(); }
        if !playing || !cfg.alerts { *self = Alerts::default(); return None }
        self.frames.push_back(frames.to_vec());
        let part = |a: Option<f32>, b: Option<f32>| Some(a? / b? * 100.0);
        let now = [d.gpu_t, d.cpu_t, part(d.vram, d.vram_tot), part(d.ram, d.ram_tot), self.smooth(), d.loss];
        for (i, v) in now.into_iter().enumerate() {
            let (on, t) = cfg.alert[i];
            let limit = ALERTS[i].0[t as usize] as f32;
            // Per gli scatti conta scendere sotto la soglia, per il resto salirci.
            let bad = on && v.is_some_and(|v| if i == 4 { v < limit } else { v >= limit });
            if bad { self.over[i] += 1; self.calm[i] = 0 } else { self.over[i] = 0; self.calm[i] += 1; if self.calm[i] >= CALM { self.told[i] = false } }
        }
        if let Some((_, left)) = &mut self.now { *left -= 1; if *left == 0 { self.now = None } }
        if self.now.is_none() { if let Some(i) = (0..6).find(|i| self.over[*i] >= WAIT[*i] && !self.told[*i]) { self.told[i] = true; self.now = Some((i, SHOW)) } }
        self.now.map(|x| x.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(a: &mut Alerts, c: &Config, d: &Data, f: &[f32], n: u32) -> Vec<Option<usize>> { (0..n).map(|_| a.tick(c, d, f, true)).collect() }
    #[test]
    fn una_volta_sola_finche_non_rientra() {
        let c = Config { alerts: true, ..Default::default() };
        let (hot, ok) = (Data { gpu_t: Some(86.0), gpu_u: Some(99.0), ..Default::default() }, Data { gpu_t: Some(70.0), gpu_u: Some(99.0), ..Default::default() });
        let mut a = Alerts::default();
        let r = run(&mut a, &c, &hot, &[], 300);
        assert_eq!((r[28], r[29], r.iter().flatten().count()), (None, Some(0), SHOW as usize));
        // Una breve discesa non basta per ripeterlo, un minuto sì. L'uso della GPU al 99% non avvisa mai.
        run(&mut a, &c, &ok, &[], 20);
        assert_eq!(run(&mut a, &c, &hot, &[], 60).iter().flatten().count(), 0);
        assert_eq!(run(&mut a, &c, &ok, &[], 60).iter().flatten().count(), 0);
        assert_eq!(run(&mut a, &c, &hot, &[], 60).iter().flatten().count(), SHOW as usize);
        assert_eq!(run(&mut Alerts::default(), &Config::default(), &hot, &[], 60).iter().flatten().count(), 0);
    }
    #[test]
    fn scatti_ma_non_un_singhiozzo() {
        let c = Config { alerts: true, ..Default::default() };
        let (d, good) = (Data::default(), vec![7.0f32; 143]);
        let mut one = good.clone(); one[0] = 60.0;
        let mut bad = good.clone(); for x in bad.iter_mut().step_by(40) { *x = 40.0 }
        let mut a = Alerts::default();
        assert_eq!(run(&mut a, &c, &d, &good, 20).iter().flatten().count(), 0);
        assert_eq!(run(&mut a, &c, &d, &one, 1).iter().flatten().count(), 0);
        assert_eq!(run(&mut a, &c, &d, &good, 20).iter().flatten().count(), 0);
        assert!(run(&mut a, &c, &d, &bad, 12).contains(&Some(4)));
    }
}
