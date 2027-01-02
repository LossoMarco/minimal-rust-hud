//! Disegno 2D in unità logiche, in memoria: niente dispositivo 3D, la GPU resta tutta al gioco.
//! Qui ci sono le palette che cadono, gli aloni e le miniature; rettangoli, curve e caratteri li disegna la tela del sistema (`sys::canvas`).
use crate::music::Pic;
use crate::sys::{canvas::{Canvas, Fonts, Line}, Result, Vector2};
use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Font { Bold, Wide, FMed, FBold }
impl Font {
    /// Spazio in più (o in meno) fra i caratteri.
    pub fn spacing(self, size: f32) -> f32 { match self { Font::Wide => -0.04 * size, Font::FBold if size > 20.0 => -0.03 * size, _ => 0.0 } }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Al { L, C, R }

/// Nell'ordine di `Font`.
pub static FONTS: [&[u8]; 4] = [
    include_bytes!("../assets/Archivo-Bold.ttf"),
    include_bytes!("../assets/ArchivoExpanded-ExtraBold.ttf"),
    include_bytes!("../assets/Figtree-Medium.ttf"),
    include_bytes!("../assets/Figtree-Bold.ttf"),
];

pub struct Res {
    pub fonts: Fonts,
    /// Righe già impaginate, con la larghezza: le cifre delle palette sono poche e tornano sempre.
    lines: RefCell<HashMap<(String, Font, u32, &'static str), (Line, f32)>>,
}
impl Res { pub fn new() -> Result<Rc<Res>> { Ok(Rc::new(Res { fonts: Fonts::new()?, lines: Default::default() })) } }

/// Dalle unità logiche ai pixel: scala e spostamento.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Map { pub sx: f32, pub sy: f32, pub dx: f32, pub dy: f32 }

pub struct Gfx {
    res: Rc<Res>,
    cv: Canvas,
    pub w: i32,
    pub h: i32,
    /// Alone dietro al testo (colore, forza): tiene leggibili i numeri quando lo sfondo è trasparente.
    pub halo: Cell<(u32, f32)>,
    scale: f32,
    /// Riquadri con le palette in movimento nell'ultimo disegno (sinistra, alto, destra, basso): quelle vicine stanno insieme.
    moving: RefCell<Vec<[f32; 4]>>,
    /// Il riquadro che si sta rifacendo.
    part: Cell<Option<[f32; 4]>>,
    /// Durante l'animazione si salta tutto tranne le palette che cadono.
    mute: Cell<bool>,
    /// Luminosità: 1 piena, 0 nero.
    pub dim: Cell<f32>,
    /// Disegno in miniatura: origine e scala.
    view: Cell<(f32, f32, f32)>,
    now: Cell<Map>,
}

impl Gfx {
    pub fn new(res: &Rc<Res>) -> Result<Gfx> {
        Ok(Gfx { res: res.clone(), cv: Canvas::new(res)?, w: 0, h: 0, halo: Cell::new((0, 0.0)), scale: 1.0, moving: Default::default(), part: Cell::new(None), mute: Cell::new(false), dim: Cell::new(1.0), view: Cell::new((0.0, 0.0, 1.0)), now: Cell::new(Map { sx: 1.0, sy: 1.0, dx: 0.0, dy: 0.0 }) })
    }
    #[cfg(windows)]
    pub fn dc(&self) -> windows::Win32::Graphics::Gdi::HDC { self.cv.dc }

    /// Prepara il bitmap (dimensioni in pixel) e inizia a disegnare in unità logiche.
    pub fn begin(&mut self, w: i32, h: i32, scale: f32) -> Result<()> {
        let (w, h) = (w.max(1), h.max(1));
        self.cv.resize(w, h)?;
        (self.w, self.h, self.scale) = (w, h, scale);
        self.still();
        self.start([0, 0, w, h])?;
        self.cv.clear();
        Ok(())
    }
    fn start(&self, r: [i32; 4]) -> Result<()> {
        self.cv.start(r)?;
        self.look(0.0, 1.0);
        Ok(())
    }
    /// Da qui si disegna schiacciando in verticale di `k` verso la linea `y`.
    fn look(&self, y: f32, k: f32) {
        let (s, (vx, vy, vk)) = (self.scale, self.view.get());
        self.map(Map { sx: s * vk, sy: s * vk * k, dx: s * vx, dy: s * (vy + vk * y * (1.0 - k)) });
    }
    fn map(&self, m: Map) { self.now.set(m); self.cv.map(m) }
    /// Un disegno intero in miniatura, `k` volte più piccolo, dentro il rettangolo dato.
    pub fn inset(&self, r: [f32; 4], k: f32, draw: impl FnOnce()) {
        self.clip(r, || {
            let dim = self.dim.get();
            self.view.set((r[0], r[1], k));
            self.look(0.0, 1.0);
            draw();
            self.view.set((0.0, 0.0, 1.0));
            self.dim.set(dim);
            self.look(0.0, 1.0);
        });
    }
    /// Rifà le sole palette in movimento sopra il disegno precedente: `draw` disegna tutto, il resto viene saltato.
    /// Restituisce i riquadri cambiati, in pixel.
    pub fn redo(&self, draw: impl Fn()) -> Vec<[i32; 4]> {
        if self.w == 0 { return vec![] }
        let (s, parts) = (self.scale, self.moving.borrow().clone());
        parts.into_iter().filter_map(|p| {
            let (l, t) = (((p[0] * s).floor() as i32 - 1).max(0), ((p[1] * s).floor() as i32 - 1).max(0));
            let r = [l, t, ((p[2] * s).ceil() as i32 + 1).min(self.w) - l, ((p[3] * s).ceil() as i32 + 1).min(self.h) - t];
            if r[2] <= 0 || r[3] <= 0 { return None }
            self.part.set(Some(p));
            self.mute.set(true);
            let ok = self.start(r).map(|_| draw()).and_then(|_| self.end()).is_ok();
            self.mute.set(false);
            self.part.set(None);
            ok.then_some(r)
        }).collect()
    }
    /// Lo stesso disegno, a occhio: un testo a metà fra due pixel può arrotondare dall'altra parte, una paletta rimasta indietro no.
    #[cfg(test)]
    pub fn like(&self, o: &Gfx) -> bool {
        let off = self.pixels().iter().zip(o.pixels()).map(|(a, b)| a.abs_diff(*b)).filter(|d| *d > 1).collect::<Vec<_>>();
        off.len() * 1000 <= self.pixels().len() && off.iter().all(|d| *d < 16)
    }
    /// Un altro riquadro in movimento: si unisce a un altro quando conviene. Rifarne uno in più costa quanto ricopiare circa 200.000 pixel.
    fn note(&self, mut r: [f32; 4]) {
        let (mut all, s) = (self.moving.borrow_mut(), self.scale);
        let area = |r: &[f32; 4]| (r[2] - r[0]) * (r[3] - r[1]) * s * s;
        let join = |a: &[f32; 4], b: &[f32; 4]| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
        // Unendosi può raggiungerne un altro: si continua finché serve. Mai più di otto.
        while let Some(i) = all.iter().position(|a| area(&join(a, &r)) <= area(a) + area(&r) + 2e5).or((all.len() >= 8).then_some(0)) { r = join(&all.swap_remove(i), &r) }
        all.push(r);
    }
    /// Una paletta che cambia: `under` è lo sfondo dietro (colore, opacità), da rifare prima di ogni fotogramma dell'animazione.
    pub fn live(&self, r: [f32; 4], under: (u32, f32), draw: impl FnOnce()) {
        let (x, y, k) = self.view.get();
        let at = [x + k * r[0], y + k * r[1], x + k * (r[0] + r[2]), y + k * (r[1] + r[3])];
        if !self.mute.get() { self.note(at); return draw() }
        // Sta in un altro riquadro: ci pensa il giro di quello.
        if self.part.get().is_some_and(|p| at[0] < p[0] || at[1] < p[1] || at[2] > p[2] || at[3] > p[3]) { return }
        self.mute.set(false);
        self.clip(r, || { self.cv.clear(); self.rect_a(r[0], r[1], r[2], r[3], under.0, under.1); draw() });
        self.mute.set(true);
    }
    /// Vero mentre si rifanno solo le palette in movimento: ciò che sta fermo si può non preparare nemmeno.
    pub fn redoing(&self) -> bool { self.mute.get() }
    /// Nell'ultimo disegno c'è qualche paletta che cambia; `still` le considera ferme.
    pub fn moves(&self) -> bool { !self.moving.borrow().is_empty() }
    pub fn still(&self) { self.moving.borrow_mut().clear() }
    pub fn end(&self) -> Result<()> { self.cv.end() }
    /// Blu, verde, rosso e opacità di ogni punto; i colori sono già moltiplicati per l'opacità.
    pub fn pixels(&self) -> &[u8] { self.cv.pixels() }

    fn ink(&self, c: u32, a: f32) -> [f32; 4] {
        let (v, k) = (|n: u32| (c >> n & 255) as f32 / 255.0, self.dim.get());
        [v(16) * k, v(8) * k, v(0) * k, a]
    }

    /// Rettangolo a bordi netti: tessere vicine combaciano anche con lo schermo ingrandito al 125%.
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: u32) { self.rect_a(x, y, w, h, c, 1.0) }
    pub fn rect_a(&self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) { if !self.mute.get() { self.cv.rect(x, y, w, h, self.ink(c, a)) } }
    pub fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: f32) { if !self.mute.get() { self.cv.rrect(x, y, w, h, r.min(w / 2.0).min(h / 2.0), self.ink(c, a)) } }
    /// Disegna solo dentro il rettangolo.
    pub fn clip(&self, r: [f32; 4], draw: impl FnOnce()) { self.cv.push(r); draw(); self.cv.pop() }
    /// Disegna schiacciato in verticale di `k` verso la linea `y`: è una paletta che ruota sul perno.
    pub fn squash(&self, y: f32, k: f32, draw: impl FnOnce()) { self.look(y, k); draw(); self.look(0.0, 1.0) }
    pub fn outline(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: f32, sw: f32) { if !self.mute.get() { self.cv.outline(x, y, w, h, r.min(w / 2.0).min(h / 2.0), self.ink(c, a), sw) } }
    pub fn hline(&self, x: f32, y: f32, w: f32, c: u32, a: f32) { if !self.mute.get() { self.cv.bar(x, y, w, 1.0, self.ink(c, a)) } }
    /// Trattini con le estremità tonde: tacche del disco e punti del Morse.
    pub fn dash(&self, a: (f32, f32), b: (f32, f32), c: u32, alpha: f32, sw: f32) { if !self.mute.get() { self.cv.dash(Vector2 { x: a.0, y: a.1 }, Vector2 { x: b.0, y: b.1 }, self.ink(c, alpha), sw) } }

    /// Linea con eventuale area piena fino a `base`.
    pub fn curve(&self, pts: &[Vector2], base: f32, line: (u32, f32), fill: Option<(u32, f32)>) {
        if pts.len() < 2 || self.mute.get() { return }
        if let Some((c, a)) = fill {
            let mut all = pts.to_vec();
            all.extend([Vector2 { x: pts[pts.len() - 1].x, y: base }, Vector2 { x: pts[0].x, y: base }]);
            self.cv.area(&all, self.ink(c, a));
        }
        self.cv.lines(pts, self.ink(line.0, 1.0), line.1);
    }

    pub fn ring(&self, cx: f32, cy: f32, r: f32, sw: f32, frac: f32, c: u32, track: u32) {
        if self.mute.get() { return }
        let o = Vector2 { x: cx, y: cy };
        self.cv.circle(o, r, self.ink(track, 0.2), sw);
        let f = frac.clamp(0.0, 1.0);
        if f < 0.004 { return }
        if f > 0.996 { return self.cv.circle(o, r, self.ink(c, 1.0), sw) }
        self.cv.arc(o, r, f * std::f32::consts::TAU, self.ink(c, 1.0), sw);
    }

    /// Un'immagine quadrata larga `w`, con gli angoli tondi di raggio `r`: si rimpicciolisce qui, facendo la media dei punti, e la tela la copia e basta.
    pub fn pic(&self, p: &Pic, x: f32, y: f32, w: f32, r: f32) {
        let (m, k) = (self.now.get(), self.dim.get());
        let side = (w * m.sx).round().max(1.0) as usize;
        if self.mute.get() || p.side == 0 { return }
        let (half, r) = (side as f32 / 2.0, (r * m.sx).min(side as f32 / 2.0).max(0.5));
        let at = |i: usize| { let a = i * p.side / side; (a, ((i + 1) * p.side / side).max(a + 1)) };
        let mut out = Vec::with_capacity(side * side * 4);
        for j in 0..side { for i in 0..side {
            let ((x0, x1), (y0, y1)) = (at(i), at(j));
            let mut s = [0u32; 4];
            for v in y0..y1 { for q in p.px[(v * p.side + x0) * 4..(v * p.side + x1) * 4].chunks_exact(4) { for (s, q) in s.iter_mut().zip(q) { *s += *q as u32 } } }
            // Quanto il punto sta dentro gli angoli tondi.
            let (u, v) = (((i as f32 + 0.5 - half).abs() - half + r).max(0.0), ((j as f32 + 0.5 - half).abs() - half + r).max(0.0));
            let cover = (r - u.hypot(v) + 0.5).clamp(0.0, 1.0) / ((x1 - x0) * (y1 - y0)) as f32;
            out.extend([k, k, k, 1.0].iter().zip(s).map(|(k, s)| (s as f32 * cover * k + 0.5) as u8));
        } }
        self.cv.pic(&out, side as i32, (x * m.sx + m.dx).round() as i32, (y * m.sy + m.dy).round() as i32);
        self.cv.map(m);
    }

    fn line(&self, s: &str, f: Font, size: f32) -> Result<(Line, f32)> {
        let key = (s.to_string(), f, (size * 10.0) as u32, crate::lang::code());
        if let Some(x) = self.res.lines.borrow().get(&key) { return Ok(x.clone()) }
        let x = self.res.fonts.line(s, f, (size * 10.0).floor() / 10.0)?;
        let mut all = self.res.lines.borrow_mut();
        // I testi che cambiano di continuo si accumulano: ogni tanto si riparte da zero.
        if all.len() > 700 { all.clear() }
        all.insert(key, x.clone());
        Ok(x)
    }
    /// Un segno centrato in `cx`; se è più largo di `max` (M, W, %) si stringe in orizzontale, come sulle palette vere.
    pub fn glyph(&self, ch: char, cx: f32, y: f32, f: Font, size: f32, max: f32, c: u32) {
        let mut b = [0; 4];
        let s = ch.encode_utf8(&mut b);
        let k = max / self.width(s, f, size).max(1.0);
        if k >= 1.0 { self.text(s, cx, y, f, size, c, 1.0, Al::C); return }
        let m = self.now.get();
        self.map(Map { sx: m.sx * k, dx: m.dx + m.sx * cx * (1.0 - k), ..m });
        self.text(s, cx, y, f, size, c, 1.0, Al::C);
        self.map(m);
    }
    pub fn width(&self, s: &str, f: Font, size: f32) -> f32 { self.line(s, f, size).map(|x| x.1).unwrap_or(0.0) }
    /// Scrive una riga con la linea di base a `y`; restituisce la larghezza.
    pub fn text(&self, s: &str, x: f32, y: f32, f: Font, size: f32, c: u32, a: f32, al: Al) -> f32 {
        let Ok((l, w)) = self.line(s, f, size) else { return 0.0 };
        if self.mute.get() { return w }
        let x = match al { Al::L => x, Al::C => x - w / 2.0, Al::R => x - w };
        let (hc, ha) = self.halo.get();
        if ha > 0.0 {
            let (r, ink) = (1.2 + size * 0.02, self.ink(hc, ha));
            for (dx, dy) in [(1.0, 0.0), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7), (-1.0, 0.0), (-0.7, -0.7), (0.0, -1.0), (0.7, -0.7)] { self.cv.text(&l, x + dx * r, y + dy * r, ink) }
        }
        self.cv.text(&l, x, y, self.ink(c, a));
        w
    }
}
