//! Quando parte il salvaschermo e quando si chiude: attesa senza mouse e tastiera, spegnimento dello schermo, finestra a tutto schermo.
use crate::{app, gfx::Gfx, saver, sys::{self, power, Point, Win}, App, SPIN};
use std::time::{Duration, Instant};

/// Anticipo sullo spegnimento deciso dal sistema, in secondi.
const LEAD: u32 = 10;
/// Aperto a mano, il mouse è ancora in movimento: per questo tempo non conta.
const GRACE: Duration = Duration::from_millis(900);

/// Salvaschermo aperto. La finestra copre tutti gli schermi: il disegno sta sul principale (`at`), gli altri restano neri.
pub struct Show { pub hwnd: Win, pub g: Gfx, pub at: Point, since: Instant, by_hand: bool, mouse: Point, input: u32, back: Win, spin: Option<(Instant, f32)> }
/// Cosa si sa mentre aspetta: ultimo momento in cui un gioco o un video tenevano acceso lo schermo, sessione bloccata, schermo spento, ultimo tocco già servito.
pub struct Wait { busy: Instant, pub locked: bool, pub dark: bool, done: Option<u32> }
impl Default for Wait { fn default() -> Wait { Wait { busy: Instant::now(), locked: false, dark: false, done: None } } }
impl Wait {
    /// In Windows la sessione bloccata la annuncia il sistema; in Linux la si chiede, in `power::held`.
    #[cfg(windows)]
    pub fn lock(&mut self, on: bool) { self.locked = on; self.busy = Instant::now() }
}

/// Secondi di attesa richiesti. Se lo schermo si spegne prima del tempo scelto, si parte comunque un attimo prima.
fn after(start: u8, off: Option<u32>) -> Option<u32> {
    let off = off.map(|s| s.saturating_sub(LEAD).max(LEAD));
    match start { 0 => None, 1 => off, n => { let t = if n == 2 { 300 } else { 900 }; Some(off.map_or(t, |o| o.min(t))) } }
}

/// Cosa fare dopo un giro, fuori dallo stato: aprire, chiudere, o chiudere e spegnere lo schermo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Next { Open, Close, Dark }
pub fn go(n: Next) {
    if n == Next::Open { return open(false) }
    let h = app(|a| a.hwnd);
    close();
    // Al primo tocco si ritrova il desktop.
    if n == Next::Dark { if let Some(h) = h { power::dark(h) } }
}

/// Apre il salvaschermo, da solo o a mano (dal pannello, o dal menu accanto all'orologio di Windows).
pub fn open(by_hand: bool) {
    let Some(Some(res)) = app(|a| a.saver.is_none().then(|| a.res.clone())) else { return };
    let Ok(g) = Gfx::new(&res) else { return };
    let back = sys::front();
    let Some((hwnd, at)) = power::window() else { return };
    let shown = app(|a| {
        a.saver = Some(Show { hwnd, g, at, since: Instant::now(), by_hand, mouse: power::cursor(), input: power::last_input(), back, spin: None });
        a.wait.done = Some(power::last_input());
        power::hold(true);
        a.draw_saver();
        // La HUD resta sopra a tutto: finché c'è il salvaschermo si nasconde.
        a.draw_overlay(true);
    });
    if shown.is_none() { return power::drop(hwnd, back) }
    power::raise(hwnd);
}
pub fn close() {
    let Some(s) = app(|a| a.saver.take()).flatten() else { return };
    power::hold(false);
    power::drop(s.hwnd, s.back);
    app(|a| { sys::stop(a.hwnd, SPIN); a.refresh() });
}
/// Un tasto o un clic chiude il salvaschermo, ma non quello su "Prova ora" che lo ha appena aperto.
pub fn touched() { if app(|a| a.saver.as_ref().is_some_and(|s| s.by_hand && s.since.elapsed() < GRACE)) != Some(true) { close() } }

impl App {
    /// Un giro al secondo: è ora di aprire il salvaschermo, o di chiuderlo?
    pub fn wait(&mut self) -> Option<Next> {
        let (now, input) = (Instant::now(), power::last_input());
        if let Some(s) = &mut self.saver {
            let age = now - s.since;
            // Con la tastiera ci pensa la finestra; senza, si guarda se c'è stato un tocco.
            if age <= GRACE || sys::front() == s.hwnd { s.input = input; self.wait.done = Some(input) }
            else if input != s.input { return Some(Next::Close) }
            let limit = [30, 60, u64::MAX / 60][self.cfg.saver.stop as usize] * 60;
            return (age.as_secs() >= limit).then_some(Next::Dark)
        }
        if self.demo.is_some() || self.cfg.saver.start == 0 { return None }
        if self.game.is_some() || self.wait.locked || self.wait.dark || power::held() { self.wait.busy = now; return None }
        // Già mostrato per questa assenza: riparte solo dopo un nuovo tocco.
        if self.wait.done == Some(input) { return None }
        let idle = power::ticks().wrapping_sub(input).min((now - self.wait.busy).as_millis() as u32) / 1000;
        // Il piano energetico si legge solo quando serve.
        if idle < LEAD { return None }
        (idle >= after(self.cfg.saver.start, power::screen_off())?).then_some(Next::Open)
    }

    fn scene<'a>(&'a self, ms: f32) -> saver::Scene<'a> { saver::Scene { cfg: &self.cfg, d: &self.s, old: &self.prev, hist: &self.hist, ms } }
    /// Disegno completo, una volta al secondo; se qualche paletta cade parte l'animazione.
    pub fn draw_saver(&mut self) {
        let Some(mut s) = self.saver.take() else { return };
        let (w, h) = power::screen();
        let k = (w as f32 / saver::SIZE.0).min(h as f32 / saver::SIZE.1);
        let (lw, lh, style) = (w as f32 / k, h as f32 / k, self.cfg.style());
        let span = self.scene(0.0).span(style);
        // Appena aperto è fermo: la prima paletta cade al prossimo secondo.
        let ms = if sys::animations() && s.since.elapsed().as_millis() > 200 { 0.0 } else { f32::MAX };
        if s.g.begin(w, h, k).is_ok() {
            saver::draw(&s.g, &self.scene(ms), style, lw, lh);
            let _ = s.g.end();
            sys::blit(s.hwnd, &s.g, s.at, &[[0, 0, w, h]]);
            s.spin = (ms == 0.0 && s.g.moves()).then(|| (Instant::now(), span));
            if s.spin.is_some() { sys::timer(self.hwnd, SPIN, 15) }
        }
        self.saver = Some(s);
    }
    /// Un fotogramma: si rifanno solo le parti che si muovono.
    pub fn spin_saver(&mut self) {
        let Some(mut s) = self.saver.take() else { return };
        if let Some((t, span)) = s.spin {
            let ms = (t.elapsed().as_secs_f32() * 1000.0).min(span);
            let k = (s.g.w as f32 / saver::SIZE.0).min(s.g.h as f32 / saver::SIZE.1);
            let parts = s.g.redo(|| saver::draw(&s.g, &self.scene(ms), self.cfg.style(), s.g.w as f32 / k, s.g.h as f32 / k));
            sys::blit(s.hwnd, &s.g, s.at, &parts);
            // Nella Marea, ferme le palette, resta solo l'onda lenta: bastano 30 fotogrammi al secondo.
            if self.cfg.style() == 3 && ms > saver::FALL { sys::timer(self.hwnd, SPIN, 33) }
            if ms >= span { s.spin = None; sys::stop(self.hwnd, SPIN) }
        }
        self.saver = Some(s);
    }
    /// Il mouse si è mosso davvero? Un tremolio, o la finestra che gli compare sotto, non bastano.
    pub fn stirred(&mut self) -> bool {
        let p = power::cursor();
        let Some(s) = &mut self.saver else { return false };
        // In Linux, con Wayland, si scopre dov'è il mouse solo quando la finestra gli compare sotto.
        if (s.by_hand || cfg!(target_os = "linux")) && s.since.elapsed() < GRACE { s.mouse = p; return false }
        let far = power::jitter();
        (p.x - s.mouse.x).abs() > far || (p.y - s.mouse.y).abs() > far
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quando_parte() {
        assert_eq!([after(0, Some(600)), after(1, Some(1800)), after(1, None), after(2, None), after(3, Some(1800))], [None, Some(1790), None, Some(300), Some(900)]);
        // Lo schermo si spegne prima del tempo scelto: si parte prima di lui. Tempi minuscoli non diventano zero.
        assert_eq!((after(3, Some(600)), after(1, Some(12)), after(2, Some(60))), (Some(590), Some(10), Some(50)));
    }
}
