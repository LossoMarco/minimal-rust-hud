//! Caratteri senza librerie di sistema: impagina una riga e trasforma i contorni in punti più o meno coperti.
//! Se un segno manca nei quattro caratteri incorporati (cirillico, giapponese, cinese) lo si cerca fra quelli installati.
use crate::gfx::{Font, FONTS};
use std::{cell::RefCell, collections::{HashMap, HashSet}, path::{Path, PathBuf}, rc::Rc};
use ttf_parser::{gpos::{PairAdjustment, PositioningSubtable}, gsub::SubstitutionSubtable, Face, GlyphId, OutlineBuilder, Tag};

struct One { f: Face<'static>, unit: f32, tnum: Vec<(u16, u16)> }
impl One {
    fn new(data: &'static [u8], i: u32) -> Option<One> {
        let f = Face::parse(data, i).ok()?;
        Some(One { unit: f.units_per_em() as f32, tnum: tabular(&f), f })
    }
}
/// Cifre a larghezza fissa: quale segno prende il posto di quale.
fn tabular(f: &Face) -> Vec<(u16, u16)> {
    let Some(t) = f.tables().gsub else { return vec![] };
    let find = |id: GlyphId| t.features.into_iter().filter(|x| x.tag == Tag::from_bytes(b"tnum")).flat_map(|x| x.lookup_indices).filter_map(|i| t.lookups.get(i)).flat_map(|l| l.subtables.into_iter::<SubstitutionSubtable>()).find_map(|s| match s {
        SubstitutionSubtable::Single(s) => { use ttf_parser::gsub::SingleSubstitution::*; match s { Format1 { coverage, delta } => coverage.get(id).map(|_| id.0.wrapping_add_signed(delta)), Format2 { coverage, substitutes } => substitutes.get(coverage.get(id)?).map(|x| x.0) } }
        _ => None,
    });
    ('!'..='~').filter_map(|c| f.glyph_index(c)).filter_map(|g| Some((g.0, find(g)?))).collect()
}

/// Quanto si avvicinano due segni come A e V, nelle unità del carattere.
fn kern(f: &Face, a: GlyphId, b: GlyphId) -> i16 {
    let Some(t) = f.tables().gpos else { return 0 };
    t.features.into_iter().filter(|x| x.tag == Tag::from_bytes(b"kern")).flat_map(|x| x.lookup_indices).filter_map(|i| t.lookups.get(i)).flat_map(|l| l.subtables.into_iter::<PositioningSubtable>()).find_map(|s| {
        let PositioningSubtable::Pair(p) = s else { return None };
        let i = p.coverage().get(a)?;
        match p { PairAdjustment::Format1 { sets, .. } => sets.get(i)?.get(b), PairAdjustment::Format2 { classes, matrix, .. } => matrix.get((classes.0.get(a), classes.1.get(b))) }.map(|v| v.0.x_advance)
    }).unwrap_or(0)
}

/// Un segno impaginato: carattere, numero, distanza dall'inizio della riga.
type Spot = (usize, u16, f32);
#[derive(Clone)]
pub struct Line { pub spots: Rc<Vec<Spot>>, pub size: f32 }
/// Un segno già disegnato: angolo rispetto al punto di scrittura, larghezza, quanto è coperto ogni punto.
pub struct Bits { pub x: i32, pub y: i32, pub w: usize, pub cover: Vec<u8> }

pub struct Fonts {
    faces: RefCell<Vec<Rc<One>>>,
    /// Caratteri installati, dal più adatto, per la lingua in uso; segni che non ha nessuno.
    others: RefCell<Option<(&'static str, Vec<PathBuf>)>>,
    missing: RefCell<HashSet<char>>,
    bits: RefCell<HashMap<(usize, u16, u32, u8), Rc<Bits>>>,
}
impl Fonts {
    pub fn new() -> crate::sys::Result<Fonts> {
        let faces = FONTS.iter().map(|f| Rc::new(One::new(f, 0).expect("carattere incorporato"))).collect();
        Ok(Fonts { faces: RefCell::new(faces), others: Default::default(), missing: Default::default(), bits: Default::default() })
    }
    /// Il primo carattere che ha questo segno: quello chiesto, poi quelli di riserva già aperti, poi gli altri installati.
    fn find(&self, c: char, main: usize) -> Option<(usize, GlyphId)> {
        let faces = self.faces.borrow();
        if let Some(g) = faces[main].f.glyph_index(c) { return Some((main, g)) }
        if c.is_control() || self.missing.borrow().contains(&c) { return None }
        let lang = crate::lang::code();
        let mut o = self.others.borrow_mut();
        // Cinese e giapponese scrivono diversamente gli stessi segni: cambiando lingua si ricomincia.
        if o.as_ref().is_none_or(|x| x.0 != lang) { *o = Some((lang, installed(lang))) }
        else if let Some(x) = (FONTS.len()..faces.len()).rev().find_map(|i| Some((i, faces[i].f.glyph_index(c)?))) { return Some(x) }
        drop(faces);
        let list = &mut o.as_mut()?.1;
        for (i, p) in list.iter().enumerate() {
            let Some(f) = open(p, lang) else { continue };
            let Some(g) = f.f.glyph_index(c) else { continue };
            list.remove(i);
            self.faces.borrow_mut().push(Rc::new(f));
            return Some((self.faces.borrow().len() - 1, g));
        }
        self.missing.borrow_mut().insert(c);
        None
    }
    /// Impagina una riga; restituisce anche la larghezza.
    pub fn line(&self, s: &str, f: Font, size: f32) -> crate::sys::Result<(Line, f32)> {
        let (main, sp) = (f as usize, f.spacing(size));
        let (mut x, mut spots): (f32, Vec<Spot>) = (0.0, vec![]);
        for c in s.chars() {
            let (i, g) = self.find(c, main).unwrap_or((main, GlyphId(0)));
            let o = self.faces.borrow()[i].clone();
            // Cifre a larghezza fissa, così i numeri non ballano; sui numeri giganti invece si avvicinano le coppie, come fa DirectWrite.
            let g = if size < 100.0 { o.tnum.iter().find(|t| t.0 == g.0).map_or(g, |t| GlyphId(t.1)) } else { g };
            if let Some(p) = spots.last().filter(|p| p.0 == i && size >= 100.0) { x += kern(&o.f, GlyphId(p.1), g) as f32 * size / o.unit }
            spots.push((i, g.0, x));
            x += o.f.glyph_hor_advance(g).unwrap_or(0) as f32 * size / o.unit + sp;
        }
        Ok((Line { spots: Rc::new(spots), size }, x - sp))
    }
    /// Il segno disegnato a `px` punti di altezza, spostato a destra di `quarter` quarti di punto. Quelli piccoli si tengono da parte.
    pub fn bits(&self, (face, id, _): Spot, px: f32, quarter: u8) -> Rc<Bits> {
        let key = (face, id, (px * 64.0) as u32, quarter);
        if let Some(b) = self.bits.borrow().get(&key) { return b.clone() }
        let b = Rc::new(self.draw(face, id, [px, px, quarter as f32 / 4.0, 0.0], None));
        if px < 90.0 {
            let mut all = self.bits.borrow_mut();
            if all.len() > 3000 { all.clear() }
            all.insert(key, b.clone());
        }
        b
    }
    /// Il segno con scala e spostamento qualsiasi; `inside` è la parte che serve (sinistra, alto, destra, basso).
    pub fn draw(&self, face: usize, id: u16, [sx, sy, dx, dy]: [f32; 4], inside: Option<[i32; 4]>) -> Bits {
        let o = self.faces.borrow()[face].clone();
        let mut p = Outline { k: (sx / o.unit, sy / o.unit), d: (dx, dy), at: (0.0, 0.0), from: (0.0, 0.0), pts: vec![] };
        o.f.outline_glyph(GlyphId(id), &mut p);
        fill(&p.pts, inside)
    }
}

/// Cartelle dove i sistemi tengono i caratteri, e quali provare per primi: senza grazie, in grassetto, della lingua giusta.
fn installed(lang: &str) -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let mut dirs: Vec<(PathBuf, u32)> = ["/usr/share/fonts", "/usr/local/share/fonts", "/run/current-system/sw/share/X11/fonts"].map(PathBuf::from).into_iter().chain([home.join(".local/share/fonts"), home.join(".fonts")]).map(|d| (d, 0)).collect();
    let mut all = vec![];
    while let Some((d, depth)) = dirs.pop() {
        for f in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = f.path();
            if p.is_dir() { if depth < 6 { dirs.push((p, depth + 1)) } }
            else if p.extension().is_some_and(|e| ["ttf", "otf", "ttc"].iter().any(|x| e.eq_ignore_ascii_case(x))) { all.push((score(&p, lang), p)) }
        }
    }
    all.sort();
    all.into_iter().map(|x| x.1).collect()
}
fn score(p: &Path, lang: &str) -> u32 {
    let n = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase().replace(['-', '_', ' '], "");
    let asia: &[&str] = match lang {
        "ja" => &["notosansjp", "notosanscjkjp", "notosanscjk", "sourcehansansjp", "sourcehansans", "ipaexg", "ipag", "takaogothic", "vlgothic", "droidsansfallback", "wqy"],
        "zh-CN" => &["notosanssc", "notosanscjksc", "notosanscjk", "sourcehansanscn", "sourcehansanssc", "sourcehansans", "wqymicrohei", "wqyzenhei", "droidsansfallback"],
        _ => &[],
    };
    let west = ["notosans", "opensans", "inter", "roboto", "ubuntu", "cantarell", "dejavusans", "liberationsans", "freesans"];
    let weight = if n.contains("bold") && !n.contains("extrabold") && !n.contains("semibold") { 0 } else if n.contains("medium") || n.contains("semibold") { 1 } else if n.contains("regular") || !n.contains("light") && !n.contains("thin") && !n.contains("black") { 2 } else { 4 };
    let odd = ["italic", "oblique", "mono", "serif", "condensed", "symbol", "emoji", "math"].iter().any(|w| n.contains(w)) as u32 * 1000;
    let family = asia.iter().position(|a| n.starts_with(a)).or_else(|| west.iter().position(|a| n.starts_with(a)).map(|i| i + 20)).unwrap_or(50) as u32;
    odd + family * 10 + weight
}
/// Il file resta mappato, non copiato: si leggono solo le pagine dei segni usati.
#[cfg(unix)]
fn load(p: &Path) -> Option<&'static [u8]> {
    use std::os::fd::AsRawFd;
    let f = std::fs::File::open(p).ok()?;
    let n = f.metadata().ok()?.len() as usize;
    if n == 0 { return None }
    unsafe {
        let m = libc::mmap(std::ptr::null_mut(), n, libc::PROT_READ, libc::MAP_PRIVATE, f.as_raw_fd(), 0);
        (m != libc::MAP_FAILED).then(|| std::slice::from_raw_parts(m as *const u8, n))
    }
}
#[cfg(not(unix))]
fn load(p: &Path) -> Option<&'static [u8]> { std::fs::read(p).ok().map(|v| &*v.leak()) }
/// Una raccolta (`.ttc`) contiene le varianti dei vari paesi: si prende quella della lingua.
fn open(p: &Path, lang: &str) -> Option<One> {
    let data = load(p)?;
    let n = ttf_parser::fonts_in_collection(data).unwrap_or(1);
    let want = match lang { "ja" => " JP", "zh-CN" => " SC", _ => "" };
    let named = |i: &u32| Face::parse(data, *i).is_ok_and(|f| f.names().into_iter().any(|x| x.name_id == 1 && x.to_string().is_some_and(|s| s.contains(want) && !s.contains("Mono"))));
    One::new(data, if n > 1 && !want.is_empty() { (0..n).find(named).unwrap_or(0) } else { 0 })
}

/// Contorno di un segno, ridotto a tratti dritti, già in punti dello schermo.
struct Outline { k: (f32, f32), d: (f32, f32), at: (f32, f32), from: (f32, f32), pts: Vec<[(f32, f32); 2]> }
impl Outline {
    fn p(&self, x: f32, y: f32) -> (f32, f32) { (x * self.k.0 + self.d.0, -y * self.k.1 + self.d.1) }
    fn to(&mut self, p: (f32, f32)) { self.pts.push([self.at, p]); self.at = p }
    fn bend(&mut self, n: f32, f: impl Fn(f32) -> (f32, f32)) { let n = (n.sqrt() * 1.2).ceil().clamp(1.0, 40.0) as i32; for i in 1..=n { self.to(f(i as f32 / n as f32)) } }
}
fn far(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 { (a.0 - 2.0 * b.0 + c.0).abs() + (a.1 - 2.0 * b.1 + c.1).abs() }
impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) { self.at = self.p(x, y); self.from = self.at }
    fn line_to(&mut self, x: f32, y: f32) { let p = self.p(x, y); self.to(p) }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b, c) = (self.at, self.p(x1, y1), self.p(x, y));
        self.bend(far(a, b, c), |t| { let u = 1.0 - t; (u * u * a.0 + 2.0 * u * t * b.0 + t * t * c.0, u * u * a.1 + 2.0 * u * t * b.1 + t * t * c.1) })
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c, d) = (self.at, self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        let w = |t: f32| { let u = 1.0 - t; [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t] };
        self.bend(far(a, b, c).max(far(b, c, d)) * 2.0, |t| { let w = w(t); (w[0] * a.0 + w[1] * b.0 + w[2] * c.0 + w[3] * d.0, w[0] * a.1 + w[1] * b.1 + w[2] * c.1 + w[3] * d.1) })
    }
    fn close(&mut self) { if self.at != self.from { let p = self.from; self.to(p) } }
}

/// Riempie una figura chiusa fatta di tratti: ogni punto riceve la parte esatta della sua superficie che è coperta.
/// Ogni tratto lascia nella sua riga l'area alla sua destra; sommando da sinistra si ottiene la copertura.
pub fn fill(pts: &[[(f32, f32); 2]], inside: Option<[i32; 4]>) -> Bits {
    let (mut l, mut t, mut r, mut b) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in pts.iter().flatten() { l = l.min(p.0); t = t.min(p.1); r = r.max(p.0); b = b.max(p.1) }
    let none = Bits { x: 0, y: 0, w: 0, cover: vec![] };
    if !(l < r && t < b) || r - l > 1e5 || b - t > 1e5 { return none }
    let mut q = [l.floor() as i32, t.floor() as i32, r.ceil() as i32, b.ceil() as i32];
    if let Some(i) = inside { q = [q[0].max(i[0]), q[1].max(i[1]), q[2].min(i[2]), q[3].min(i[3])] }
    if q[0] >= q[2] || q[1] >= q[3] { return none }
    let (w, h, ox, oy) = ((q[2] - q[0]) as usize, (q[3] - q[1]) as usize, q[0] as f32, q[1] as f32);
    // Ogni riga ha un posto in più per ciò che resta a destra dell'ultimo punto.
    let mut a = vec![0f32; (w + 1) * h];
    let right = w as f32;
    let mut one = |p: (f32, f32), q: (f32, f32)| {
        if p.1 == q.1 { return }
        let (dir, p, q) = if p.1 < q.1 { (1.0, p, q) } else { (-1.0, q, p) };
        let slope = (q.0 - p.0) / (q.1 - p.1);
        let (y0, y1) = (p.1.max(0.0), q.1.min(h as f32));
        if y0 >= y1 { return }
        let mut x = p.0 + (y0 - p.1) * slope;
        for y in y0 as usize..(y1.ceil() as usize).min(h) {
            let dy = ((y + 1) as f32).min(y1) - (y as f32).max(y0);
            let next = x + slope * dy;
            let (d, x0, x1) = (dir * dy, x.min(next).clamp(0.0, right), x.max(next).clamp(0.0, right));
            x = next;
            let (i, row) = (x0 as usize, &mut a[y * (w + 1)..]);
            if i >= w { continue }
            let (x0f, end) = (x0.floor(), x1.ceil());
            if end <= x0f + 1.0 {
                let m = (x0 + x1) * 0.5 - x0f;
                row[i] += d * (1.0 - m);
                row[i + 1] += d * m;
            } else {
                let s = 1.0 / (x1 - x0);
                let first = 0.5 * s * (x0f + 1.0 - x0).powi(2);
                let last = 0.5 * s * (x1 - end + 1.0).powi(2);
                let n = (end - x0f) as usize;
                row[i] += d * first;
                if n == 2 { row[i + 1] += d * (1.0 - first - last) }
                else {
                    let second = s * (x0f + 1.5 - x0);
                    row[i + 1] += d * (second - first);
                    for k in 2..n - 1 { row[i + k] += d * s }
                    let before = second + (n as f32 - 3.0) * s;
                    row[i + n - 1] += d * (1.0 - before - last);
                }
                row[i + n] += d * last;
            }
        }
    };
    for [p, q] in pts { one((p.0 - ox, p.1 - oy), (q.0 - ox, q.1 - oy)) }
    let mut cover = Vec::with_capacity(w * h);
    for row in a.chunks_exact(w + 1) { let mut s = 0.0; for v in &row[..w] { s += v; cover.push((f32::abs(s).min(1.0) * 255.0 + 0.5) as u8) } }
    Bits { x: q[0], y: q[1], w, cover }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn superfici_esatte() {
        let quad = |l: f32, t: f32, r: f32, b: f32| [[(l, t), (r, t)], [(r, t), (r, b)], [(r, b), (l, b)], [(l, b), (l, t)]];
        let b = fill(&quad(1.25, 1.5, 3.5, 3.0), None);
        assert_eq!((b.x, b.y, b.w), (1, 1, 3));
        assert_eq!(b.cover, [96, 128, 64, 191, 255, 128]);
        // Una parte sola: a sinistra di ciò che serve la figura conta lo stesso.
        let b = fill(&quad(-50.0, -50.0, 50.0, 50.0), Some([0, 0, 2, 2]));
        assert_eq!((b.w, b.cover), (2, vec![255; 4]));
        // Triangolo: metà della superficie.
        let b = fill(&[[(0.0, 0.0), (64.0, 64.0)], [(64.0, 64.0), (0.0, 64.0)], [(0.0, 64.0), (0.0, 0.0)]], None);
        let sum = b.cover.iter().map(|c| *c as f32 / 255.0).sum::<f32>();
        assert!((sum - 2048.0).abs() < 4.0, "{sum}");
        for s in [0.3f32, 7.7, 33.0] { let b = fill(&[[(0.2, 0.1), (s, 9.4)], [(s, 9.4), (-3.0, 5.0)], [(-3.0, 5.0), (0.2, 0.1)]], Some([-2, 0, 20, 7])); assert!(b.cover.len() <= 22 * 7) }
    }
    /// In Windows si confrontano le larghezze con quelle di DirectWrite, per tutti i testi nei caratteri incorporati.
    #[test]
    #[cfg(windows)]
    fn come_directwrite() {
        let (a, b) = (Fonts::new().unwrap(), crate::sys::canvas::Fonts::new().unwrap());
        let mut worst = [(0.0f32, String::new()), (0.0f32, String::new())];
        for l in 0..9 {
            crate::lang::set(l);
            for s in crate::lang::all(l).iter().copied().chain(["142", "0123456789", "AVATAR To 47,5 °C", "RTX 5070 · 96% · 221 W"]) {
                // Più grandi si scrivono solo numeri, e nessun testo con legature.
                for f in [Font::Bold, Font::Wide, Font::FMed, Font::FBold] { for size in [11.0, 24.5, 130.0] {
                    if size > 100.0 && s.contains('f') { continue }
                    let (x, y) = (a.line(s, f, size).unwrap().1, b.line(s, f, size).unwrap().1);
                    let d = (x - y).abs() / size;
                    let w = &mut worst[(size > 100.0) as usize];
                    if d > w.0 { *w = (d, format!("{s:?} {} {size}: {x} invece di {y}", f as usize)) }
                } }
            }
        }
        println!("differenza maggiore: {worst:?}");
        assert!(worst.iter().all(|w| w.0 < 0.02), "{worst:?}");
    }
}
