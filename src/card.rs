//! Cartolina di fine partita, una per tema: si guarda nel pannello e si copia come immagine.
use crate::config::*;
use crate::gfx::{Al, Font, Gfx};
use crate::lang::{tr, K};
use crate::session::Summary;
use crate::ui::*;
use windows::Win32::Foundation::SYSTEMTIME;

/// Misure di disegno; l'immagine copiata è tre volte tanto.
pub const CARD: (f32, f32) = (360.0, 450.0);

pub fn when(day: [u16; 3], fmt: &str) -> Option<String> { (day[0] > 0).then(|| date(&SYSTEMTIME { wYear: day[0], wMonth: day[1], wDay: day[2], ..Default::default() }, fmt)) }
/// Ore e minuti corti, per le palette.
pub fn short(s: u32) -> String { format!("{}H{:02}", s / 3600, s / 60 % 60) }
/// Il punto peggiore di ogni tratto: un calo breve non deve sparire nella media.
pub fn squeeze(v: &[f32], n: usize) -> Vec<f32> {
    if v.is_empty() { return vec![] }
    (0..n).map(|i| { let (a, b) = (i * v.len() / n, ((i + 1) * v.len() / n).max(i * v.len() / n + 1)); v[a..b.min(v.len())].iter().copied().fold(f32::MAX, f32::min) }).collect()
}
/// Colonne fatte di palette impilate, dal basso. Con `body` solo le due in cima hanno il colore `c`: in grande sarebbe un muro.
pub fn columns(g: &Gfx, v: &[f32], n: usize, [x, y, w, h]: [f32; 4], c: u32, body: Option<u32>, bg: u32, k: f32) {
    let (v, hi) = (squeeze(v, n), v.iter().copied().fold(1.0, f32::max) * 1.06);
    let step = w / n as f32;
    for (i, f) in v.iter().enumerate() {
        let (cx, t) = (x + step * i as f32, (f / hi * h / (9.0 * k)).round() * 9.0 * k);
        g.rect(cx, y + h - t, step - 2.0 * k, t, body.unwrap_or(c));
        if body.is_some() { g.rect(cx, y + h - t, step - 2.0 * k, t.min(18.0 * k), c) }
    }
    let mut ly = y + h - 7.0 * k;
    while ly > y { g.rect(x, ly - 2.0 * k, w, 2.0 * k, bg); ly -= 9.0 * k }
}

/// Disegna la cartolina di `s` larga `w` nel punto dato, con i colori `p` del tema.
pub fn card(g: &Gfx, theme: Theme, p: &Palette, solid: bool, s: &Summary, x: f32, y: f32, w: f32) {
    let k = w / CARD.0;
    let r = |a: f32, b: f32, c: f32, d: f32| [x + a * k, y + b * k, c * k, d * k];
    // Testo alla posizione data, stretto quanto serve per stare in `mw`.
    let text = |s: &str, dx: f32, dy: f32, mw: f32, f: Font, size: f32, c: u32, al: Al| {
        let size = size * k;
        g.text(s, x + dx * k, y + dy * k, f, size * (mw * k / g.width(s, f, size).max(1.0)).min(1.0), c, 1.0, al) / k
    };
    let bg = p[BG];
    let t = ink(bg);
    let has = |x: f32| (x > 0.0).then_some(x);
    let game = if s.game.is_empty() { tr(K::Last) } else { &s.game };
    let (day, pct) = (when(s.day, "d MMMM yyyy").unwrap_or_default(), s.held_pct());
    let (avg, low, gpu, cpu) = (n0(has(s.avg)), n0(has(s.low)), with(has(s.gpu), "°").unwrap_or("–".into()), with(has(s.cpu), "°").unwrap_or("–".into()));
    let who = pct.map(|p| (0..3).max_by_key(|i| p[*i]).unwrap_or(0));
    let (body, bold) = if theme == Theme::Capsula { (Font::FMed, Font::FBold) } else { (Font::Bold, Font::Bold) };
    let names = ["GPU", "CPU", tr(K::Cap)];
    // Chi ha frenato: frase, barra a tre pezzi, percentuali. `y` è la linea di base della frase.
    let held = |dy: f32, m: f32, c: [u32; 3], round: f32| {
        let (Some(pct), Some(i)) = (pct, who) else { return };
        text(tr([K::HeldGpu, K::HeldCpu, K::HeldCap][i]), m, dy, 360.0 - m * 2.0, bold, 14.0, t, Al::L);
        let (mut bx, tot) = (m, 360.0 - m * 2.0 - 4.0);
        for (v, c) in pct.iter().zip(c) {
            let bw = tot * *v as f32 / 100.0;
            if bw >= 1.0 { let [a, b, w, h] = r(bx, dy + 9.0, bw, 12.0); if round > 0.0 { g.rrect(a, b, w, h, round * k, c, 1.0) } else { g.rect(a, b, w, h, c) } }
            bx += bw + 2.0;
        }
        for (i, (px, al)) in [(m, Al::L), (180.0, Al::C), (360.0 - m, Al::R)].into_iter().enumerate() { text(&format!("{} {}%", names[i], pct[i]), px, dy + 38.0, 130.0, bold, 13.0, t, al); }
    };
    let foot = |dy: f32, m: f32| { text(&day, m, dy, 170.0, body, 13.0, t, Al::L); text("Minimal Rust HUD", 360.0 - m, dy, 150.0, body, 13.0, t, Al::R); };
    let fill = |a: f32, b: f32, c: f32, d: f32, col: u32| { let [a, b, c, d] = r(a, b, c, d); g.rect(a, b, c, d, col) };
    fill(0.0, 0.0, CARD.0, CARD.1, bg);
    match theme {
        Theme::Blocchi => {
            // Senza la parte su chi ha frenato, il grafico prende il suo spazio.
            let (tiles, f) = (if pct.is_some() { 252.0 } else { 324.0 }, ink(p[FPS]));
            fill(0.0, 0.0, 360.0, tiles, p[FPS]);
            let used = text(&dur(s.secs), 342.0, 33.0, 130.0, bold, 14.0, f, Al::R);
            text(game, 18.0, 34.0, 310.0 - used, bold, 18.0, f, Al::L);
            let n = text(&avg, 15.0, 122.0, 260.0, Font::Wide, 98.0, f, Al::L);
            text(tr(K::AvgFps), 15.0 + n + 11.0, 122.0, 325.0 - n - 11.0, bold, 16.0, f, Al::L);
            let ([a, b, c, d], (lo, hi)) = (r(0.0, 138.0, 360.0, tiles - 138.0), fps_range(s.fps.iter().copied()));
            g.curve(&points(&s.fps, s.fps.len(), a, b, c, d, lo, hi), b + d, (f, 2.5 * k), Some((mix(p[FPS], f, 0.2), 1.0)));
            for (i, (l, v, c)) in [("GPU max", &gpu, p[GPU]), ("CPU max", &cpu, p[CPU]), (tr(K::Low), &low, p[RAM])].into_iter().enumerate() {
                let tx = 120.0 * i as f32;
                fill(tx, tiles, 120.0, 82.0, c);
                text(l, tx + 18.0, tiles + 27.0, 96.0, bold, 14.0, ink(c), Al::L);
                text(v, tx + 17.0, tiles + 64.0, 96.0, Font::Wide, 36.0, ink(c), Al::L);
            }
            held(tiles + 82.0 + 27.0, 18.0, [p[GPU], p[CPU], mix(bg, 0xffffff, 0.45)], 0.0);
            foot(434.0, 18.0);
        }
        Theme::Capsula => {
            let used = text(&dur(s.secs), 336.0, 38.0, 130.0, bold, 14.0, t, Al::R);
            text(game, 24.0, 39.0, 300.0 - used, bold, 18.0, t, Al::L);
            // La partita come un giro d'orologio: una tacca ogni tratto, lunga e chiara dove ha rallentato.
            let (cy, rad) = (166.0, 1.13);
            for (i, f) in squeeze(&s.fps, 120).iter().enumerate() {
                let (sin, cos) = (i as f32 / 120.0 * std::f32::consts::TAU).sin_cos();
                let bad = *f < s.avg * 0.88;
                let at = |q: f32| (x + (180.0 + q * rad * sin) * k, y + (cy - q * rad * cos) * k);
                g.dash(at(if bad { 66.0 } else { 83.0 }), at(94.0), if bad { t } else { p[FPS] }, 1.0, if bad { 4.4 } else { 3.0 } * k);
            }
            text(&avg, 180.0, 180.0, 130.0, bold, 62.0, t, Al::C);
            text(tr(K::AvgFps), 180.0, 203.0, 120.0, bold, 15.0, t, Al::C);
            for (i, (l, v)) in [(tr(K::Low), &low), ("GPU max", &gpu), ("CPU max", &cpu)].into_iter().enumerate() {
                let (tx, al) = [(24.0, Al::L), (180.0, Al::C), (336.0, Al::R)][i];
                text(v, tx, 318.0, 100.0, bold, 25.0, t, al);
                text(l, tx, 337.0, 100.0, body, 14.0, t, al);
            }
            let two = if p[GPU] == p[CPU] { mix(bg, p[GPU], 0.55) } else { p[CPU] };
            held(368.0, 24.0, [p[GPU], two, mix(bg, 0xffffff, 0.38)], 6.0);
            foot(430.0, 24.0);
        }
        Theme::Solari => {
            let m = 18.0;
            let line = |a: &str, b: &str, i: usize, n: usize, dy: f32| {
                // Palette quanto basta per il nome: corte si ingrandiscono fino a riempire la riga.
                let h = (20..=400).rev().map(|h| h as f32 / 10.0).find(|h| row_w(n, h * k) <= 324.0 * k).unwrap_or(10.0).min(39.0);
                let s = left(&(left(a, n - b.chars().count()) + b), n).to_uppercase();
                row(g, &solari(p, solid, i, 0, bg), 0.0, &s, &s, x + m * k, y + (dy + (39.0 - h) / 2.0) * k, h * k);
            };
            let avg_name = Some(tr(K::AvgFps)).filter(|s| s.chars().count() <= 8).unwrap_or("FPS");
            let mut dy = 18.0;
            let rows = [(tr(K::Duration), short(s.secs), CLOCK), (avg_name, avg, FPS), (tr(K::Low), low, RAM), ("GPU max", gpu, GPU), ("CPU max", cpu, CPU), (tr(K::Brake), who.map_or(String::new(), |i| ["GPU", "CPU", "CAP"][i].into()), GPU)];
            line(game, "", FPS, game.chars().count().clamp(12, 24), dy);
            for (a, b, i) in rows { if b.is_empty() { continue } dy += 43.0; line(a, &b, i, 12, dy) }
            dy += 46.0;
            let l = solari(p, solid, FPS, 0, bg);
            let end = if pct.is_some() { 382.0 } else { 416.0 };
            let [a, b, c, d] = r(m, dy, 324.0, end - dy);
            columns(g, &s.fps, 48, [a, b, c, d], if solid { p[FPS] } else { l.digits() }, None, bg, k);
            if let (Some(pct), Some(i)) = (pct, who) {
                text(tr([K::HeldGpu, K::HeldCpu, K::HeldCap][i]), m, 399.0, 324.0, bold, 13.0, t, Al::L);
                for (i, (px, al)) in [(m, Al::L), (180.0, Al::C), (360.0 - m, Al::R)].into_iter().enumerate() { text(&format!("{} {}%", names[i], pct[i]), px, 417.0, 130.0, body, 13.0, t, al); }
            }
            foot(437.0, m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn i_cali_non_spariscono() {
        let mut v = vec![100.0; 200]; v[77] = 40.0;
        assert_eq!(squeeze(&v, 48).iter().filter(|x| **x == 40.0).count(), 1);
        assert_eq!((squeeze(&[5.0, 7.0], 4), squeeze(&[], 4).len(), short(6480), short(59)), (vec![5.0, 5.0, 7.0, 7.0], 0, "1H48".into(), "0H00".into()));
    }
}
