//! Salvaschermo: sei stili, due per tema, con i colori scelti dall'utente. Qui il disegno; quando parte e si chiude è in `idle.rs`.
use crate::config::*;
use crate::gfx::{Al, Font, Gfx};
use crate::lang::{tr, K};
use crate::music::Song;
use crate::sensors::Data;
use crate::session::History;
use crate::ui::*;
use std::collections::VecDeque;
use crate::sys::Time;

/// Misure minime della tela: su uno schermo di altra forma cresce da un lato.
pub const SIZE: (f32, f32) = (1280.0, 720.0);
pub const STYLES: usize = 6;
/// Durata della caduta di una paletta, in millisecondi.
pub const FALL: f32 = 420.0;

pub struct Scene<'a> {
    pub cfg: &'a Config, pub d: &'a Data, pub old: &'a Data, pub hist: &'a History,
    /// Millisecondi dallo scatto del secondo; oltre `span` è tutto fermo.
    pub ms: f32,
}
/// Un valore in basso: colore, nome, uso, temperatura (o l'uso, se manca), dettagli lunghi e corti, frequenza, frazione, andamento.
struct Val<'a> { comp: usize, c: u32, name: &'static str, load: String, heat: String, long: Vec<String>, short: Vec<String>, clock: Option<String>, frac: f32, q: &'a VecDeque<f32>, hi: f32 }

/// Un PC a riposo usa poco: la scala si stringe attorno ai valori, senza ingigantire le briciole.
fn top(q: &VecDeque<f32>, floor: f32, most: f32) -> f32 { (q.iter().copied().filter(|x| !x.is_nan()).fold(0.0, f32::max) * 1.9).clamp(floor, most) }
fn values<'a>(s: &'a Scene, p: &Palette) -> Vec<Val<'a>> {
    let (d, h) = (s.d, s.hist);
    let dash = |x: Option<String>| x.unwrap_or("–".into());
    let of = |x: Option<f32>| with(x, " GB").map(|x| format!("{} {x}", tr(K::Of)));
    let pct = |a, b| with(ratio(a, b).map(|x| x * 100.0), "%");
    let part = |a, b| ratio(a, b).unwrap_or(0.0).clamp(0.0, 1.0);
    let (gu, cu) = (with(d.gpu_u, "%"), with(d.cpu_u, "%"));
    // Senza la temperatura il numero grande è già la percentuale: sotto non si ripete.
    let (gs, cs) = (gu.clone().filter(|_| d.gpu_t.is_some()), cu.clone().filter(|_| d.cpu_t.is_some()));
    // La memoria video sta tra i dettagli della GPU, finché non ha un posto suo.
    let more = with(d.vram.filter(|_| !s.cfg.saver.values[4]), " GB");
    let both = some(vec![with(d.gpu_w, " W").map(|x| format!("GPU {x}")), with(d.cpu_w, " W").map(|x| format!("CPU {x}"))]);
    let all = [
        Val { comp: GPU, c: p[GPU], name: "GPU", load: dash(gu.clone()), heat: dash(with(d.gpu_t, "°").or(gu)), long: some(vec![with(d.gpu_t, "°"), with(d.gpu_w, " W"), more]), short: some(vec![gs, with(d.gpu_w, " W")]), clock: with(d.gpu_mhz, " MHz"), frac: part(d.gpu_u, Some(100.0)), q: &h.gpu, hi: top(&h.gpu, 16.0, 104.0) },
        Val { comp: CPU, c: p[CPU], name: "CPU", load: dash(cu.clone()), heat: dash(with(d.cpu_t, "°").or(cu)), long: some(vec![with(d.cpu_t, "°"), with(d.cpu_w, " W")]), short: some(vec![cs, with(d.cpu_w, " W")]), clock: ghz(d, " GHz"), frac: part(d.cpu_u, Some(100.0)), q: &h.cpu, hi: top(&h.cpu, 24.0, 104.0) },
        Val { comp: RAM, c: p[RAM], name: "RAM", load: n1(d.ram), heat: n1(d.ram), long: some(vec![of(d.ram_tot)]), short: some(vec![pct(d.ram, d.ram_tot), of(d.ram_tot)]), clock: with(d.ram_mhz, " MHz"), frac: part(d.ram, d.ram_tot), q: &h.ram, hi: d.ram_tot.unwrap_or(32.0) },
        Val { comp: WATT, c: p[WATT], name: "Watt", load: n0(d.watt()), heat: n0(d.watt()), long: both.clone(), short: both, clock: None, frac: part(d.watt(), Some(400.0)), q: &h.watt, hi: top(&h.watt, 60.0, 2000.0) },
        // La memoria video è della GPU: la sua tinta, un po' più chiara o più scura.
        Val { comp: GPU, c: if ink(p[GPU]) == 0x111111 { mix(p[GPU], 0xffffff, 0.36) } else { mix(p[GPU], 0, 0.3) }, name: "VRAM", load: n1(d.vram), heat: n1(d.vram), long: some(vec![of(d.vram_tot)]), short: some(vec![pct(d.vram, d.vram_tot), of(d.vram_tot)]), clock: None, frac: part(d.vram, d.vram_tot), q: &h.vram, hi: d.vram_tot.unwrap_or(12.0) },
    ];
    all.into_iter().enumerate().filter(|x| s.cfg.saver.values[x.0]).map(|x| x.1).collect()
}

fn minute(t: &Time) -> usize { t.wHour as usize * 60 + t.wMinute as usize }
/// Da 0 a `n`, a `-n` e ritorno, un passo al minuto.
fn sway(m: usize, n: usize) -> f32 { let p = (m % (4 * n)) as i32; let n = n as i32; (if p <= n { p } else if p <= 3 * n { 2 * n - p } else { p - 4 * n }) as f32 }
/// Deriva lentissima, un punto al minuto: nessun segno fisso sullo schermo e nessun salto che si noti. `4 * a` e `4 * b` dividono i minuti di un giorno.
fn drift(t: &Time, a: usize, b: usize) -> (f32, f32) { (sway(minute(t), a), sway(minute(t), b)) }
/// Accelera e rallenta.
fn ease(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

impl Val<'_> {
    /// I dettagli con la frequenza: dopo i gradi e i watt, prima della memoria video.
    fn all(&self) -> Vec<String> { let mut v = self.long.clone(); if let Some(c) = &self.clock { v.insert(v.len().min(if self.comp == RAM { 1 } else { 2 }), c.clone()) } v }
    /// Nome e, accanto, la frequenza. Insieme non passano `w`.
    fn head(&self, g: &Gfx, x: f32, y: f32, w: f32, size: f32, [t, soft]: [u32; 2]) {
        let c = self.clock.as_deref().unwrap_or_default();
        let (a, b) = (g.width(self.name, Font::FBold, size), g.width(c, Font::FMed, size * 0.86));
        let k = ((w - 8.0) / (a + b)).min(1.0);
        let n = g.text(self.name, x, y, Font::FBold, size * if c.is_empty() { 1.0 } else { k }, t, 1.0, Al::L);
        if !c.is_empty() { g.text(c, x + n + 8.0, y, Font::FMed, size * 0.86 * k, soft, 1.0, Al::L); }
    }
}
impl Scene<'_> {
    fn flip(&self, wait: f32) -> f32 { (1.0 - (self.ms - wait) / FALL).clamp(0.0, 1.0) }
    fn new_minute(&self) -> bool { minute(&self.d.time) != minute(&self.old.time) && self.ms < f32::MAX }
    /// Durata dell'animazione che parte adesso: sempre meno di un secondo, o quello dopo la troncherebbe.
    pub fn span(&self, style: usize) -> f32 {
        match style {
            0 if self.new_minute() => WIPE + 60.0 * (TUNE - 1) as f32,
            3 => SLIDE,
            5 if self.new_minute() => FALL + WAVE,
            _ => FALL,
        }
    }
    fn date(&self) -> String {
        if !self.cfg.saver.clock[0] { return String::new() }
        let s = date(&self.d.time, "dddd d MMMM");
        let mut c = s.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
    }
    fn secs(&self) -> bool { self.cfg.saver.clock[1] }
    /// Il brano, adesso e un secondo prima: se è in pausa da un pezzo non c'è.
    fn song(&self) -> [Option<&Song>; 2] { [self.d, self.old].map(|d| d.song.as_ref().filter(|m| self.cfg.saver.values[TUNE] && !m.quiet)) }
    fn clock(&self, g: &Gfx, l: &Leaf, secs: bool, x: f32, y: f32, h: f32) { clock(g, l, self.flip(0.0), &[hms(&self.d.time, secs), hms(&self.old.time, secs)], x, y, h) }
}
/// Testo che si stringe quanto serve per stare in `w`.
fn fit(g: &Gfx, s: &str, x: f32, y: f32, w: f32, f: Font, size: f32, c: u32, al: Al) -> f32 { g.text(s, x, y, f, size * (w / g.width(s, f, size).max(1.0)).min(1.0), c, 1.0, al) }

/// Tutto lo schermo, `w` per `h` in unità di disegno.
pub fn draw(g: &Gfx, s: &Scene, style: usize, w: f32, h: f32) {
    let theme = THEMES[style / 2];
    let p = &s.cfg.colors[theme as usize];
    let v = values(s, p);
    g.dim.set([1.0, 0.6, 0.3][s.cfg.saver.light as usize]);
    match style { 0 => bands(g, s, p, &v, w, h), 1 => ribbon(g, s, p, &v, w, h), 2 => dial(g, s, p, &v, w, h), 3 => tide(g, s, p, &v, w, h), 4 => board(g, s, p, &v, w, h), _ => wall(g, s, p, &v, w, h) }
    g.dim.set(1.0);
}

/// Data e palette al centro di una fascia alta `h`, che parte da `y0`.
fn centered(g: &Gfx, s: &Scene, l: &Leaf, c: u32, [w, y0, h]: [f32; 3], fh: f32, size: f32, (dx, dy): (f32, f32)) {
    let (day, fw) = (s.date(), flaps_w(s.secs(), fh));
    let head = if day.is_empty() { 0.0 } else { size * 2.5 };
    let (x, y) = (((w - fw) / 2.0).round() + dx, y0 + ((h - head - fh) / 2.0).round() + dy);
    if !day.is_empty() { g.text(&day, x, y + size, Font::Bold, size, c, 1.0, Al::L); }
    s.clock(g, l, s.secs(), x, y + head, fh);
}

// ---------- Blocchi ----------
/// Quanto ci mette una colonna a prendere il colore di quella accanto.
const WIPE: f32 = 700.0;
/// Colonne: l'orologio su una fascia tutta sua, sotto una colonna per dato. A ogni minuto le colonne si scambiano di posto.
fn bands(g: &Gfx, s: &Scene, p: &Palette, v: &[Val], w: f32, h: f32) {
    let (n, ch) = (v.len(), if v.is_empty() { 0.0 } else { 296.0 });
    let (top, c) = (h - ch, s.cfg.saver.color.unwrap_or(p[NET]));
    let (sky, fh) = (top - tape(g, s, p, w, top), if s.song()[0].is_some() { 216.0 } else { 262.0 });
    g.rect(0.0, 0.0, w, sky, c);
    centered(g, s, &tinted(Theme::Blocchi, c, ink(c)), ink(c), [w, 0.0, sky], fh, 26.0, drift(&s.d.time, 10, 8));
    let col = |b: &Val, x: f32, cw: f32| {
        let t = ink(b.c);
        g.rect(x, top, cw, ch, b.c);
        let q: Vec<f32> = b.q.iter().copied().collect();
        g.clip([x, top, cw, ch], || g.curve(&points(&q, 60, x, h - 110.0, cw, 110.0, 0.0, b.hi), h + 4.0, (t, 3.0), Some((shade(b.c), 1.0))));
        fit(g, b.name, x + 24.0, top + 55.0, cw - 44.0, Font::Bold, 20.0, t, Al::L);
        fit(g, &b.load, x + 21.0, top + 125.0, cw - 44.0, Font::Wide, 72.0, t, Al::L);
        fit(g, &b.all().join("  "), x + 24.0, top + 157.0, cw - 44.0, Font::Bold, 18.0, t, Al::L);
    };
    let (m, turn) = (minute(&s.d.time), n > 1 && s.new_minute());
    for i in 0..n {
        let (x0, x1) = ((w * i as f32 / n as f32).round(), (w * (i + 1) as f32 / n as f32).round());
        let new = &v[(i + m) % n];
        if !turn { if !g.redoing() { col(new, x0, x1 - x0) } continue }
        g.live([x0, top, x1 - x0, ch], (p[BG], 1.0), || {
            let k = ease((s.ms - 60.0 * i as f32) / WIPE);
            if k < 1.0 { col(&v[(i + m + n - 1) % n], x0, x1 - x0) }
            g.clip([x0, top, x1 - x0, (ch * k).round()], || col(new, x0, x1 - x0));
        });
    }
}
/// La striscia della musica, appena sopra `y`: come le altre tessere, piena fin dove è arrivato il brano. Restituisce l'altezza.
fn tape(g: &Gfx, s: &Scene, p: &Palette, w: f32, y: f32) -> f32 {
    let Some(m) = s.song()[0] else { return 0.0 };
    if !g.redoing() { strip(g, m, p[SONG], [0.0, y - 84.0, w, 84.0], 0, None) }
    84.0
}
/// Fascia: palette piene sul fondo scuro e una striscia in basso, dove il colore pieno arriva fin dove arriva l'uso.
fn ribbon(g: &Gfx, s: &Scene, p: &Palette, v: &[Val], w: f32, h: f32) {
    let (bg, n, th) = (p[BG], v.len(), if v.is_empty() { 0.0 } else { 196.0 });
    let top = h - th;
    g.rect(0.0, 0.0, w, h, bg);
    let sky = top - tape(g, s, p, w, top);
    centered(g, s, &solari(p, true, CLOCK, 0, bg), ink(bg), [w, 0.0, sky], 236.0, 30.0, drift(&s.d.time, 20, 15));
    if g.redoing() { return }
    let tw = w / n.max(1) as f32;
    // I numeri grandi hanno tutti la stessa misura, quella del più lungo.
    let side = |b: &Val| b.short.iter().chain(&b.clock).map(|l| g.width(l, Font::Bold, 18.0)).fold(0.0, f32::max);
    let size = v.iter().map(|b| 76.0 * ((tw - 58.0 - side(b)) / g.width(&b.heat, Font::Wide, 76.0).max(1.0)).min(1.0)).fold(76.0, f32::min);
    for (i, b) in v.iter().enumerate() {
        let (x0, x1, t) = ((tw * i as f32).round(), (tw * (i + 1) as f32).round(), ink(b.c));
        let full = ((x1 - x0) * b.frac).round();
        g.rect(x0, top, full, th, b.c);
        g.rect(x0 + full, top, x1 - x0 - full, th, tint(b.c));
        g.text(b.name, x0 + 24.0, top + 46.0, Font::Bold, 24.0, t, 1.0, Al::L);
        for (k, l) in b.short.iter().chain(&b.clock).rev().enumerate() { g.text(l, x0 + 24.0, h - 32.0 - 24.0 * k as f32, Font::Bold, 18.0, t, 1.0, Al::L); }
        g.text(&b.heat, x1 - 20.0, h - 32.0, Font::Wide, size, t, 1.0, Al::R);
    }
}

// ---------- Capsula ----------
/// Larghezza della capsula della musica, alta `h`.
fn song_w(g: &Gfx, m: &Song, h: f32) -> f32 { h * 2.0 + g.width(&m.title, Font::FBold, h * 0.28).max(g.width(&m.artist, Font::FMed, h * 0.23)).min(h * 5.5) + g.width(&m.time(), Font::FBold, h * 0.26) }
/// Copertina tonda con attorno l'avanzamento, titolo, artista e minuti su uno sfondo `back`.
fn song_pill(g: &Gfx, m: &Song, c: u32, [x, y, h]: [f32; 3], back: u32) {
    let (t, w, r) = (ink(back), song_w(g, m, h), h / 2.0);
    g.rrect(x, y, w, h, r, back, 1.0);
    cover(g, m, [x + h * 0.19, y + h * 0.19, h * 0.62], h * 0.31, c);
    g.ring(x + r, y + r, h * 0.385, h * 0.065, m.frac(), c, t);
    let tw = g.text(&m.time(), x + w - h * 0.42, y + h * 0.595, Font::FBold, h * 0.26, t, 1.0, Al::R);
    let room = w - h * 1.84 - tw;
    brief(g, &m.title, x + h * 1.06, y + h * 0.46, room, Font::FBold, h * 0.28, t);
    brief(g, &m.artist, x + h * 1.06, y + h * 0.76, room, Font::FMed, h * 0.23, mix(back, t, 0.85));
}
/// Anello: fuori i secondi, dentro i minuti, al centro l'ora; in basso una capsula con i dati.
fn dial(g: &Gfx, s: &Scene, p: &Palette, v: &[Val], w: f32, h: f32) {
    let (bg, tm, song, data) = (p[BG], &s.d.time, s.song()[0], if v.is_empty() { 0.0 } else { 172.0 });
    // Con la musica c'è una capsula in più e l'anello si stringe.
    let low = if song.is_none() { data } else if v.is_empty() { 136.0 } else { data + 100.0 };
    let k = ((h - low) / 540.0).min(1.0);
    let (t, one) = (ink(bg), digits_ink(p, bg));
    let (dx, dy) = drift(tm, 9, 6);
    let (cx, cy) = (w / 2.0 + dx, (h - low) / 2.0 + dy);
    g.rect(0.0, 0.0, w, h, bg);
    let r = (236.0 * k, 208.0 * k);
    let minutes = || g.ring(cx, cy, r.1, 10.0 * k, tm.wMinute as f32 / 60.0, one, t);
    let hue = legible(p[WATT], [bg; 2]);
    let seconds = |f: f32| g.ring(cx, cy, r.0, 16.0 * k, f / 60.0, hue, t);
    let (now, was) = (tm.wSecond as f32, s.old.time.wSecond as f32);
    minutes();
    if s.secs() {
        let moves = now > was;
        seconds(if moves { was } else { now });
        if moves {
            // Si rifà solo il pezzetto in cui avanza la punta dell'anello.
            let at = |f: f32| { let a = f / 60.0 * std::f32::consts::TAU; (cx + r.0 * a.sin(), cy - r.0 * a.cos()) };
            let (a, b, m) = (at(was), at(now), at((was + now) / 2.0));
            let (x0, y0, x1, y1) = (a.0.min(b.0).min(m.0) - 12.0, a.1.min(b.1).min(m.1) - 12.0, a.0.max(b.0).max(m.0) + 12.0, a.1.max(b.1).max(m.1) + 12.0);
            // A pixel interi, perché il bordo del ritaglio non lasci tracce.
            let r = [x0.floor(), y0.floor(), x1.ceil() - x0.floor(), y1.ceil() - y0.floor()];
            g.live(r, (bg, 1.0), || g.clip(r, || { g.rect(r[0], r[1], r[2], r[3], bg); minutes(); seconds(was + (now - was) * ease(1.0 - s.flip(0.0))) }));
        }
        g.text(&format!("{:02}", tm.wSecond), cx, cy + 128.0 * k, Font::FBold, 48.0 * k, hue, 1.0, Al::C);
    }
    let day = s.date();
    if !day.is_empty() { fit(g, &day, cx, cy - 112.0 * k, 330.0 * k, Font::FBold, 24.0 * k.max(0.9), t, Al::C); }
    // La data sta bene nell'anello solo se è corta quanto la corda: per questo si stringe.
    let fh = (122.0 * k).round();
    s.clock(g, &tinted(Theme::Capsula, bg, one), false, cx - flaps_w(false, fh) / 2.0, cy - 66.0 * k, fh);
    if g.redoing() { return }
    let (back, n) = (mix(bg, t, 0.09), v.len() as f32);
    if let Some(m) = song { song_pill(g, m, p[SONG], [((w - song_w(g, m, 84.0)) / 2.0).round(), h - low, 84.0], back) }
    if v.is_empty() { return }
    let slot = |b: &Val, tw: f32| if b.comp == WATT { 132.0 } else { 114.0 + tw };
    let sum = |tw: f32| v.iter().map(|b| slot(b, tw)).sum::<f32>();
    let room = w - 120.0 - 68.0;
    // Con tanti valori si stringono le scritte, non gli anelli.
    let tw = (100..=150).rev().step_by(5).map(|x| x as f32).find(|x| sum(*x) + 26.0 * (n - 1.0) <= room).unwrap_or(100.0);
    let gap = ((room - sum(tw)) / (n - 1.0).max(1.0)).min(57.0);
    let cw = sum(tw) + gap * (n - 1.0) + 68.0;
    let (x0, y0) = ((w - cw) / 2.0, h - 172.0);
    g.rrect(x0, y0, cw, 136.0, 68.0, back, 1.0);
    let mut x = x0 + 24.0;
    for b in v {
        if b.comp == WATT {
            let u = g.width("W", Font::FBold, 26.0);
            let k = ((124.0 - u) / g.width(&b.heat, Font::FBold, 62.0).max(1.0)).min(1.0);
            let e = g.text(&b.heat, x, y0 + 90.0, Font::FBold, 62.0 * k, legible(b.c, [back; 2]), 1.0, Al::L);
            g.text("W", x + e + 8.0, y0 + 90.0, Font::FBold, 26.0, t, 1.0, Al::L);
        } else {
            g.ring(x + 48.0, y0 + 68.0, 42.0, 9.0, b.frac, b.c, t);
            fit(g, &b.heat, x + 49.0, y0 + 77.5, 66.0, Font::FBold, 27.0, t, Al::C);
            b.head(g, x + 114.0, y0 + 62.0, tw, 23.0, [t, mix(back, t, 0.85)]);
            fit(g, &b.short.join(", "), x + 114.0, y0 + 89.0, tw, Font::FMed, 19.0, mix(back, t, 0.85), Al::L);
        }
        x += slot(b, tw) + gap;
    }
}
/// Scorrimento delle onde.
const SLIDE: f32 = 900.0;
/// Marea: RAM, CPU e GPU dell'ultimo minuto come tre onde una davanti all'altra.
fn tide(g: &Gfx, s: &Scene, p: &Palette, v: &[Val], w: f32, h: f32) {
    let (bg, tall) = (p[BG], 330.0);
    let (t, one) = (ink(bg), digits_ink(p, bg));
    let (dx, dy) = drift(&s.d.time, 36, 10);
    g.rect(0.0, 0.0, w, h, bg);
    let day = s.date();
    let (x, mut y) = (80.0 + dx, 116.0 + dy + ((h - SIZE.1) / 2.0).round());
    if day.is_empty() { y -= 24.0 } else { g.text(&day, x, y - 26.0, Font::FBold, 28.0, t, 1.0, Al::L); }
    let l = tinted(Theme::Capsula, bg, one);
    s.clock(g, &l, false, x, y, 232.0);
    if s.secs() {
        let two = |t: &Time| format!("{:02}", t.wSecond);
        let small = tinted(Theme::Capsula, bg, digits_ink(&[p[WATT]; 9], bg));
        row(g, &small, s.flip(0.0), &two(&s.d.time), &two(&s.old.time), x + flaps_w(false, 232.0) + 46.0, y + 136.0, 96.0);
    }
    // Ogni onda parte da un'altezza sua, `from`, e oscilla di `by`: così si vedono tutte e tre anche a PC fermo.
    let wave = |q: &VecDeque<f32>, hi: f32, [from, by]: [f32; 2], c: u32, a: f32, line: bool, slide: f32| {
        // Appena avviata la HUD mancano dei secondi: valgono quanto il primo.
        let first = q.iter().copied().find(|x| !x.is_nan()).unwrap_or(0.0);
        let q: Vec<f32> = std::iter::repeat_n(first, 61usize.saturating_sub(q.len())).chain(q.iter().copied()).collect();
        // Un punto in più a sinistra, da cui l'onda scorre via.
        let step = w / 58.0;
        let raw = points(&q, 60, slide - step, h - tall + 6.0, w + step, tall - 12.0, -from * hi / by, (1.0 - from) * hi / by);
        // Curve morbide: tra un secondo e l'altro si passa con dolcezza.
        let mut v = Vec::with_capacity(raw.len() * 6);
        for p in raw.windows(2) { for k in 0..6 { let f = k as f32 / 6.0; v.push(crate::sys::Vector2 { x: p[0].x + (p[1].x - p[0].x) * f, y: p[0].y + (p[1].y - p[0].y) * ease(f) }) } }
        v.extend(raw.last());
        let c = mix(bg, c, a);
        g.curve(&v, h + 8.0, (if line { p[GPU] } else { c }, if line { 5.0 } else { 1.0 }), Some((c, 1.0)));
    };
    let hist = s.hist;
    let sea = || {
        let slide = (1.0 - ease(s.ms / SLIDE)) * w / 58.0;
        wave(&hist.ram, s.d.ram_tot.unwrap_or(32.0), [0.62, 0.36], p[RAM], 0.12, false, slide);
        wave(&hist.cpu, top(&hist.cpu, 24.0, 104.0), [0.36, 0.56], p[CPU], 0.3, false, slide);
        wave(&hist.gpu, top(&hist.gpu, 17.0, 104.0), [0.12, 0.6], p[GPU], 0.62, true, slide);
        let n = v.len() as f32;
        let pw = ((w - 160.0 - 20.0 * (n - 1.0)) / n).min(400.0);
        for (i, b) in v.iter().enumerate() {
            let (px, py) = (80.0 + (pw + 20.0) * i as f32, h - 140.0);
            g.rrect(px, py, pw, 92.0, 46.0, bg, 1.0);
            let used = fit(g, &b.heat, px + pw - 30.0, py + 61.0, pw * 0.42, Font::FBold, 44.0, legible(b.c, [bg; 2]), Al::R);
            let det = if b.comp == WATT { "GPU+CPU".into() } else { b.short.join(", ") };
            b.head(g, px + 30.0, py + 41.0, pw - 60.0 - used - 12.0, 21.0, [t, mix(bg, t, 0.88)]);
            fit(g, &det, px + 30.0, py + 66.0, pw - 60.0 - used - 12.0, Font::FMed, 18.0, mix(bg, t, 0.88), Al::L);
        }
        if let Some(m) = s.song()[0] { song_pill(g, m, p[SONG], [80.0, if v.is_empty() { h - 124.0 } else { h - 232.0 }, 76.0], bg) }
    };
    if s.ms < f32::MAX { g.live([0.0, h - tall, w, tall], (bg, 1.0), sea) } else if !g.redoing() { sea() }
}

// ---------- Solari ----------
/// Tabellone: ora, minuti e secondi in grande e una riga di palette per dato.
fn board(g: &Gfx, s: &Scene, p: &Palette, v: &[Val], w: f32, h: f32) {
    let (bg, solid, day, [song, before]) = (p[BG], s.cfg.solid, s.date(), s.song());
    // Il brano è una riga come le altre.
    let n = v.len() + song.is_some() as usize;
    let t = ink(bg);
    g.rect(0.0, 0.0, w, h, bg);
    let head = if day.is_empty() { 0.0 } else { 42.0 };
    // Cinque o sei righe ci stanno solo più basse.
    let (rh, step) = match n { 0..=4 => (58.0, 82.0), 5 => (48.0, 64.0), _ => (42.0, 54.0) };
    let rows = if n > 0 { 36.0 + step * n as f32 - (step - rh) } else { 0.0 };
    let (dx, dy) = drift(&s.d.time, 10, 9);
    let (x0, y0, tw) = (((w - 1180.0) / 2.0).round() + dx, ((h - head - 262.0 - rows) / 2.0 - 8.0).round() + dy, 1180.0);
    if !day.is_empty() { g.text(&day, x0, y0 + 24.0, Font::Bold, 24.0, t, 1.0, Al::L); }
    s.clock(g, &solari(p, solid, CLOCK, 0, bg), s.secs(), x0 + ((tw - flaps_w(s.secs(), 262.0)) / 2.0).round(), y0 + head, 262.0);
    // I dettagli prendono tutte le palette che ci stanno.
    let (a, b, one) = (row_w(4, rh), row_w(5, rh), row_w(2, rh) - row_w(1, rh));
    let cells = ((tw - a - b - 60.0 + 3.0) / one) as usize;
    let gap = ((tw - a - b - row_w(cells, rh)) / 2.0).floor();
    let was = values_old(s, p);
    for (i, r) in v.iter().enumerate() {
        let (l, y) = (solari(p, solid, r.comp, 0, bg), y0 + head + 262.0 + 36.0 + step * i as f32);
        let parts = |r: &Val| [left(&r.name.to_uppercase(), 4), right(&r.load, 5), left(&pack(&r.all().iter().map(|s| { let s = s.to_uppercase(); [" W", " GB", " MHZ", " GHZ"].iter().fold(s, |s, u| s.replace(u, u.trim_start())) }).collect::<Vec<_>>(), cells), cells)];
        for ((new, old), x) in parts(r).iter().zip(parts(&was[i]).iter()).zip([x0, x0 + a + gap, x0 + a + b + gap * 2.0]) { row(g, &l, s.flip(0.0), new, old, x, y, rh); }
    }
    let Some(m) = song else { return };
    let (l, y) = (solari(p, solid, SONG, 0, bg), y0 + head + 262.0 + 36.0 + step * v.len() as f32);
    row(g, &l, s.flip(0.0), &left("♪", 4), &left(if before.is_some() { "♪" } else { "" }, 4), x0, y, rh);
    row(g, &l, s.flip(0.0), &right(&m.short(), 5), &right(&before.map(|m| m.short()).unwrap_or_default(), 5), x0 + a + gap, y, rh);
    title(g, (p, solid, 0, bg), s.flip(0.0), (m, &s.d.time), (before, &s.old.time), cells, true, [x0 + a + b + gap * 2.0, y, rh]);
}
/// Gli stessi valori un secondo prima: le palette cadono da quelli.
fn values_old<'a>(s: &'a Scene, p: &Palette) -> Vec<Val<'a>> { values(&Scene { cfg: s.cfg, d: s.old, old: s.old, hist: s.hist, ms: s.ms }, p).into_iter().map(|v| Val { q: &s.hist.gpu, ..v }).collect() }

/// Cifre di cinque palette per sette, una riga per numero.
const DIGIT: [[u8; 7]; 10] = [[14, 17, 19, 21, 25, 17, 14], [4, 12, 4, 4, 4, 4, 14], [14, 17, 1, 2, 4, 8, 31], [31, 2, 4, 2, 1, 17, 14], [2, 6, 10, 18, 31, 2, 2], [31, 16, 30, 1, 1, 17, 14], [6, 8, 16, 30, 17, 17, 14], [31, 1, 2, 4, 8, 8, 8], [14, 17, 17, 14, 17, 17, 14], [14, 17, 17, 15, 1, 2, 12]];
/// La paletta in colonna `x`, riga `y` di un muro largo `cols` e alto `rows` è accesa? A ogni minuto le cifre si spostano di un posto.
fn lit(t: &Time, x: usize, y: usize, cols: usize, rows: usize) -> bool {
    let (dx, dy) = [(0, 0), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)][minute(t) % 9];
    let (x, y) = (x as i32 - (cols as i32 - 26) / 2 - dx, y as i32 - (rows as i32 - 7) / 2 - dy);
    let d = [t.wHour / 10, t.wHour % 10, t.wMinute / 10, t.wMinute % 10];
    (0..7).contains(&y) && [0, 6, 15, 21].iter().zip(d).any(|(c, d)| (0..5).contains(&(x - c)) && DIGIT[d as usize % 10][y as usize] >> (4 - (x - c)) & 1 == 1)
}
/// Ritardo dell'ultima paletta del muro, in basso a destra.
const WAVE: f32 = 520.0;
/// Muro: una parete di palette che forma l'ora e cade tutta, in diagonale, quando cambia il minuto. Sotto, una paletta al secondo.
fn wall(g: &Gfx, s: &Scene, p: &Palette, v: &[Val], w: f32, h: f32) {
    let (bg, l, t) = (p[BG], solari(p, s.cfg.solid, CLOCK, 0, p[BG]), ink(p[BG]));
    g.rect(0.0, 0.0, w, h, bg);
    let tone = |on: bool| if on { leaf_tones(l.digits()) } else { l.tones() };
    let (now, was, secs) = (&s.d.time, &s.old.time, s.secs());
    let [song, before] = s.song();
    let low = if v.is_empty() { if s.cfg.saver.clock[0] { 60.0 } else { 0.0 } } else { 246.0 } + if secs { 34.0 } else { 0.0 } + if song.is_some() { 60.0 } else { 0.0 };
    let (cols, rows) = (((w + 2.0) / 40.0).floor() as usize, ((h - low) / 40.0).round().max(9.0) as usize);
    let (px, py) = ((w + 2.0) / cols as f32, (h - low) / rows as f32);
    let all = s.new_minute();
    // Bordi a unità intere, così le fughe sono tutte uguali.
    let edge = |i: usize, p: f32| (i as f32 * p).round();
    if all || !g.redoing() {
        for y in 0..rows { for x in 0..cols {
            let r = [edge(x, px), edge(y, py) + 1.0, edge(x + 1, px) - edge(x, px) - 2.0, edge(y + 1, py) - edge(y, py) - 2.0];
            pixel(g, bg, all.then(|| s.flip(WAVE * (x * 3 + y * 4) as f32 / ((cols - 1) * 3 + (rows - 1) * 4) as f32)), tone(lit(now, x, y, cols, rows)), tone(lit(was, x, y, cols, rows)), r);
        } }
    }
    let mut y = edge(rows, py) + 12.0;
    if secs {
        for i in 0..60 {
            let (a, b) = (i <= now.wSecond as usize, i <= was.wSecond as usize);
            let (x0, x1) = (edge(i, (w + 2.0) / 60.0), edge(i + 1, (w + 2.0) / 60.0));
            // Allo scoccare del minuto si chiudono una dopo l'altra.
            pixel(g, bg, (a != b && s.ms < f32::MAX).then(|| s.flip(if now.wSecond < was.wSecond { 8.0 * i as f32 } else { 0.0 })), tone(a), tone(b), [x0, y, x1 - x0 - 2.0, 22.0]);
        }
        y += 34.0;
    }
    let day = s.date();
    if !day.is_empty() { g.text(&day, 42.0, y + 33.0, Font::Bold, 24.0, t, 1.0, Al::L); }
    if let Some(m) = song {
        // Il titolo sulle palette, accanto chi suona e a che punto è.
        let y = if day.is_empty() { y + 6.0 } else { y + 48.0 };
        let x = 66.0 + title(g, (p, s.cfg.solid, 0, bg), s.flip(0.0), (m, &s.d.time), (before, &s.old.time), 24, false, [42.0, y, 44.0]);
        let tw = g.text(&m.time(), w - 42.0, y + 30.5, Font::Bold, 24.0, t, 1.0, Al::R);
        brief(g, &m.artist, x, y + 30.5, w - 42.0 - tw - 24.0 - x, Font::Bold, 24.0, t);
    }
    if v.is_empty() { return }
    let n = v.len() as f32;
    let fh = (40..=92).rev().map(|x| x as f32).find(|x| row_w(4, *x) * n + 24.0 * (n - 1.0) <= w - 84.0).unwrap_or(40.0);
    let gap = if n > 1.0 { (w - 84.0 - row_w(4, fh) * n) / (n - 1.0) } else { 0.0 };
    let old = values_old(s, p);
    for (i, b) in v.iter().enumerate() {
        let (x, cw) = ((42.0 + (row_w(4, fh) + gap) * i as f32).round(), row_w(4, fh));
        let text = |b: &Val| right(&if b.comp == WATT && b.heat.len() < 4 { format!("{}W", b.heat) } else { b.heat.clone() }, 4);
        row(g, &solari(p, s.cfg.solid, b.comp, 0, bg), s.flip(0.0), &text(b), &text(&old[i]), x, h - 174.0 + (92.0 - fh), fh);
        fit(g, &if b.comp == WATT { b.short.join(", ") } else { [b.name.to_string()].into_iter().chain(b.short.iter().cloned()).collect::<Vec<_>>().join(", ") }, x, h - 50.0, cw.max(200.0), Font::Bold, 21.0, t, Al::L);
        if let Some(c) = &b.clock { g.text(c, x, h - 23.0, Font::Bold, 21.0, t, 1.0, Al::L); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(h: u16, m: u16, s: u16) -> Time { Time { wHour: h, wMinute: m, wSecond: s, ..crate::demo::data(0).time } }
    /// In ogni stile, forma dello schermo e quantità di valori l'animazione dà gli stessi pixel di un disegno completo, e alla fine è tutto fermo.
    #[test]
    fn animazione_del_salvaschermo() {
        let res = crate::gfx::Res::new().unwrap();
        let (mut a, mut b) = (Gfx::new(&res).unwrap(), Gfx::new(&res).unwrap());
        let hist = crate::demo::history(1);
        for style in 0..STYLES { for (w, h) in [SIZE, (1720.0, 720.0), (1280.0, 1800.0)] { for (n, tune, from) in [(0, false, at(21, 47, 35)), (4, false, at(20, 59, 59)), (5, false, at(21, 47, 35)), (0, true, at(21, 47, 35)), (4, true, at(20, 59, 59)), (5, true, at(21, 47, 35))] {
            let mut cfg = Config::default();
            cfg.saver.values = std::array::from_fn(|i| if i == TUNE { tune } else { i < n });
            let (d, old) = (Data { time: if from.wMinute == 59 { at(21, 0, 0) } else { at(21, 47, 36) }, ..crate::demo::data(0) }, Data { time: from, ..crate::demo::data(-1) });
            let scene = |ms| Scene { cfg: &cfg, d: &d, old: &old, hist: &hist, ms };
            a.begin(w as i32, h as i32, 1.0).unwrap(); draw(&a, &scene(0.0), style, w, h); a.end().unwrap();
            let span = scene(0.0).span(style);
            assert!(span < 980.0, "{style}: {span}");
            for ms in [150.0, span * 0.6, span] {
                a.redo(|| draw(&a, &scene(ms), style, w, h));
                b.begin(w as i32, h as i32, 1.0).unwrap(); draw(&b, &scene(ms), style, w, h); b.end().unwrap();
                assert!(a.like(&b), "stile {style} {w}x{h} valori {n} a {ms}");
            }
            // Finito il giro, il fermo immagine è lo stesso: nessuna paletta resta a metà.
            b.begin(w as i32, h as i32, 1.0).unwrap(); draw(&b, &scene(f32::MAX), style, w, h); b.end().unwrap();
            assert!(a.like(&b), "stile {style} {w}x{h} valori {n}: fine diversa dal fermo");
            // Se non cambia niente non parte nessuna animazione.
            b.begin(w as i32, h as i32, 1.0).unwrap(); draw(&b, &Scene { old: &d, ..scene(f32::MAX) }, style, w, h); b.end().unwrap();
            assert!(!b.moves(), "stile {style}: si muove da fermo");
        } } }
    }
    #[test]
    fn deriva_senza_salti() {
        for n in [6, 8, 9, 10, 12, 15, 20, 36] { for m in 0..1440 { assert!((sway(m, n) - sway((m + 1) % 1440, n)).abs() <= 1.0 && sway(m, n).abs() <= n as f32, "{n} {m}") } }
    }
    /// Le cifre stanno sempre intere nel muro e cambiano posto.
    #[test]
    fn cifre_nel_muro() {
        let count = |t: &Time, c, r| (0..r).flat_map(|y| (0..c).map(move |x| (x, y))).filter(|(x, y)| lit(t, *x, *y, c, r)).count();
        for m in 0..1440u16 { let t = at(m / 60, m % 60, 0); let want: u32 = [t.wHour / 10, t.wHour % 10, t.wMinute / 10, t.wMinute % 10].iter().flat_map(|d| DIGIT[*d as usize]).map(|r| r.count_ones()).sum(); for (c, r) in [(32, 11), (43, 9), (32, 40)] { assert_eq!(count(&t, c, r), want as usize, "{m} {c}x{r}") } }
    }
}
