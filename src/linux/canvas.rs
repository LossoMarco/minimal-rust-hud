//! La tela di Linux: tutto il disegno fatto dal processore, in memoria, senza librerie grafiche.
//! Le forme hanno i bordi sfumati in base a quanto coprono ogni punto, come fa Direct2D.
pub use super::font::{Fonts, Line};
use super::font::{fill, Bits};
use crate::gfx::{Map, Res};
use crate::sys::{Result, Vector2};
use std::{cell::{Cell, RefCell}, rc::Rc};

/// Colore pronto per la fusione: blu, verde, rosso e opacità da 0 a 255.
type Ink = [u32; 4];
fn ink([r, g, b, a]: [f32; 4]) -> Ink { [b, g, r, a].map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32) }
fn div(x: u32) -> u32 { let x = x + 128; (x + (x >> 8)) >> 8 }

pub struct Canvas {
    res: Rc<Res>,
    px: Vec<Cell<u32>>,
    w: i32, h: i32,
    map: Cell<Map>,
    /// Rettangoli dentro cui si disegna (sinistra, alto, destra, basso): vale l'ultimo, già ristretto dai precedenti.
    clip: RefCell<Vec<[i32; 4]>>,
}

impl Canvas {
    pub fn new(res: &Rc<Res>) -> Result<Canvas> { Ok(Canvas { res: res.clone(), px: vec![], w: 0, h: 0, map: Cell::new(Map { sx: 1.0, sy: 1.0, dx: 0.0, dy: 0.0 }), clip: Default::default() }) }
    pub fn resize(&mut self, w: i32, h: i32) -> Result<()> {
        if (w, h) != (self.w, self.h) { (self.px, self.w, self.h) = (vec![Cell::new(0); (w * h) as usize], w, h) }
        Ok(())
    }
    /// Si disegna solo in questo rettangolo.
    pub fn start(&self, [x, y, w, h]: [i32; 4]) -> Result<()> {
        *self.clip.borrow_mut() = vec![[x.max(0), y.max(0), (x + w).min(self.w), (y + h).min(self.h)]];
        Ok(())
    }
    pub fn end(&self) -> Result<()> { Ok(()) }
    pub fn pixels(&self) -> &[u8] { unsafe { std::slice::from_raw_parts(self.px.as_ptr() as *const u8, self.px.len() * 4) } }
    pub fn map(&self, m: Map) { self.map.set(m) }
    fn inside(&self) -> [i32; 4] { self.clip.borrow().last().copied().unwrap_or_default() }
    fn x(&self, x: f32) -> f32 { let m = self.map.get(); x * m.sx + m.dx }
    fn y(&self, y: f32) -> f32 { let m = self.map.get(); y * m.sy + m.dy }
    /// Punti il cui centro sta nel rettangolo.
    fn whole(&self, x: f32, y: f32, w: f32, h: f32) -> [i32; 4] {
        let c = self.inside();
        let n = |v: f32| (v - 0.5).ceil() as i32;
        [n(self.x(x)).max(c[0]), n(self.y(y)).max(c[1]), n(self.x(x + w)).min(c[2]), n(self.y(y + h)).min(c[3])]
    }
    pub fn push(&self, [x, y, w, h]: [f32; 4]) { let r = self.whole(x, y, w, h); self.clip.borrow_mut().push(r) }
    pub fn pop(&self) { self.clip.borrow_mut().pop(); }
    fn rows(&self, [l, t, r, b]: [i32; 4]) -> impl Iterator<Item = &[Cell<u32>]> { (t..if l < r { b } else { t }).map(move |y| &self.px[(y * self.w + l) as usize..(y * self.w + r) as usize]) }
    pub fn clear(&self) { for row in self.rows(self.inside()) { for p in row { p.set(0) } } }

    /// Un punto sotto un colore, coperto in parte (da 0 a 255).
    fn mix(p: &Cell<u32>, c: &Ink, cover: u32) {
        let a = div(c[3] * cover);
        if a == 0 { return }
        let (d, k) = (p.get(), 255 - a);
        let one = |i: u32| div(c[i as usize] * a) + div((d >> (i * 8) & 255) * k);
        p.set(one(0).min(255) | one(1).min(255) << 8 | one(2).min(255) << 16 | (a + div((d >> 24) * k)).min(255) << 24)
    }
    fn span(row: &[Cell<u32>], c: &Ink) {
        if c[3] == 255 { let v = c[0] | c[1] << 8 | c[2] << 16 | 255 << 24; for p in row { p.set(v) } } else { for p in row { Self::mix(p, c, 255) } }
    }
    fn stamp(&self, b: &Bits, x: i32, y: i32, c: &Ink) {
        if b.w == 0 { return }
        let (q, l, t) = (self.inside(), b.x + x, b.y + y);
        let (from, to) = ((q[0] - l).clamp(0, b.w as i32) as usize, (q[2] - l).clamp(0, b.w as i32) as usize);
        for (i, row) in b.cover.chunks_exact(b.w).enumerate() {
            let y = t + i as i32;
            if y < q[1] || y >= q[3] || from >= to { continue }
            let at = (y * self.w + l) as isize;
            for (k, v) in row[from..to].iter().enumerate() { if *v > 0 { Self::mix(&self.px[(at + (from + k) as isize) as usize], c, *v as u32) } }
        }
    }
    /// Figura chiusa fatta di punti in unità logiche.
    fn shape(&self, pts: &[(f32, f32)], c: [f32; 4]) {
        let p: Vec<_> = pts.iter().map(|p| (self.x(p.0), self.y(p.1))).collect();
        let sides: Vec<_> = (0..p.len()).map(|i| [p[i], p[(i + 1) % p.len()]]).collect();
        self.stamp(&fill(&sides, Some(self.inside())), 0, 0, &ink(c));
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) { let c = ink(c); for row in self.rows(self.whole(x, y, w, h)) { Self::span(row, &c) } }
    pub fn bar(&self, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) { self.shape(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], c) }
    pub fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: [f32; 4]) {
        let m = self.map.get();
        // Il corpo è pieno: solo la cornice con gli angoli ha bisogno di conti. I lati cadono spesso a metà di un punto e vanno sfumati.
        let (t, b) = (self.y(y + r).ceil() as i32 + 1, self.y(y + h - r).floor() as i32 - 1);
        let (l, e) = (self.x(x).ceil() as i32, self.x(x + w).floor() as i32);
        let round = |y0: f32, y1: f32, top: bool, bottom: bool| {
            let n = ((r * m.sx.max(m.sy)).sqrt() * 2.5).ceil().clamp(2.0, 48.0) as i32;
            let corner = |cx: f32, cy: f32, a: f32| (0..=n).map(move |i| { let (s, k) = (a + std::f32::consts::FRAC_PI_2 * i as f32 / n as f32).sin_cos(); (cx + r * k, cy + r * s) });
            let (pi, half) = (std::f32::consts::PI, std::f32::consts::FRAC_PI_2);
            let mut p = vec![];
            if top { p.extend(corner(x + r, y + r, pi)); p.extend(corner(x + w - r, y + r, pi + half)) } else { p.extend([(x, y0), (x + w, y0)]) }
            if bottom { p.extend(corner(x + w - r, y + h - r, 0.0)); p.extend(corner(x + r, y + h - r, half)) } else { p.extend([(x + w, y1), (x, y1)]) }
            self.shape(&p, c)
        };
        if b - t < 8 || e - l < 8 { return round(y, y + h, true, true) }
        let (ty, by) = ((t as f32 - m.dy) / m.sy, (b as f32 - m.dy) / m.sy);
        round(y, ty, true, false);
        round(by, y + h, false, true);
        let (q, k) = (self.inside(), ink(c));
        for row in self.rows([l.max(q[0]), t.max(q[1]), e.min(q[2]), b.min(q[3])]) { Self::span(row, &k) }
        for (from, to) in [(self.x(x), l as f32), (e as f32, self.x(x + w))] {
            let col = from.floor() as i32;
            if to > from && col >= q[0] && col < q[2] { let v = ((to - from) * 255.0 + 0.5) as u32; for row in self.rows([col, t.max(q[1]), col + 1, b.min(q[3])]) { Self::mix(&row[0], &k, v) } }
        }
    }

    /// Un tratto largo `sw` attorno a una linea: `far` dà la distanza dalla linea, in punti. `r` è il rettangolo che lo contiene, in unità logiche.
    fn stroke(&self, [l, t, r, b]: [f32; 4], sw: f32, c: [f32; 4], far: impl Fn(f32, f32) -> f32) {
        let (q, half, c) = (self.inside(), sw * self.map.get().sx / 2.0, ink(c));
        let (l, t) = ((self.x(l) - half).floor() as i32 - 1, (self.y(t) - half).floor() as i32 - 1);
        let (r, b) = ((self.x(r) + half).ceil() as i32 + 1, (self.y(b) + half).ceil() as i32 + 1);
        let (l, t, r, b) = (l.max(q[0]), t.max(q[1]), r.min(q[2]), b.min(q[3]));
        for (i, row) in self.rows([l, t, r, b]).enumerate() {
            let y = (t + i as i32) as f32 + 0.5;
            let mut k = 0;
            while k < row.len() {
                let d = far((l + k as i32) as f32 + 0.5, y);
                let v = ((d + 0.5).min(half) - (d - 0.5).max(-half)).clamp(0.0, 1.0);
                if v > 0.0 { Self::mix(&row[k], &c, (v * 255.0 + 0.5) as u32) }
                // Lontano dal tratto si salta: più vicino di così non può essere.
                k += ((d - half - 1.0) as i32).max(1) as usize;
            }
        }
    }
    pub fn outline(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: [f32; 4], sw: f32) {
        let k = self.map.get().sx;
        let (cx, cy, r) = (self.x(x + w / 2.0), self.y(y + h / 2.0), r * k);
        let (a, b) = (w * k / 2.0 - r, h * k / 2.0 - r);
        self.stroke([x, y, x + w, y + h], sw, c, |px, py| {
            let (u, v) = ((px - cx).abs() - a, (py - cy).abs() - b);
            (u.max(0.0).hypot(v.max(0.0)) + u.max(v).min(0.0) - r).abs()
        })
    }
    pub fn dash(&self, a: Vector2, b: Vector2, c: [f32; 4], sw: f32) { self.lines(&[a, b], c, sw) }
    pub fn lines(&self, pts: &[Vector2], c: [f32; 4], sw: f32) {
        let p: Vec<(f32, f32)> = pts.iter().map(|p| (self.x(p.x), self.y(p.y))).collect();
        let (q, half) = (self.inside(), sw * self.map.get().sx / 2.0);
        let (mut l, mut t, mut r, mut b) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in &p { l = l.min(p.0); t = t.min(p.1); r = r.max(p.0); b = b.max(p.1) }
        let g = half + 1.0;
        let (l, t, r, b) = (((l - g).floor() as i32).max(q[0]), ((t - g).floor() as i32).max(q[1]), ((r + g).ceil() as i32).min(q[2]), ((b + g).ceil() as i32).min(q[3]));
        if l >= r || t >= b { return }
        // Dove due tratti si toccano vale la copertura maggiore: le giunture non si vedono.
        let w = (r - l) as usize;
        let mut cover = vec![0u8; w * (b - t) as usize];
        for s in p.windows(2) {
            let ((ax, ay), (bx, by)) = (s[0], s[1]);
            let (dx, dy) = (bx - ax, by - ay);
            let n = (dx * dx + dy * dy).max(1e-9);
            for y in ((ay.min(by) - g).floor() as i32).max(t)..((ay.max(by) + g).ceil() as i32).min(b) {
                // Solo la parte di riga vicina al tratto.
                let fy = y as f32 + 0.5;
                let (x0, x1) = if dy.abs() > 1e-3 { let (u, v) = ((((fy - g - ay) / dy).clamp(0.0, 1.0)), (((fy + g - ay) / dy).clamp(0.0, 1.0))); (ax + dx * u, ax + dx * v) } else { (ax, bx) };
                for x in ((x0.min(x1) - g).floor() as i32).max(l)..((x0.max(x1) + g).ceil() as i32).min(r) {
                    let (px, py) = (x as f32 + 0.5 - ax, fy - ay);
                    let k = ((px * dx + py * dy) / n).clamp(0.0, 1.0);
                    let d = (px - dx * k).hypot(py - dy * k);
                    let v = (((d + 0.5).min(half) - (d - 0.5).max(-half)).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    let o = &mut cover[(y - t) as usize * w + (x - l) as usize];
                    if v > *o { *o = v }
                }
            }
        }
        self.stamp(&Bits { x: l, y: t, w, cover }, 0, 0, &ink(c));
    }
    pub fn area(&self, pts: &[Vector2], c: [f32; 4]) { self.shape(&pts.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>(), c) }
    pub fn circle(&self, o: Vector2, r: f32, c: [f32; 4], sw: f32) {
        let (cx, cy, k) = (self.x(o.x), self.y(o.y), r * self.map.get().sx);
        self.stroke([o.x - r, o.y - r, o.x + r, o.y + r], sw, c, |x, y| ((x - cx).hypot(y - cy) - k).abs())
    }
    /// Arco da in alto, in senso orario, lungo `a` radianti e con le estremità tonde.
    pub fn arc(&self, o: Vector2, r: f32, a: f32, c: [f32; 4], sw: f32) {
        let (cx, cy, k) = (self.x(o.x), self.y(o.y), r * self.map.get().sx);
        let end = (k * a.sin(), -k * a.cos());
        self.stroke([o.x - r, o.y - r, o.x + r, o.y + r], sw, c, |x, y| {
            let (x, y) = (x - cx, y - cy);
            let at = x.atan2(-y).rem_euclid(std::f32::consts::TAU);
            let ring = (x.hypot(y) - k).abs();
            if at <= a { ring } else { x.hypot(y + k).min((x - end.0).hypot(y - end.1)) }
        })
    }
    /// Copia un quadrato di punti con l'angolo in alto a sinistra a `x`, `y`, in pixel.
    pub fn pic(&self, px: &[u8], side: i32, x: i32, y: i32) {
        let c = self.inside();
        let (l, t) = (x.max(c[0]), y.max(c[1]));
        for (i, row) in self.rows([l, t, (x + side).min(c[2]), (y + side).min(c[3])]).enumerate() {
            let from = (((t - y) + i as i32) * side + l - x) as usize * 4;
            for (p, q) in row.iter().zip(px[from..].chunks_exact(4)) {
                let (d, k) = (p.get(), 255 - q[3] as u32);
                p.set((0..4).fold(0, |v, i| v | (q[i] as u32 + div((d >> (i * 8) & 255) * k)).min(255) << (i * 8)));
            }
        }
    }
    /// Una riga con la linea di base a `y`. I segni si appoggiano su un punto intero, così le lettere restano nitide; quelli schiacciati da una paletta no.
    pub fn text(&self, l: &Line, x: f32, y: f32, c: [f32; 4]) {
        let (m, c, q) = (self.map.get(), ink(c), self.inside());
        let (px, base) = (l.size * m.sy, self.y(y));
        if px < 0.3 || base + px * 0.4 < q[1] as f32 || base - px * 1.2 > q[3] as f32 { return }
        for s in l.spots.iter() {
            let at = self.x(x + s.2);
            if at > q[2] as f32 + px * 0.3 || at + px * 2.0 < q[0] as f32 { continue }
            if (m.sx - m.sy).abs() < 1e-4 && px < 90.0 {
                let quarter = (at * 4.0 + 0.5).floor() as i32;
                self.stamp(&self.res.fonts.bits(*s, px, (quarter & 3) as u8), quarter >> 2, (base + 0.5).floor() as i32, &c);
            } else {
                let base = if (m.sx - m.sy).abs() < 1e-4 { (base + 0.5).floor() } else { base };
                self.stamp(&self.res.fonts.draw(s.0, s.1, [l.size * m.sx, px, at, base], Some(q)), 0, 0, &c);
            }
        }
    }
}
