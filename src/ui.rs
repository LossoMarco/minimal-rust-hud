//! I due temi (Blocchi e Capsula) in tre stadi: compatta, espansa, pannello.
use crate::config::*;
use crate::gfx::{Al, Font, Gfx};
use crate::lang::{code, decimal, nth, tr, K, LANGS};
use crate::sensors::Data;
use crate::session::{History, Summary};
use std::collections::VecDeque;
use windows::{core::HSTRING, Win32::{Foundation::SYSTEMTIME, Globalization::GetDateFormatEx}};
use windows_numerics::Vector2;
use Theme::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Toggle(usize), Theme(Theme), Pick(usize), Preset(usize), Point(usize), Slide(usize), Row, MinMax, Startup, Lang, Run(usize), Key(usize), OnlyGame, Admin, Driver }
pub type Hit = ([f32; 4], Act);

/// Scorciatoia in attesa dei tasti nuovi: quale, secondi rimasti, combinazione appena rifiutata perché già di un altro comando.
#[derive(Clone, Copy)]
pub struct Capture { pub slot: usize, pub left: u32, pub taken: Option<Key> }

pub struct View<'a> {
    pub cfg: &'a Config, pub d: &'a Data, pub hist: &'a History,
    pub ses: Option<&'a Summary>, pub live: bool,
    pub note: Option<(&'a str, Act)>, pub busy_keys: &'a [Key], pub capture: Option<Capture>, pub auto: bool,
    pub hover: Option<Act>, pub focus: Option<usize>,
}

// ---------- colore ----------
fn lum(c: u32) -> f32 {
    let f = |s: u32| { let v = (c >> s & 255) as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0)
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let f = |s: u32| (((a >> s & 255) as f32 * (1.0 - t) + (b >> s & 255) as f32 * t).round() as u32) << s;
    f(16) | f(8) | f(0)
}
/// Luminosità a cui testo #111 e bianco si leggono allo stesso modo (4,3:1).
const MID: f32 = 0.193;
/// Testo nero o bianco, quello che si legge meglio su `c`: vale per qualsiasi colore scelto.
pub fn ink(c: u32) -> u32 { if lum(c) > MID { 0x111111 } else { 0xffffff } }
/// Testo e alone su uno sfondo `c` trasparente al `clear`%. Da metà in poi conta più il gioco che lo sfondo:
/// il testo scuro diventa del colore della tessera con bordo scuro, leggibile su qualsiasi scena.
fn face(c: u32, clear: u32) -> (u32, (u32, f32)) {
    let (t, h) = if clear >= 50 && lum(c) > MID { (c, 0x111111) } else { (ink(c), c) };
    (t, (h, clear as f32 / 100.0 * 0.6))
}
fn tint(c: u32) -> u32 { if lum(c) > MID { mix(c, 0xffffff, 0.55) } else { mix(c, 0, 0.45) } }
/// Ombra sotto i grafici: più scura ma anche più satura, così il colore non si spegne.
fn shade(c: u32) -> u32 {
    if lum(c) <= MID { return mix(c, 0xffffff, 0.16) }
    let ch = [16, 8, 0].map(|s| (c >> s & 255) as f32);
    let (hi, lo) = (ch[0].max(ch[1]).max(ch[2]), ch[0].min(ch[1]).min(ch[2]));
    let k = 0.82 + 0.12 * ((hi - lo) / hi * 2.5).min(1.0);
    ch.iter().fold(0, |a, v| a << 8 | ((hi - (hi - v) * 1.25) * k).clamp(0.0, 255.0) as u32)
}

// ---------- testo ----------
fn n0(v: Option<f32>) -> String { v.map(|x| format!("{x:.0}")).unwrap_or("–".into()) }
/// Con un decimale: solo per il dato principale di RAM e VRAM.
fn n1(v: Option<f32>) -> String { v.map(|x| decimal(format!("{x:.1}"))).unwrap_or("–".into()) }
fn with(v: Option<f32>, unit: &str) -> Option<String> { v.map(|x| format!("{x:.0}{unit}")) }
fn ratio(a: Option<f32>, b: Option<f32>) -> Option<f32> { Some(a? / b?) }
fn dur(s: u32) -> String {
    match (s / 3600, s / 60 % 60) { (0, 0) => format!("{s} s"), (0, m) => format!("{m} min"), (h, m) => format!("{h} h {m} min") }
}

// ---------- orologio ----------
/// Al posto del colore: l'orologio si disegna a parte.
const CLOCK: usize = usize::MAX;
/// Data nella lingua scelta, nel formato di Windows ("ddd", "dddd d MMMM"…).
fn date(d: &Data, fmt: &str) -> String {
    let mut b = [0u16; 80];
    let n = unsafe { GetDateFormatEx(&HSTRING::from(code()), Default::default(), Some(&d.time), &HSTRING::from(fmt), Some(&mut b), None) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize]).trim_end_matches('.').to_string()
}
fn hms(t: &SYSTEMTIME, secs: bool) -> String { if secs { format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond) } else { format!("{:02}:{:02}", t.wHour, t.wMinute) } }
/// Larghezza di una paletta, spazio tra due palette e tra due coppie, per palette alte `h`.
fn flap(h: f32) -> (f32, f32, f32) { ((h * 0.64).round(), (h * 0.05).round().max(1.0), (h * 0.2).round()) }
fn flaps_w(secs: bool, h: f32) -> f32 {
    let ((w, gap, sep), n) = (flap(h), if secs { 3.0 } else { 2.0 });
    n * (w * 2.0 + gap) + (n - 1.0) * sep
}
fn contrast(a: u32, b: u32) -> f32 { let (x, y) = (lum(a).max(lum(b)), lum(a).min(lum(b))); (x + 0.05) / (y + 0.05) }
/// Le due metà di una paletta: stesso colore dello sfondo `c`, appena più scure o più chiare, purché le cifre si leggano sempre.
fn flap_tones(c: u32) -> [u32; 2] {
    let (near, far) = if lum(c) > MID { (0, 0xffffff) } else { (0xffffff, 0) };
    let k = if near == 0 { [0.2, 0.11] } else { [0.09, 0.17] };
    let v = k.map(|k| mix(c, near, k));
    if v.iter().all(|x| contrast(*x, ink(c)) >= 4.5) { v } else { [mix(c, far, 0.28), mix(c, far, 0.16)] }
}
/// L'ora su palette ribaltabili, come nei tabelloni Solari di stazioni e aeroporti: ogni cifra è divisa a metà dal perno.
/// Quando cambia, la metà sopra con la cifra vecchia cade sul perno e scopre quella nuova.
/// `c` è lo sfondo che c'è dietro, `t` il colore delle cifre, `a` l'opacità delle palette.
fn flaps(g: &Gfx, d: &Data, secs: bool, x: f32, y: f32, h: f32, cfg: &Config, c: u32, t: u32, a: f32) {
    let (w, gap, sep) = flap(h);
    let font = if cfg.theme == Blocchi { Font::Bold } else { Font::FBold };
    let (size, mid, cut, tones) = (h * 0.86, y + h / 2.0, (h / 26.0).max(1.5), flap_tones(c));
    let (new, old) = (hms(&d.time, secs), hms(&d.old, secs));
    g.clock.set([x - 2.0, y - 2.0, flaps_w(secs, h) + 4.0, h + 4.0]);
    // Cade accelerando, come per il suo peso: da 1 (in alto) a 0 (di taglio) a -1 (in basso).
    let turn = ((1.0 - d.flip).powf(1.7) * std::f32::consts::PI).cos();
    let mut x = x;
    for (n, o) in new.chars().zip(old.chars()) {
        if n == ':' { x += sep - gap; continue }
        // Mezza paletta: `side` 0 sopra e 1 sotto, visibile solo tra `from` e `to` (frazioni della sua altezza, dal perno in fuori).
        let half = |ch: char, side: usize, from: f32, to: f32, dark: f32| {
            if to - from < 0.01 { return }
            let (s, edge) = if side == 0 { (-1.0, mid - cut / 2.0) } else { (1.0, mid + cut / 2.0) };
            let (p, q) = (edge + s * from * (h - cut) / 2.0, edge + s * to * (h - cut) / 2.0);
            g.clip([x, p.min(q), w, (p - q).abs()], || {
                g.rect_a(x, y, w, h, mix(tones[side], 0, dark), a);
                g.text(ch.encode_utf8(&mut [0; 4]), x + w / 2.0, mid + size * 0.345, font, size, t, 1.0, Al::C);
            });
        };
        if n == o || d.flip <= 0.0 { half(n, 0, 0.0, 1.0, 0.0); half(n, 1, 0.0, 1.0, 0.0) } else {
            // Ferme dietro: sopra la cifra nuova, sotto la vecchia; si disegna solo ciò che la paletta in movimento non copre.
            let (up, down) = (turn.max(0.0), (-turn).max(0.0));
            half(n, 0, up, 1.0, 0.0);
            half(o, 1, down, 1.0, 0.0);
            let (ch, side, k) = if turn > 0.0 { (o, 0, up) } else { (n, 1, down) };
            let edge = if side == 0 { mid - cut / 2.0 } else { mid + cut / 2.0 };
            if k > 0.02 { g.squash(edge, k, || half(ch, side, 0.0, 1.0, (1.0 - k) * 0.3)) }
        }
        x += w + gap;
    }
}

struct Item { label: &'static str, val: String, mm: String, frac: Option<f32>, comp: usize }
fn items(cfg: &Config, d: &Data) -> Vec<Item> {
    let it = |label, val, frac, comp| Item { label, val, mm: String::new(), frac, comp };
    let (g, c) = (d.gpu_u.map(|x| x / 100.0), d.cpu_u.map(|x| x / 100.0));
    let deg = |v: Option<f32>| v.map(|x| format!("{x:.0}°")).unwrap_or("–".into());
    let pct = |v: Option<f32>| v.map(|x| format!("{x:.0}%")).unwrap_or("–".into());
    let all = [
        it("FPS", n0(d.fps), None, FPS), it("GPU", deg(d.gpu_t), g, GPU), it("GPU", pct(d.gpu_u), g, GPU), it("VRAM", n1(d.vram), ratio(d.vram, d.vram_tot), GPU), it("CPU", deg(d.cpu_t), c, CPU),
        it("CPU", pct(d.cpu_u), c, CPU), it("RAM", n1(d.ram), ratio(d.ram, d.ram_tot), RAM), it("Watt", n0(d.watt()), None, WATT), it("", hms(&d.time, false), None, CLOCK),
    ];
    all.into_iter().enumerate().filter(|(i, _)| cfg.show[*i]).map(|(i, mut x)| {
        if let (true, Some((lo, hi))) = (cfg.show_mm(), d.mm.get(i).copied().flatten()) { x.mm = format!("{lo:.0}/{hi:.0}") }
        x
    }).collect()
}
/// Cambia solo quando cambia qualcosa di visibile: se è uguale non si ridisegna.
pub fn compact_key(cfg: &Config, d: &Data) -> String {
    items(cfg, d).iter().map(|i| format!("{}{} {} {:.0};", i.label, i.val, i.mm, i.frac.unwrap_or(0.0) * 100.0)).collect()
}

// ---------- compatta ----------
/// Larghezza delle tessere: più ampia quando ci sono minimo e massimo.
fn tw(cfg: &Config) -> f32 { if cfg.show_mm() { 216.0 } else { 168.0 } }
const TH: f32 = 48.0;
fn pill_w(g: &Gfx, i: &Item) -> f32 {
    let mm = g.width(&i.mm, Font::FMed, 13.0);
    match i.label {
        _ if i.comp == CLOCK => flaps_w(false, 36.0),
        "FPS" | "Watt" => g.width(&i.val, Font::FBold, 27.0) + 6.0 + g.width(if i.label == "FPS" { "fps" } else { "W" }, Font::FMed, 15.0).max(mm),
        l => 53.0 + g.width(l, Font::FMed, 15.0).max(mm),
    }
}
pub fn compact_size(g: &Gfx, cfg: &Config, d: &Data) -> (f32, f32) {
    let it = items(cfg, d);
    if it.is_empty() { return (0.0, 0.0) }
    let n = it.len() as f32;
    match cfg.theme {
        Blocchi if cfg.row => (tw(cfg) * n, TH),
        Blocchi => (tw(cfg), TH * n),
        Capsula => ((it.iter().map(|i| pill_w(g, i)).sum::<f32>() + 24.0 * (n - 1.0) + 50.0).ceil(), 60.0),
    }
}
pub fn compact(g: &Gfx, cfg: &Config, d: &Data) {
    let p = cfg.palette();
    let a = 1.0 - cfg.clear as f32 / 100.0;
    let it = items(cfg, d);
    if cfg.theme == Blocchi {
        let tw = tw(cfg);
        for (k, i) in it.iter().enumerate() {
            let (x, y) = if cfg.row { (tw * k as f32, 0.0) } else { (0.0, TH * k as f32) };
            if i.comp == CLOCK {
                let (t, halo) = face(p[BG], cfg.clear);
                g.rect_a(x, y, tw, TH, p[BG], a);
                g.halo.set(halo);
                let fw = flaps_w(false, 36.0);
                let (day, room) = (date(d, "ddd").to_uppercase(), tw - 24.0 - fw - 6.0);
                g.text(&day, x + 12.0, y + 29.5, Font::Bold, 15.0 * (room / g.width(&day, Font::Bold, 15.0).max(1.0)).min(1.0), t, 1.0, Al::L);
                flaps(g, d, false, x + tw - 12.0 - fw, y + 6.0, 36.0, cfg, p[BG], t, a);
                continue;
            }
            let c = p[i.comp];
            // Pieno e vuoto affiancati, non sovrapposti: così la trasparenza è uniforme.
            let full = i.frac.map_or(tw, |f| (tw * f.clamp(0.0, 1.0)).round());
            g.rect_a(x, y, full, TH, c, a);
            g.rect_a(x + full, y, tw - full, TH, tint(c), a);
            let (t, halo) = face(c, cfg.clear);
            g.halo.set(halo);
            let lw = g.text(i.label, x + 12.0, y + 29.5, Font::Bold, 15.0, t, 1.0, Al::L);
            let vw = g.text(&i.val, x + tw - 12.0, y + 33.0, Font::Wide, 25.0, t, 1.0, Al::R);
            if !i.mm.is_empty() {
                // Accanto al numero; se i valori sono lunghi si stringe invece di toccare l'etichetta.
                let (w, room) = (g.width(&i.mm, Font::Bold, 13.0), tw - 24.0 - lw - vw - 16.0);
                g.text(&i.mm, x + tw - 12.0 - vw - 8.0, y + 33.0, Font::Bold, 13.0 * (room / w).min(1.0), t, 1.0, Al::R);
            }
        }
        g.halo.set((0, 0.0));
        return;
    }
    let (w, h) = compact_size(g, cfg, d);
    let (t, halo) = face(p[BG], cfg.clear);
    g.rrect(0.0, 0.0, w, h, 30.0, p[BG], 0.88 * a);
    g.halo.set(halo);
    let mut x = 26.0;
    for i in &it {
        let wd = pill_w(g, i);
        if i.comp == CLOCK { flaps(g, d, false, x, 12.0, 36.0, cfg, p[BG], t, a) }
        else if i.label == "FPS" || i.label == "Watt" {
            let n = g.text(&i.val, x, 39.5, Font::FBold, 27.0, if i.comp == WATT { p[WATT] } else { t }, 1.0, Al::L);
            let (u, ux) = (if i.label == "FPS" { "fps" } else { "W" }, x + n + 6.0);
            g.text(u, ux, if i.mm.is_empty() { 39.5 } else { 25.0 }, Font::FMed, 15.0, t, 1.0, Al::L);
            if !i.mm.is_empty() { g.text(&i.mm, ux, 41.5, Font::FMed, 13.0, t, 1.0, Al::L); }
        } else {
            g.ring(x + 22.0, 30.0, 19.5, 4.0, i.frac.unwrap_or(0.0), p[i.comp], t);
            g.text(&i.val, x + 22.5, 35.0, Font::FBold, 14.0, t, 1.0, Al::C);
            g.text(i.label, x + 53.0, if i.mm.is_empty() { 35.5 } else { 27.0 }, Font::FMed, 15.0, t, 1.0, Al::L);
            if !i.mm.is_empty() { g.text(&i.mm, x + 53.0, 43.5, Font::FMed, 13.0, t, 1.0, Al::L); }
        }
        x += wd + 24.0;
    }
    g.halo.set((0, 0.0));
}

// ---------- pezzi comuni ----------
fn points(q: &[f32], n: usize, x: f32, y: f32, w: f32, h: f32, lo: f32, hi: f32) -> Vec<Vector2> {
    let start = q.iter().rposition(|v| v.is_nan()).map_or(0, |i| i + 1);
    let q = &q[start..];
    let off = n.saturating_sub(q.len());
    q.iter().enumerate().map(|(i, v)| Vector2 { x: x + w * (off + i) as f32 / (n - 1).max(1) as f32, y: y + h - (v.clamp(lo, hi) - lo) / (hi - lo) * h }).collect()
}
fn live_chart(g: &Gfx, q: &VecDeque<f32>, r: [f32; 4], range: (f32, f32), line: (u32, f32), fill: (u32, f32)) {
    let v: Vec<f32> = q.iter().copied().collect();
    g.curve(&points(&v, 60, r[0], r[1], r[2], r[3], range.0, range.1), r[1] + r[3], line, Some(fill));
}
/// Scala per gli FPS: segue i valori senza ingigantire le piccole variazioni.
fn fps_range(v: impl Iterator<Item = f32> + Clone) -> (f32, f32) {
    let v = v.filter(|x| !x.is_nan());
    let (lo, hi) = (v.clone().fold(f32::MAX, f32::min), v.fold(0.0, f32::max));
    if hi == 0.0 { return (0.0, 60.0) }
    ((lo - (hi - lo).max(hi * 0.2)).max(0.0), hi + (hi * 0.05).max(4.0))
}
struct Block<'a> { title: &'a str, big: String, det: Vec<String>, comp: usize, q: &'a VecDeque<f32>, range: (f32, f32) }
fn blocks<'a>(v: &'a View) -> [Block<'a>; 4] {
    let d = v.d;
    let l = |x: Vec<Option<String>>| x.into_iter().flatten().collect::<Vec<_>>();
    [
        Block { title: "FPS", big: n0(d.fps), det: l(vec![with(d.low, "").map(|x| format!("{} {x}", tr(K::Low))), with(d.fps.map(|f| 1000.0 / f), " ms")]), comp: FPS, q: &v.hist.fps, range: fps_range(v.hist.fps.iter().copied()) },
        Block { title: &d.gpu_name, big: with(d.gpu_u, "%").unwrap_or("–".into()), det: l(vec![with(d.gpu_t, "°"), with(d.gpu_w, " W"), with(d.vram, " GB")]), comp: GPU, q: &v.hist.gpu, range: (0.0, 104.0) },
        Block { title: &d.cpu_name, big: with(d.cpu_u, "%").unwrap_or("–".into()), det: l(vec![with(d.cpu_t, "°"), with(d.cpu_w, " W"), with(d.cpu_ghz.map(|x| x * 1000.0), " MHz")]), comp: CPU, q: &v.hist.cpu, range: (0.0, 104.0) },
        Block { title: "RAM", big: n1(d.ram), det: l(vec![with(d.ram_tot, " GB").map(|x| format!("{} {x}", tr(K::Of)))]), comp: RAM, q: &v.hist.ram, range: (0.0, d.ram_tot.unwrap_or(32.0)) },
    ]
}
fn draw_block(g: &Gfx, b: &Block, c: u32, r: [f32; 4], size: f32, ch: f32, clear: u32) {
    let [x, y, w, h] = r;
    let (a, (t, halo)) = (1.0 - clear as f32 / 100.0, face(c, clear));
    g.halo.set(halo);
    g.rect_a(x, y, w, h, c, a);
    live_chart(g, b.q, [x, y + h - ch, w, ch], b.range, (t, 2.5), (shade(c), a));
    g.text(b.title, x + 20.0, y + 32.0, Font::Bold, 16.0, t, 1.0, Al::L);
    let base = y + 46.0 + size * 0.7;
    g.text(&b.big, x + 19.0, base, Font::Wide, size, t, 1.0, Al::L);
    let mut dx = x + 20.0;
    for s in &b.det { dx += g.text(s, dx, base + 27.0, Font::Bold, 16.0, t, 1.0, Al::L) + 16.0 }
    g.halo.set((0, 0.0));
}
/// L'orologio come blocco: data in alto e palette larghe quanto il blocco, finché c'è posto in altezza.
fn clock_block(g: &Gfx, v: &View, [x, y, w, h]: [f32; 4], clear: u32) {
    let (p, a, day) = (v.cfg.palette(), 1.0 - clear as f32 / 100.0, date(v.d, "dddd d MMMM"));
    let (t, halo) = face(p[WATT], clear);
    g.halo.set(halo);
    g.rect_a(x, y, w, h, p[WATT], a);
    g.text(&day, x + 20.0, y + 32.0, Font::Bold, 16.0 * ((w - 40.0) / g.width(&day, Font::Bold, 16.0).max(1.0)).min(1.0), t, 1.0, Al::L);
    let fh = (30..=84).rev().map(|h| h as f32).find(|h| flaps_w(true, *h) <= w - 40.0).unwrap_or(30.0);
    flaps(g, v.d, true, x + 20.0, y + 48.0 + ((h - 68.0 - fh) / 2.0).round(), fh, v.cfg, p[WATT], t, a);
    g.halo.set((0, 0.0));
}
/// Le tre schede ad anello del tema Capsula: colore, valore nell'anello, frazione, righe di testo.
fn rings(v: &View) -> [(usize, String, f32, Vec<String>); 3] {
    let d = v.d;
    let l = |x: Vec<Option<String>>| x.into_iter().flatten().collect::<Vec<_>>();
    let ring = |t: Option<f32>, u: Option<f32>| with(t, "°").or(with(u, "%")).unwrap_or("–".into());
    [
        (GPU, ring(d.gpu_t, d.gpu_u), d.gpu_u.unwrap_or(0.0) / 100.0, l(vec![Some(format!("GPU {}", with(d.gpu_u, "%").unwrap_or_default())), with(d.gpu_w, " W"), with(d.vram, " GB")])),
        (CPU, ring(d.cpu_t, d.cpu_u), d.cpu_u.unwrap_or(0.0) / 100.0, l(vec![Some(format!("CPU {}", with(d.cpu_u, "%").unwrap_or_default())), with(d.cpu_w, " W"), with(d.cpu_ghz.map(|x| x * 1000.0), " MHz")])),
        (RAM, n1(d.ram), ratio(d.ram, d.ram_tot).unwrap_or(0.0), l(vec![with(ratio(d.ram, d.ram_tot).map(|x| x * 100.0), "%").map(|x| format!("RAM {x}")), with(d.ram_tot, " GB").map(|x| format!("{} {x}", tr(K::Of)))])),
    ]
}

// ---------- espansa ----------
pub fn expanded_size(cfg: &Config) -> (f32, f32) { if cfg.theme == Blocchi { (if cfg.show[TIME] { 1515.0 } else { 1232.0 }, 264.0) } else { (640.0, if cfg.show[TIME] { 390.0 } else { 326.0 }) } }
pub fn expanded(g: &Gfx, v: &View) {
    let p = v.cfg.palette();
    if v.cfg.theme == Blocchi {
        let mut x = 0.0;
        for (i, b) in blocks(v).iter().enumerate() {
            let w = if i == 0 { 383.0 } else { 283.0 };
            draw_block(g, b, p[b.comp], [x, 0.0, w, 264.0], if i == 0 { 84.0 } else { 62.0 }, 100.0, v.cfg.clear);
            x += w;
        }
        if v.cfg.show[TIME] { clock_block(g, v, [x, 0.0, 283.0, 264.0], v.cfg.clear) }
        return;
    }
    let (t, halo) = face(p[BG], v.cfg.clear);
    g.rrect(0.0, 0.0, 640.0, expanded_size(v.cfg).1, 34.0, p[BG], 0.92 * (1.0 - v.cfg.clear as f32 / 100.0));
    g.halo.set(halo);
    let n = g.text(&n0(v.d.fps), 28.0, 74.0, Font::FBold, 64.0, t, 1.0, Al::L);
    g.text("fps", 28.0 + n + 9.0, 74.0, Font::FMed, 17.0, t, 1.0, Al::L);
    let mut x = 610.0;
    for (l, s) in [("GPU", with(v.d.gpu_mhz, " MHz")), (tr(K::Frame), with(v.d.fps.map(|f| 1000.0 / f), " ms")), (tr(K::Low), with(v.d.low, ""))] {
        let Some(s) = s else { continue };
        let w = g.width(&s, Font::FBold, 22.0).max(g.width(l, Font::FMed, 14.0));
        g.text(l, x - w, 46.0, Font::FMed, 14.0, t, 0.74, Al::L);
        g.text(&s, x - w, 73.0, Font::FBold, 22.0, t, 1.0, Al::L);
        x -= w + 28.0;
    }
    live_chart(g, &v.hist.fps, [30.0, 94.0, 580.0, 90.0], fps_range(v.hist.fps.iter().copied()), (p[FPS], 2.5), (p[FPS], 0.18));
    for (i, (c, val, f, rows)) in rings(v).iter().enumerate() {
        let x = 30.0 + 197.0 * i as f32;
        g.ring(x + 46.0, 252.0, 41.0, 7.5, *f, p[*c], t);
        g.text(val, x + 46.5, 261.0, Font::FBold, 25.0, t, 1.0, Al::C);
        let y0 = 257.0 - (rows.len() as f32 - 1.0) * 10.5;
        for (k, r) in rows.iter().enumerate() { g.text(r, x + 106.0, y0 + 21.0 * k as f32, if k == 0 { Font::FBold } else { Font::FMed }, 15.0, t, if k == 0 { 1.0 } else { 0.74 }, Al::L); }
    }
    if v.cfg.show[TIME] {
        g.text(&date(v.d, "dddd d MMMM"), 30.0, 350.0, Font::FBold, 19.0, t, 1.0, Al::L);
        flaps(g, v.d, true, 610.0 - flaps_w(true, 44.0), 322.0, 44.0, v.cfg, p[BG], t, 1.0 - v.cfg.clear as f32 / 100.0);
    }
    g.halo.set((0, 0.0));
}

// ---------- pannello ----------
pub const PANEL: (f32, f32) = (1280.0, 880.0);
pub const PANEL_MIN: (f32, f32) = (1120.0, 850.0);
pub const THUMB: f32 = 20.0;

struct Kit { body: Font, bold: Font, radius: f32, bg: u32, ink: u32, off: u32 }

struct P<'a> { g: &'a Gfx, v: &'a View<'a>, k: Kit, hits: Vec<Hit> }
impl P<'_> {
    /// Testo che si stringe quanto basta per stare in `w`: le lingue hanno parole più o meno lunghe.
    fn fit(&self, s: &str, x: f32, y: f32, w: f32, f: Font, size: f32, c: u32, a: f32, al: Al) -> f32 {
        let k = (w / self.g.width(s, f, size).max(1.0)).min(1.0);
        #[cfg(test)]
        assert!(k >= 0.7, "testo troppo lungo: {s} ({k:.2})");
        self.g.text(s, x, y, f, size * k, c, a, al)
    }
    fn title(&self, s: &str, x: f32, y: f32, w: f32) { self.fit(s, x, y, w, self.k.bold, 20.0, self.k.ink, 1.0, Al::L); }
    fn button(&mut self, s: &str, x: f32, y: f32, w: f32, on: bool, a: Act) {
        let k = &self.k;
        let mut c = if on { k.ink } else { k.off };
        if self.v.hover == Some(a) { c = mix(c, if on { k.bg } else { k.ink }, 0.14) }
        self.g.rrect(x, y, w, 44.0, k.radius, c, 1.0);
        self.fit(s, x + w / 2.0, y + 27.5, w - 14.0, k.bold, 15.0, ink(c), 1.0, Al::C);
        self.hits.push(([x, y, w, 44.0], a));
    }
    fn metrics(&mut self, x: f32, y: f32, w: f32) -> f32 {
        self.title(tr(K::Show), x, y + 16.0, w);
        let v = self.v;
        // Margini dei pulsanti ridotti finché le righe non bastano: due in Blocchi, tre in Capsula.
        let rows = if v.cfg.theme == Blocchi { 2 } else { 3 };
        let names = ["FPS", tr(K::GpuT), tr(K::GpuU), tr(K::Vram), tr(K::CpuT), tr(K::CpuU), "RAM", tr(K::Power), tr(K::Clock), tr(K::MinMax)];
        let mut boxes = vec![];
        for (pad, size) in [(32.0, 15.0), (24.0, 15.0), (18.0, 15.0), (18.0, 14.0), (16.0, 13.0), (14.0, 12.0)] {
            let (mut bx, mut by) = (x, y + 32.0);
            boxes.clear();
            for m in names {
                let bw = (self.g.width(m, self.k.bold, size) + pad).round();
                if bx + bw > x + w { bx = x; by += 52.0 }
                boxes.push((bx, by, bw));
                bx += bw + 8.0;
            }
            if by <= y + 32.0 + 52.0 * (rows - 1) as f32 { break }
        }
        for (i, (m, b)) in names.into_iter().zip(&boxes).enumerate() {
            let (on, a) = if i < v.cfg.show.len() { (v.cfg.show[i], Act::Toggle(i)) } else { (v.cfg.minmax, Act::MinMax) };
            self.button(m, b.0, b.1, b.2, on, a);
        }
        boxes[boxes.len() - 1].1 + 44.0 - y
    }
    /// Mini schermo: il segno pieno è la HUD, gli altri sono i punti predefiniti cliccabili.
    fn place(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.title(tr(K::Position), x, y + 16.0, w);
        let (g, k, v, y) = (self.g, &self.k, self.v, y + 32.0);
        let (mw, mh, pad, r) = (34.0, 16.0, 10.0, k.radius.min(5.0));
        g.rrect(x, y, w, h, k.radius.min(12.0), k.off, 1.0);
        let at = |p: [f32; 2]| { let f = |v: f32, len: f32| pad + (len - pad * 2.0) * (v / 100.0).clamp(0.0, 1.0); (x + f(p[0], w - mw), y + f(p[1], h - mh)) };
        for (i, p) in POINTS.iter().enumerate() {
            let (px, py) = at(*p);
            let hot = v.hover == Some(Act::Point(i));
            g.rrect(px, py, mw, mh, r, k.ink, if hot { 0.55 } else { 0.2 });
            let (cw, ch) = (w / 3.0, h / 3.0);
            self.hits.push(([x + cw * (p[0] / 50.0), y + ch * (p[1] / 50.0), cw, ch], Act::Point(i)));
        }
        let (px, py) = at(v.cfg.pos);
        g.rrect(px, py, mw, mh, r, k.ink, 1.0);
    }
    fn hint(&self, x: f32, y: f32, w: f32) { self.fit(tr(K::Drag), x, y, w, self.k.body, 14.0, self.k.ink, 0.85, Al::L); }
    /// Con `inline` titolo, cursore e valore stanno sulla stessa riga.
    fn slider(&mut self, i: usize, x: f32, y: f32, w: f32, inline: bool) {
        let (g, k, v) = (self.g, &self.k, self.v);
        let (lo, hi, _) = SLIDERS[i];
        self.title(tr([K::Size, K::Clear, K::Average][i]), x, y + 16.0, if inline { 120.0 } else { w - 48.0 });
        let val = if i == 2 { format!("{} s", v.cfg.secs()) } else { format!("{}%", v.cfg.slider(i)) };
        g.text(&val, x + w, y + 16.0, k.bold, 17.0, k.ink, 1.0, Al::R);
        let (x, w, cy) = if inline { (x + 128.0, w - 128.0 - 60.0, y + 9.0) } else { (x, w, y + 44.0) };
        let t = (v.cfg.slider(i) - lo) as f32 / (hi - lo) as f32;
        let tx = x + t * (w - THUMB);
        let r = k.radius;
        g.rrect(x, cy - 3.0, w, 6.0, r, mix(k.bg, k.ink, 0.32), 1.0);
        g.rrect(x, cy - 3.0, tx - x + THUMB / 2.0, 6.0, r, k.ink, 1.0);
        let e = if v.hover == Some(Act::Slide(i)) { 2.0 } else { 0.0 };
        g.rrect(tx - e, cy - THUMB / 2.0 - e, THUMB + e * 2.0, THUMB + e * 2.0, r, k.ink, 1.0);
        let hh = if inline { 32.0 } else { 40.0 };
        self.hits.push(([x, cy - hh / 2.0, w, hh], Act::Slide(i)));
    }
    fn theme(&mut self, x: f32, y: f32) -> f32 {
        self.title(tr(K::Theme), x, y + 16.0, 352.0);
        let t = self.v.cfg.theme;
        self.button(tr(K::Blocks), x, y + 32.0, 104.0, t == Blocchi, Act::Theme(Blocchi));
        self.button(tr(K::Capsule), x + 112.0, y + 32.0, 104.0, t == Capsula, Act::Theme(Capsula));
        76.0
    }
    /// Come `theme`, ma su una riga sola.
    fn theme_row(&mut self, x: f32, y: f32, w: f32) -> f32 {
        self.title(tr(K::Theme), x, y + 29.0, w - 224.0);
        let t = self.v.cfg.theme;
        self.button(tr(K::Blocks), x + w - 216.0, y, 104.0, t == Blocchi, Act::Theme(Blocchi));
        self.button(tr(K::Capsule), x + w - 104.0, y, 104.0, t == Capsula, Act::Theme(Capsula));
        44.0
    }
    fn colors(&mut self, x: f32, y: f32) -> f32 {
        let (g, p) = (self.g, *self.v.cfg.palette());
        self.title(tr(K::Colors), x, y + 16.0, 352.0);
        let r = self.k.radius;
        for (n, (i, l)) in [(FPS, "FPS"), (GPU, "GPU"), (CPU, "CPU"), (RAM, "RAM"), (WATT, "Watt"), (BG, tr(K::Background))].into_iter().enumerate() {
            let (bx, by) = (x + 60.0 * n as f32, y + 32.0);
            let hot = self.v.hover == Some(Act::Pick(i));
            g.rrect(bx, by, 52.0, 44.0, r, p[i], 1.0);
            g.outline(bx + 0.5, by + 0.5, 51.0, 43.0, r, self.k.ink, if hot { 1.0 } else { 0.35 }, if hot { 2.0 } else { 1.0 });
            self.fit(l, bx + 26.0, by + 61.0, 58.0, self.k.body, 13.0, self.k.ink, 0.85, Al::C);
            self.hits.push(([bx, by, 52.0, 66.0], Act::Pick(i)));
        }
        for (i, (_, c)) in PRESETS[self.v.cfg.theme as usize].iter().enumerate() {
            let (bx, by) = (x + 72.0 * i as f32, y + 112.0);
            let (hot, on) = (self.v.hover == Some(Act::Preset(i)), *c == p);
            for (n, k) in [FPS, GPU, CPU, RAM, WATT].into_iter().enumerate() { g.rect(bx + 12.8 * n as f32, by, 12.8, 26.0, c[k]) }
            g.outline(bx - 1.5, by - 1.5, 67.0, 29.0, 0.0, self.k.ink, if on { 1.0 } else if hot { 0.7 } else { 0.3 }, if on { 2.5 } else { 1.0 });
            self.fit(nth(K::Presets, self.v.cfg.theme as usize * 5 + i), bx + 32.0, by + 44.0, 70.0, self.k.body, 13.0, self.k.ink, 0.85, Al::C);
            self.hits.push(([bx, by, 64.0, 48.0], Act::Preset(i)));
        }
        160.0
    }
    /// Le quattro scorciatoie, due per riga: il pulsante fa la stessa cosa dei tasti, la matita accanto li cambia.
    fn keys(&mut self, x: f32, y: f32, w: f32) {
        let (v, cw) = (self.v, (w - 8.0) / 2.0);
        for (i, name) in [K::Theme, K::Expand, K::Hide, K::Panel].map(tr).into_iter().enumerate() {
            let (bx, by) = (x + (cw + 8.0) * (i % 2) as f32, y + 36.0 * (i / 2) as f32);
            let cap = v.capture.filter(|c| c.slot == i);
            let (on, key) = (cap.is_some(), v.cfg.keys[i]);
            let t = if let Some(c) = cap { c.taken.map(|k| format!("{}: {}", key_name(k), tr(K::InUse))).unwrap_or_else(|| format!("{} {}", tr(K::Press), c.left)) }
                else if v.busy_keys.contains(&key) { format!("{name}: {}", tr(K::InUse)) } else { format!("{name}  {}", key_name(key)) };
            // Durante la scelta il pulsante occupa tutta la larghezza e un clic la annulla.
            let mut part = |s: &str, bx: f32, bw: f32, size: f32, a: Act| {
                let mut c = if on { self.k.ink } else { self.k.off };
                if v.hover == Some(a) { c = mix(c, if on { self.k.bg } else { self.k.ink }, 0.14) }
                self.g.rrect(bx, by, bw, 31.0, self.k.radius.min(15.5), c, 1.0);
                // Le combinazioni lunghe si stringono per restare nel pulsante.
                let size = size * ((bw - 12.0) / self.g.width(s, self.k.bold, size)).min(1.0);
                self.g.text(s, bx + bw / 2.0, by + 20.5, self.k.bold, size, ink(c), 1.0, Al::C);
                self.hits.push(([bx, by, bw, 31.0], a));
            };
            if on { part(&t, bx, cw, 14.0, Act::Key(i)) } else {
                part(&t, bx, cw - 34.0, 14.0, Act::Run(i));
                part("✎", bx + cw - 31.0, 31.0, 17.0, Act::Key(i));
            }
        }
    }
    /// Sessione: titolo, media grande, cifre e grafico.
    fn session(&mut self, r: [f32; 4], c: u32, big: (Font, f32), line: (u32, f32), fill: (u32, f32)) {
        let ([x, y, w, h], g, v) = (r, self.g, self.v);
        let (t, body, bold) = (ink(c), self.k.body, self.k.bold);
        // Riga in alto: titolo, eventuale pulsante per attivare i sensori, lingua.
        let name = LANGS[v.cfg.lang].1;
        let lw = g.width(name, bold, 15.0) + 32.0;
        let title = tr(if v.live { K::Live } else { K::Last });
        let tw = self.fit(title, x, y + 16.0, 210.0, bold, 20.0, t, 1.0, Al::L);
        let mut top = |s: &str, bx: f32, bw: f32, on: bool, a: Act| {
            let mut c2 = if on { t } else { mix(c, t, 0.12) };
            if v.hover == Some(a) { c2 = mix(c2, if on { c } else { t }, 0.2) }
            g.rrect(bx, y - 12.0, bw, 44.0, self.k.radius, c2, 1.0);
            self.fit(s, bx + bw / 2.0, y + 15.5, bw - 14.0, bold, 15.0, ink(c2), 1.0, Al::C);
            self.hits.push(([bx, y - 12.0, bw, 44.0], a));
        };
        if let Some((s, a)) = v.note {
            let bw = (g.width(s, bold, 15.0) + 32.0).min(w - tw - 20.0 - lw - 8.0);
            top(s, x + w - lw - 8.0 - bw, bw, true, a);
        }
        top(name, x + w - lw, lw, false, Act::Lang);
        let base = y + 50.0 + big.1 * 0.7;
        let Some(s) = v.ses.filter(|s| s.fps.len() > 1) else {
            self.fit(tr(K::NoGames), x - 1.0, y + 92.0, w, big.0, 44.0, t, 1.0, Al::L);
            self.fit(tr(K::PlayHint), x, y + 124.0, w, body, 17.0, t, 0.85, Al::L);
            return;
        };
        let has = |x: f32| (x > 0.0).then_some(x);
        let n = g.text(&n0(has(s.avg)), x - big.1 * 0.04, base, big.0, big.1, t, 1.0, Al::L);
        let used = n + 12.0 + g.text(tr(K::AvgFps), x + n + 12.0, base, bold, 19.0, t, 1.0, Al::L);
        let (vf, vs) = if big.0 == Font::Wide { (Font::Wide, 30.0) } else { (Font::FBold, 26.0) };
        // In ordine di importanza: se la finestra è stretta le ultime cifre si tralasciano.
        let (mut cols, mut room) = (vec![], w - used);
        for (l, val) in [(tr(K::Low), with(has(s.low), "")), ("GPU max", with(has(s.gpu), "°")), ("CPU max", with(has(s.cpu), "°")), (tr(K::AvgPower), with(has(s.watt), " W"))] {
            let val = val.unwrap_or("–".into());
            let cw = g.width(&val, vf, vs).max(g.width(l, body, 15.0));
            room -= cw + 32.0;
            if room < 0.0 { break }
            cols.push((l, val, cw));
        }
        let mut fx = x + w;
        for (l, val, cw) in cols.iter().rev() {
            g.text(l, fx - cw, base - 34.0, body, 15.0, t, 0.85, Al::L);
            g.text(val, fx - cw, base, vf, vs, t, 1.0, Al::L);
            fx -= cw + 32.0;
        }
        let (cy, ch) = (base + 26.0, y + h - 26.0 - base - 26.0);
        let (lo, hi) = fps_range(s.fps.iter().copied());
        g.curve(&points(&s.fps, s.fps.len(), x, cy, w, ch, lo, hi), cy + ch, line, Some(fill));
        if let Some(m) = [240.0, 200.0, 165.0, 144.0, 120.0, 100.0, 90.0, 60.0, 30.0].into_iter().find(|m| *m < s.avg * 0.85 && *m > lo) {
            let ly = cy + ch - (m - lo) / (hi - lo) * ch;
            g.hline(x, ly.round(), w, t, 0.4);
            g.text(&format!("{m:.0} fps"), x + w, ly.round() + 16.0, body, 13.0, t, 1.0, Al::R);
        }
        for (s, px, al) in [(tr(K::Start).to_string(), x, Al::L), (dur(s.secs / 2), x + w / 2.0, Al::C), (dur(s.secs), x + w, Al::R)] { g.text(&s, px, y + h - 6.0, body, 13.0, t, 0.85, al); }
    }
}

pub fn panel(g: &Gfx, v: &View, w: f32, h: f32) -> Vec<Hit> {
    let c = *v.cfg.palette();
    let bg = c[BG];
    let t = ink(bg);
    let blocchi = v.cfg.theme == Blocchi;
    let card = if blocchi { bg } else { mix(bg, t, 0.075) };
    let k = if blocchi { Kit { body: Font::Bold, bold: Font::Bold, radius: 0.0, bg, ink: t, off: mix(bg, t, 0.17) } }
        else { Kit { body: Font::FMed, bold: Font::FBold, radius: 22.0, bg: card, ink: t, off: mix(card, t, 0.12) } };
    let mut p = P { g, v, k, hits: vec![] };
    g.rect(0.0, 0.0, w, h, bg);
    if blocchi {
        let (sh, lh) = (376.0, 176.0);
        let top = h - sh - lh;
        g.rect(0.0, 0.0, w, top, c[FPS]);
        p.session([32.0, 28.0, w - 64.0, top - 40.0], c[FPS], (Font::Wide, 132.0), (ink(c[FPS]), 2.5), (shade(c[FPS]), 1.0));
        let bs = blocks(v);
        let n = if v.cfg.show[TIME] { 4 } else { 3 };
        let col = |i: usize| (w * i as f32 / n as f32).round();
        if n == 4 { clock_block(g, v, [col(3), top, w - col(3), lh], 0) }
        for (i, b) in bs[1..].iter().enumerate() {
            let (x0, x1) = (col(i), col(i + 1));
            draw_block(g, b, c[b.comp], [x0, top, x1 - x0, lh], 56.0, 52.0, 0);
        }
        let y = top + lh + 26.0;
        let rx = w - 32.0 - 352.0;
        let lw = rx - 56.0 - 32.0;
        let y2 = y + p.metrics(32.0, y, lw) + 26.0;
        p.place(32.0, y2, 192.0, 104.0);
        p.hint(32.0, y2 + 157.0, 200.0);
        let sw = (lw - 192.0 - 156.0 - 64.0).min(300.0);
        p.slider(0, 256.0, y2, sw, false);
        p.slider(1, 256.0, y2 + 84.0, sw, false);
        p.slider(2, 256.0 + sw + 32.0, y2 + 110.0, 156.0, false);
        p.button(tr(K::OnlyGame), 256.0 + sw + 32.0, y2, 156.0, v.cfg.only_game, Act::OnlyGame);
        p.button(tr(K::Startup), 256.0 + sw + 32.0, y2 + 52.0, 156.0, v.auto, Act::Startup);
        p.theme(rx, y);
        p.button(tr(K::Row), rx + 224.0, y + 32.0, 128.0, v.cfg.row, Act::Row);
        p.colors(rx, y + 76.0 + 26.0);
        p.keys(rx, y + 76.0 + 26.0 + 160.0 + 12.0, 352.0);
    } else {
        let (pad, gap, rw, ch) = (24.0, 16.0, 420.0, 212.0);
        let (lw, rx) = (w - pad * 2.0 - gap - rw, w - pad - rw);
        // Orologio in una scheda tutta sua, sopra la sessione.
        let top = if v.cfg.show[TIME] { 84.0 + gap } else { 0.0 };
        let sh = h - pad * 2.0 - gap - ch - top;
        if top > 0.0 {
            let fh = 52.0;
            let fw = flaps_w(true, fh);
            g.rrect(pad, pad, lw, 84.0, 30.0, card, 1.0);
            p.fit(&date(v.d, "dddd d MMMM"), pad + 28.0, pad + 49.0, lw - 56.0 - fw - 20.0, Font::FBold, 20.0, t, 1.0, Al::L);
            flaps(g, v.d, true, pad + lw - 28.0 - fw, pad + 16.0, fh, v.cfg, card, t, 1.0);
        }
        for r in [[pad, pad + top, lw, sh], [rx, pad, rw, h - pad * 2.0]] { g.rrect(r[0], r[1], r[2], r[3], 30.0, card, 1.0) }
        p.session([pad + 28.0, pad + top + 26.0, lw - 56.0, sh - 44.0], card, (Font::FBold, 116.0), (c[FPS], 2.5), (c[FPS], 0.18));
        let cw = (lw - gap * 2.0) / 3.0;
        for (i, (k, val, f, rows)) in rings(v).iter().enumerate() {
            let (x, y) = (pad + (cw + gap) * i as f32, h - pad - ch);
            let mid = x + cw / 2.0;
            g.rrect(x, y, cw, ch, 30.0, card, 1.0);
            g.ring(mid, y + 76.0, 50.0, 9.0, *f, c[*k], t);
            g.text(val, mid + 1.0, y + 87.0, Font::FBold, 32.0, t, 1.0, Al::C);
            let name = [&v.d.gpu_name, &v.d.cpu_name, "RAM"][i];
            g.text(name, mid, y + 160.0, Font::FBold, 16.0, t, 1.0, Al::C);
            g.text(&rows.iter().map(|r| r.trim_start_matches(["GPU ", "CPU ", "RAM "][i])).filter(|r| !r.is_empty()).collect::<Vec<_>>().join(", "), mid, y + 184.0, Font::FMed, 15.0, t, 0.78, Al::C);
        }
        let (x, iw) = (rx + 28.0, rw - 56.0);
        let mut y = pad + 26.0;
        y += p.metrics(x, y, iw) + 18.0;
        y += p.theme_row(x, y, iw) + 18.0;
        y += p.colors(x, y) + 18.0;
        p.place(x, y, 176.0, 96.0);
        p.button(tr(K::OnlyGame), x + 192.0, y + 32.0, 156.0, v.cfg.only_game, Act::OnlyGame);
        p.button(tr(K::Startup), x + 192.0, y + 84.0, 156.0, v.auto, Act::Startup);
        p.hint(x + 192.0, y + 16.0, 172.0);
        y += 128.0 + 22.0;
        for i in 0..3 { p.slider(i, x, y + 36.0 * i as f32, iw, true) }
        p.keys(x, y + 108.0, iw);
    }
    if let Some(([x, y, bw, bh], _)) = v.focus.and_then(|i| p.hits.get(i)) {
        let r = p.k.radius;
        g.outline(x - 3.0, y - 3.0, bw + 6.0, bh + 6.0, r + 3.0, 0xffffff, 1.0, 2.0);
        g.outline(x - 5.0, y - 5.0, bw + 10.0, bh + 10.0, r + 5.0, 0x111111, 1.0, 2.0);
    }
    p.hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::contrast as cr;
    #[test]
    fn testo_leggibile_su_ogni_colore() {
        for r in (0..=255).step_by(15) { for g in (0..=255).step_by(15) { for b in (0..=255).step_by(15) {
            let c = r << 16 | g << 8 | b;
            assert!(cr(c, ink(c)) >= 4.3, "{c:06x} {}", cr(c, ink(c)));
            assert!(cr(tint(c), ink(c)) >= 4.3, "tinta di {c:06x} {}", cr(tint(c), ink(c)));
            for x in flap_tones(c) { assert!(cr(x, ink(c)) >= 4.3 && x != c, "paletta di {c:06x}: {x:06x} {}", cr(x, ink(c))) }
            for clear in [0, 45, 50, 90] { let (t, (h, _)) = face(c, clear); assert!(cr(t, h) >= 4.3, "alone di {c:06x} al {clear}%: {}", cr(t, h)) }
        } } }
    }
    /// Ogni lingua, nei due temi e alla dimensione minima: testi mai stretti oltre il 70% e nessun pulsante fuori o sopra un altro.
    #[test]
    fn ogni_lingua_ci_sta() {
        let g = crate::gfx::Gfx::new(&crate::gfx::Res::new().unwrap()).unwrap();
        let mut g = g;
        let (d, hist, s) = (crate::demo::data(0), crate::demo::history(1), crate::demo::session());
        let mut errors = vec![];
        for lang in 0..LANGS.len() { crate::lang::set(lang); for theme in [Blocchi, Capsula] { for ses in [Some(&s), None] { for key in [K::Admin, K::Driver] {
            let cfg = Config { lang, theme, ..Default::default() };
            let v = View { cfg: &cfg, d: &d, hist: &hist, ses, live: true, note: Some((tr(key), Act::Admin)), busy_keys: &KEYS[..2], capture: Some(Capture { slot: 2, left: 8, taken: None }), auto: false, hover: None, focus: None };
            let (w, h) = PANEL_MIN;
            g.begin(w as i32, h as i32, 1.0).unwrap();
            let hits = panel(&g, &v, w, h);
            g.end().unwrap();
            for (i, (a, x)) in hits.iter().enumerate() {
                if a[0] < 0.0 || a[1] < 0.0 || a[0] + a[2] > w || a[1] + a[3] > h { errors.push(format!("{} {theme:?} fuori: {x:?}", LANGS[lang].0)) }
                for (b, y) in &hits[i + 1..] {
                    if a[0] + 0.5 < b[0] + b[2] && b[0] + 0.5 < a[0] + a[2] && a[1] + 0.5 < b[1] + b[3] && b[1] + 0.5 < a[1] + a[3] { errors.push(format!("{} {theme:?} sovrapposti: {x:?} {y:?}", LANGS[lang].0)) }
                }
            }
        } } } }
        assert!(errors.is_empty(), "{errors:#?}");
    }
    /// Rifare il solo orologio dà gli stessi pixel di un disegno completo, a ogni scala e punto dell'animazione.
    #[test]
    fn animazione_ridisegna_solo_l_orologio() {
        let res = crate::gfx::Res::new().unwrap();
        let (mut a, mut b) = (crate::gfx::Gfx::new(&res).unwrap(), crate::gfx::Gfx::new(&res).unwrap());
        let (hist, s, mut d) = (crate::demo::history(1), crate::demo::session(), crate::demo::data(0));
        d.old = SYSTEMTIME { wHour: 20, wMinute: 59, wSecond: 59, ..d.time };
        for theme in [Blocchi, Capsula] { for clear in [0, 60] { for scale in [0.7, 1.0, 1.25] { for what in 0..3 {
            let cfg = Config { theme, clear, ..Default::default() };
            let (w, h) = match what { 0 => compact_size(&a, &cfg, &d), 1 => expanded_size(&cfg), _ => PANEL };
            let size = ((w * scale) as i32, (h * scale) as i32);
            let draw = |g: &Gfx, flip: f32| {
                let d = Data { flip, ..d.clone() };
                let v = View { cfg: &cfg, d: &d, hist: &hist, ses: Some(&s), live: true, note: None, busy_keys: &[], capture: None, auto: false, hover: None, focus: None };
                match what { 0 => compact(g, &cfg, &d), 1 => expanded(g, &v), _ => { panel(g, &v, w, h); } }
            };
            a.begin(size.0, size.1, scale).unwrap(); draw(&a, 1.0); a.end().unwrap();
            let first = a.pixels().to_vec();
            for flip in [0.6, 0.2, 0.0] {
                let r = a.redo_clock(|| draw(&a, flip)).unwrap();
                assert!(r[2] > 0 && r[3] > 0 && r[0] + r[2] <= size.0 && r[1] + r[3] <= size.1, "{r:?} {size:?}");
                b.begin(size.0, size.1, scale).unwrap(); draw(&b, flip); b.end().unwrap();
                assert!(a.pixels() == b.pixels(), "{theme:?} {clear} {scale} {what} {flip}");
            }
            assert!(first != a.pixels());
        } } } }
    }
    #[test]
    fn durate() { assert_eq!((dur(45), dur(720), dur(6480)), ("45 s".into(), "12 min".into(), "1 h 48 min".into())) }
}
