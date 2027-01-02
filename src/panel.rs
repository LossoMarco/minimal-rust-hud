//! Il pannello per il desktop: sessione, dati dal vivo e quattro schede di comandi (Aspetto, Avvisi, Altro, Storico).
use crate::card::{card, columns, when, CARD};
use crate::config::*;
use crate::gfx::{Al, Font, Gfx};
use crate::lang::{nth, put, tr, K, LANGS};
use crate::music::Song;
use crate::saver;
use crate::session::Summary;
use crate::ui::*;
use crate::update::{Step, NOW};
use crate::sys::Vector2;
use Theme::*;

pub const PANEL: (f32, f32) = (1280.0, 900.0);
pub const PANEL_MIN: (f32, f32) = (1120.0, 870.0);
pub const THUMB: f32 = 20.0;
/// Quanto vale ogni cifra: secondi per il timer (minuti e secondi), minuti per la sveglia (ore e minuti).
pub const DIGITS: [u32; 4] = [600, 60, 10, 1];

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
    /// Come `fit`, per nomi di giochi e programmi: possono essere lunghi quanto vogliono.
    fn free(&self, s: &str, x: f32, y: f32, w: f32, f: Font, size: f32, c: u32) -> f32 { self.g.text(s, x, y, f, size * (w / self.g.width(s, f, size).max(1.0)).min(1.0), c, 1.0, Al::L) }
    fn title(&self, s: &str, x: f32, y: f32, w: f32) { self.fit(s, x, y, w, self.k.bold, 20.0, self.k.ink, 1.0, Al::L); }
    fn button(&mut self, s: &str, x: f32, y: f32, w: f32, on: bool, a: Act) { self.tile(s, [x, y, w, 44.0], on, a, self.k.bg, self.k.ink) }
    /// Pulsante su sfondo `bg`: pieno del colore del testo `t` se acceso.
    fn tile(&mut self, s: &str, r: [f32; 4], on: bool, a: Act, bg: u32, t: u32) { let c = if on { t } else if bg == self.k.bg { self.k.off } else { mix(bg, t, 0.13) }; self.paint(s, r, c, on, a, bg, t) }
    fn paint(&mut self, s: &str, [x, y, w, h]: [f32; 4], c: u32, on: bool, a: Act, bg: u32, t: u32) {
        let mut c = c;
        if self.v.hover == Some(a) { c = mix(c, if on { bg } else { t }, 0.14) }
        self.g.rrect(x, y, w, h, self.k.radius, c, 1.0);
        self.fit(s, x + w / 2.0, y + h / 2.0 + 5.5, w - 12.0, self.k.bold, if h < 38.0 { 14.0 } else { 15.0 }, ink(c), 1.0, Al::C);
        self.hits.push(([x, y, w, h], a));
    }
    fn tabs(&mut self, x: f32, y: f32, w: f32) {
        let bw = (w - 24.0) / 4.0;
        for (i, s) in [K::TabLook, K::TabAlerts, K::TabMore, K::TabHistory].map(tr).into_iter().enumerate() { self.button(s, x + (bw + 8.0) * i as f32, y, bw, self.v.ui.tab == i, Act::Tab(i)) }
    }
    fn themes(&mut self, x: f32, y: f32, w: f32) {
        let bw = (w - 16.0) / 3.0;
        for (i, (t, s)) in THEMES.into_iter().zip(theme_names()).enumerate() { self.button(s, x + (bw + 8.0) * i as f32, y, bw, self.v.cfg.theme == t, Act::Theme(t)) }
    }

    // ---------- aspetto ----------
    fn metrics(&mut self, x: f32, y: f32, w: f32, rows: usize) -> f32 {
        self.title(tr(K::Show), x, y + 16.0, w);
        let v = self.v;
        // Nell'ordine in cui compaiono nella HUD, con gli stessi nomi dei colori.
        let show = |s, i: usize| (s, v.cfg.show[i], Act::Toggle(i));
        let names = [show("FPS", 0), show(tr(K::GpuT), 1), show(tr(K::GpuU), 2), show("GPU MHz", CLOCKS), show(tr(K::Vram), 3), show(tr(K::CpuT), 4), show(tr(K::CpuU), 5), show("CPU GHz", CLOCKS + 1), show("RAM", 6), show("RAM MHz", CLOCKS + 2), show("Watt", 7), show("Ping", PING), show(tr(K::Music), MUSIC), show(tr(K::Clock), TIME),
            (tr(K::MinMax), v.cfg.minmax, Act::MinMax), (tr(K::Rhythm), v.cfg.rhythm, Act::Rhythm)];
        // Margini dei pulsanti ridotti finché le righe non bastano; nella colonna stretta, piuttosto che scritte minuscole, una riga in più e tutte un po' più basse.
        let narrow = rows == 4;
        let (mut boxes, mut bh) = (vec![], 38.0);
        for (pad, size, more) in [(32.0, 15.0, 0), (24.0, 15.0, 0), (18.0, 15.0, 0), (18.0, 14.0, 0), (16.0, 14.0, 1), (16.0, 13.0, 1), (14.0, 12.0, 1)] {
            let rows = rows + if narrow { more } else { 0 };
            bh = if rows == 5 { 36.0 } else { 38.0 };
            let (mut bx, mut by, step) = (x, y + 30.0, bh + 6.0);
            boxes.clear();
            for (m, ..) in names {
                let bw = (self.g.width(m, self.k.bold, size) + pad).round();
                if bx + bw > x + w { bx = x; by += step }
                boxes.push((bx, by, bw));
                bx += bw + if rows == 5 { 6.0 } else { 7.0 };
            }
            if by <= y + 30.0 + step * (rows - 1) as f32 { break }
        }
        for ((m, on, a), b) in names.into_iter().zip(&boxes) {
            self.tile(m, [b.0, b.1, b.2, bh], on, a, self.k.bg, self.k.ink);
        }
        boxes[boxes.len() - 1].1 + bh - y
    }
    /// Mini schermo: il segno pieno è la HUD, gli altri sono i punti predefiniti cliccabili.
    fn place(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.title(tr(K::Position), x, y + 16.0, w);
        self.fit(tr(K::Drag), x, y + 32.0 + h + 19.0, w + 12.0, self.k.body, 14.0, self.k.ink, 0.85, Al::L);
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
    /// Con `inline` titolo, cursore e valore stanno sulla stessa riga.
    fn slider(&mut self, i: usize, x: f32, y: f32, w: f32, inline: bool) {
        let (g, k, v) = (self.g, &self.k, self.v);
        let (lo, hi, _) = SLIDERS[i];
        self.title(tr([K::Size, K::Clear, K::Average, K::Volume][i]), x, y + 16.0, if inline { 120.0 } else { w - 48.0 });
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
        let hh = if inline { 32.0 } else { 36.0 };
        self.hits.push(([x, cy - hh / 2.0, w, hh], Act::Slide(i)));
    }
    fn colors(&mut self, x: f32, y: f32) -> f32 {
        let (g, cfg) = (self.g, self.v.cfg);
        let p = *cfg.palette();
        // Un campione per ogni cosa colorata, con il nome che ha nella HUD.
        let parts = [(FPS, "FPS"), (GPU, "GPU"), (CPU, "CPU"), (RAM, "RAM"), (WATT, "Watt"), (NET, "Ping"), (SONG, tr(K::Music)), (CLOCK, tr(K::Clock)), (BG, tr(K::Background))];
        let (pick, side) = (self.v.ui.pick, [x + 180.0, y - 7.0, 172.0, 32.0]);
        self.title(pick.and_then(|p| parts.iter().find(|x| x.0 == p)).map_or(tr(K::Colors), |x| x.1), x, y + 16.0, 150.0);
        // I colori del gioco in corso, se si riescono a ricavare.
        if let Some(i) = pick { self.tile(tr(K::Close), side, false, Act::Pick(i), self.k.bg, self.k.ink) } else { self.tile(tr(K::GameColors), side, cfg.game_colors, Act::GameColors, self.k.bg, self.k.ink) }
        let r = self.k.radius.min(14.0);
        for (n, (i, l)) in parts.into_iter().enumerate() {
            let (bx, by) = (x + 72.0 * (n % 5) as f32, y + 32.0 + 50.0 * (n / 5) as f32);
            let hot = self.v.hover == Some(Act::Pick(i)) || pick == Some(i);
            g.rrect(bx, by, 64.0, 28.0, r, p[i], 1.0);
            g.outline(bx + 0.5, by + 0.5, 63.0, 27.0, r, self.k.ink, if hot { 1.0 } else { 0.35 }, if hot { 2.0 } else { 1.0 });
            // Mentre si sceglie, gli altri campioni passano in secondo piano.
            self.fit(l, bx + 32.0, by + 43.0, 70.0, if pick == Some(i) { self.k.bold } else { self.k.body }, 13.0, self.k.ink, if pick.is_some_and(|p| p != i) { 0.6 } else if pick.is_some() { 1.0 } else { 0.85 }, Al::C);
            self.hits.push(([bx, by, 64.0, 47.0], Act::Pick(i)));
        }
        if let Some(i) = pick { self.swatches(x, y + 140.0, p[i], Act::Paint); return 140.0 + 31.0 * 5.0 }
        // Solari ha anche le combinazioni di Blocchi, con una tinta di palette per riga.
        let sets = if cfg.theme == Solari { vec![2, 0] } else { vec![cfg.theme as usize] };
        for (s, t) in sets.iter().enumerate() {
            for (i, (_, c)) in PRESETS[*t].iter().enumerate() {
                let (bx, by, act) = (x + 72.0 * i as f32, y + 140.0 + 48.0 * s as f32, Act::Preset(s * 5 + i));
                let (hot, on) = (self.v.hover == Some(act), *c == p && (cfg.theme != Solari || cfg.solid == (*t == 0)));
                if *t == 2 {
                    g.rect(bx, by, 64.0, 26.0, c[BG]);
                    for (n, k) in [FPS, GPU, CPU, RAM].into_iter().enumerate() { row(g, &solari(c, false, k, 0, c[BG]), 0.0, "8", "8", bx + 3.0 + 15.0 * n as f32, by + 3.0, 20.0); }
                } else { for (n, k) in [FPS, GPU, CPU, RAM, WATT].into_iter().enumerate() { g.rect(bx + 12.8 * n as f32, by, 12.8, 26.0, c[k]) } }
                g.outline(bx - 1.5, by - 1.5, 67.0, 29.0, 0.0, self.k.ink, if on { 1.0 } else if hot { 0.7 } else { 0.3 }, if on { 2.5 } else { 1.0 });
                self.fit(nth(K::Presets, *t * 5 + i), bx + 32.0, by + 42.0, 70.0, self.k.body, 13.0, self.k.ink, 0.85, Al::C);
                self.hits.push(([bx, by, 64.0, 46.0], act));
            }
        }
        140.0 + 48.0 * sets.len() as f32
    }
    /// La tavolozza, disegnata come il tema: un mosaico in Blocchi, pillole in Capsula, palette in Solari. `now` è il colore in uso.
    fn swatches(&mut self, x: f32, y: f32, now: u32, act: impl Fn(usize) -> Act) {
        let (g, ink_) = (self.g, self.k.ink);
        let theme = self.v.cfg.theme;
        let r = if theme == Capsula { 13.5 } else { 0.0 };
        let (w, h) = if theme == Blocchi { (44.0, 31.0) } else { (40.0, 27.0) };
        for (i, c) in SWATCHES.into_iter().enumerate() {
            let (cx, cy, act) = (x + 44.0 * (i % 8) as f32, y + 31.0 * (i / 8) as f32, act(i));
            if theme == Solari {
                let [a, b] = leaf_tones(c);
                g.rect(cx, cy, w, 12.5, a);
                g.rect(cx, cy + 14.5, w, 12.5, b);
            } else { g.rrect(cx, cy, w, h, r, c, 1.0) }
            // I toni scuri si perderebbero nello sfondo.
            if theme != Blocchi && contrast(c, self.k.bg) < 1.35 { g.outline(cx + 0.5, cy + 0.5, w - 1.0, h - 1.0, r, ink_, 0.28, 1.0) }
            let (on, hot) = (c == now, self.v.hover == Some(act));
            if on || hot { g.outline(cx + 3.5, cy + 3.5, w - 7.0, h - 7.0, (r - 3.5).max(0.0), ink(c), if on { 1.0 } else { 0.6 }, if on { 2.5 } else { 1.5 }) }
            self.hits.push(([cx, cy, w, h], act));
        }
        if theme == Blocchi { g.outline(x - 0.5, y - 0.5, 353.0, 156.0, 0.0, ink_, 0.28, 1.0) }
    }
    /// Quando si sta usando il profilo di un gioco lo si dice, e si può tornare all'aspetto generale.
    fn profile(&mut self, x: f32, y: f32, w: f32) {
        if self.v.ui.game.is_empty() { return }
        self.fit(tr(K::Profile), x, y + 16.0, w, self.k.body, 15.0, self.k.ink, 0.85, Al::L);
        self.free(&self.v.ui.game, x, y + 40.0, w, self.k.bold, 20.0, self.k.ink);
        self.button(tr(K::Forget), x, y + 52.0, w, false, Act::Forget);
    }

    // ---------- avvisi e suoni ----------
    fn alert(&mut self, i: usize, x: f32, y: f32, w: f32) {
        let (cfg, k) = (self.v.cfg, (self.k.bg, self.k.ink));
        let (on, sel) = cfg.alert[i];
        // Con gli avvisi spenti le scelte restano visibili, a mezza tinta.
        let tone = |on: bool| if !on { self.k.off } else if cfg.alerts { k.1 } else { mix(k.0, k.1, 0.42) };
        let (yes, tones) = (tone(on), [0, 1, 2].map(|n| tone(on && sel as usize == n)));
        let name = tr([K::GpuT, K::CpuT, K::Vram, K::Ram, K::Stutter, K::Loss][i]);
        self.paint(name, [x, y, w - 150.0, 38.0], yes, on, Act::Alert(i), k.0, k.1);
        for (n, t) in ALERTS[i].0.iter().enumerate() {
            // Gli scatti si misurano rispetto alla propria media: un terzo, metà, due terzi.
            let s = if i == 4 { ["1/3", "1/2", "2/3"][n].to_string() } else { format!("{t}{}", ALERTS[i].1) };
            self.paint(&s, [x + w - 144.0 + 49.0 * n as f32, y, 46.0, 38.0], tones[n], on && sel as usize == n, Act::Limit(i, n), k.0, k.1);
        }
    }
    fn sounds(&mut self, x: f32, y: f32, w: f32) {
        self.title(tr(K::Sound), x, y + 16.0, w);
        for (i, s) in [K::SoundMin, K::SoundSec, K::SoundEnd].into_iter().enumerate() { self.tile(tr(s), [x, y + 30.0 + 46.0 * i as f32, w, 38.0], self.v.cfg.sounds()[i], Act::Sound(i), self.k.bg, self.k.ink) }
        self.slider(3, x, y + 178.0, w, true);
    }

    /// Le scorciatoie, due per riga: il pulsante fa la stessa cosa dei tasti, la matita accanto li cambia. Quelle della musica ci sono se la musica si mostra. Restituisce l'altezza.
    fn keys(&mut self, x: f32, y: f32, w: f32) -> f32 {
        self.title(tr(K::Keys), x, y + 16.0, w);
        let (v, y) = (self.v, y + 30.0);
        let (n, three) = (if v.cfg.show[MUSIC] { KEYS.len() } else { PLAIN }, w > 600.0);
        for (i, name) in [K::Theme, K::Expand, K::Hide, K::Panel, K::Pause, K::Previous, K::Next].map(tr).into_iter().enumerate().take(n) {
            // Dove c'è posto i tre comandi della musica stanno su una riga sola.
            let (col, line, per) = if three && i >= PLAIN { (i - PLAIN, 2, 3.0) } else { (i % 2, i / 2, 2.0) };
            let cw = (w - 8.0 * (per - 1.0)) / per;
            let (bx, by) = (x + (cw + 8.0) * col as f32, y + 40.0 * line as f32);
            let cap = v.capture.filter(|c| c.slot == i);
            let (on, key) = (cap.is_some(), v.cfg.keys[i]);
            let t = if let Some(c) = cap { c.taken.map(|k| format!("{}: {}", key_name(k), tr(K::InUse))).unwrap_or_else(|| format!("{} {}", tr(K::Press), c.left)) }
                else if v.busy_keys.contains(&key) { format!("{name}: {}", tr(K::InUse)) } else { format!("{name}  {}", key_name(key)) };
            // Durante la scelta il pulsante occupa tutta la larghezza e un clic la annulla.
            let mut part = |s: &str, bx: f32, bw: f32, size: f32, a: Act| {
                let mut c = if on { self.k.ink } else { self.k.off };
                if v.hover == Some(a) { c = mix(c, if on { self.k.bg } else { self.k.ink }, 0.14) }
                self.g.rrect(bx, by, bw, 34.0, self.k.radius.min(17.0), c, 1.0);
                // Le combinazioni lunghe si stringono per restare nel pulsante.
                let size = size * ((bw - 12.0) / self.g.width(s, self.k.bold, size)).min(1.0);
                self.g.text(s, bx + bw / 2.0, by + 22.0, self.k.bold, size, ink(c), 1.0, Al::C);
                self.hits.push(([bx, by, bw, 34.0], a));
            };
            if on { part(&t, bx, cw, 14.0, Act::Key(i)) } else {
                part(&t, bx, cw - 37.0, 14.0, Act::Run(i));
                part("✎", bx + cw - 34.0, 34.0, 17.0, Act::Key(i));
            }
        }
        30.0 + 40.0 * if n == PLAIN { 2.0 } else if three { 3.0 } else { 4.0 }
    }

    // ---------- storico ----------
    /// Una riga per partita, disegnata come vuole il tema, che si tocca per riaprirne la cartolina.
    fn history(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let v = self.v;
        if v.log.is_empty() {
            self.fit(tr(K::NoGames), x, y + 24.0, w, self.k.bold, 22.0, self.k.ink, 1.0, Al::L);
            self.fit(tr(K::PlayHint), x, y + 50.0, w, self.k.body, 15.0, self.k.ink, 0.85, Al::L);
            return
        }
        // Le frecce compaiono solo se c'è altro da vedere: di fianco in Blocchi, sotto negli altri.
        let wide = v.cfg.theme == Blocchi;
        let (head, step) = match v.cfg.theme { Blocchi => (26.0, 42.0), Capsula => (4.0, 64.0), Solari => (26.0, 0.0) };
        // Palette grandi quanto lo permette la larghezza: data, gioco, FPS.
        let fh = (16..=30).rev().map(|h| h as f32).find(|f| row_w(6, *f) + row_w(10, *f) + row_w(3, *f) + (f * 0.6).round() * 2.0 <= w - 8.0).unwrap_or(16.0);
        let step = if step > 0.0 { step } else { fh + 8.0 };
        let fit = |h: f32| ((h - head) / step) as usize;
        let more = v.log.len() > fit(h);
        let rows = if more && !wide { fit(h - 46.0) } else { fit(h) };
        let rw = if more && wide { w - 108.0 } else { w };
        match v.cfg.theme {
            Blocchi => for (dx, tw, s, al) in [(14.0, 104.0, tr(K::Date), Al::L), (144.0, 200.0, tr(K::Game), Al::L), (rw - 386.0, 134.0, tr(K::Duration), Al::L), (rw - 138.0, 96.0, "FPS", Al::R), (rw - 18.0, 100.0, tr(K::Low), Al::R)] { self.fit(s, x + dx, y + 13.0, tw, self.k.body, 14.0, self.k.ink, 0.85, al); },
            Capsula => {}
            Solari => { let mut cx = x; for (n, s) in [(6, tr(K::Date)), (10, tr(K::Game)), (3, "FPS")] { let cw = row_w(n, fh); self.fit(s, cx, y + 13.0, cw.max(46.0) + 6.0, self.k.body, 14.0, self.k.ink, 0.85, Al::L); cx += cw + (fh * 0.6).round() } }
        }
        let best = v.log.iter().fold(1.0, |m: f32, s| m.max(s.avg));
        for (i, s) in v.log.iter().enumerate().skip(v.ui.from).take(rows) {
            let ry = y + head + step * (i - v.ui.from) as f32;
            let hot = v.hover == Some(Act::Open(i));
            let (day, game) = (when(s.day, "dd MMM").unwrap_or("–".into()), if s.game.is_empty() { "–" } else { &s.game });
            match v.cfg.theme {
                Blocchi => self.tiles(s, &day, game, [x, ry, rw, step - 4.0], hot),
                Capsula => self.pill(s, &day, game, [x, ry, rw, step - 8.0], best, hot),
                Solari => {
                    let mut cx = x;
                    if hot { self.g.rect(x - 4.0, ry - 3.0, w + 4.0, fh + 6.0, mix(self.k.bg, self.k.ink, 0.3)) }
                    for (n, c, t) in [(6, GPU, day.as_str()), (10, FPS, game), (3, RAM, &right(&n0((s.avg > 0.0).then_some(s.avg)), 3))] {
                        let t = left(&t.to_uppercase(), n);
                        cx += row(self.g, &solari(v.cfg.palette(), v.cfg.solid, c, 0, self.k.bg), 0.0, &t, &t, cx, ry, fh) + (fh * 0.6).round();
                    }
                }
            }
            self.hits.push(([x, ry, rw, step - 4.0], Act::Open(i)));
        }
        if more {
            let by = if wide { y + head } else { y + h - 36.0 };
            for (n, s) in ["↑", "↓"].into_iter().enumerate() { self.tile(s, [x + w - 92.0 + 50.0 * n as f32, by, 42.0, 34.0], false, Act::Scroll(n == 1), self.k.bg, self.k.ink) }
        }
    }
    /// Riga del tema Blocchi: tessere piene e affiancate, con i colori che la HUD aveva in quella partita.
    fn tiles(&self, s: &Summary, day: &str, game: &str, [x, y, w, h]: [f32; 4], hot: bool) {
        let mut own: Vec<u32> = [FPS, GPU, CPU, RAM, WATT].map(|i| s.look[i]).to_vec();
        own.sort_unstable();
        own.dedup();
        // Una partita giocata con una tinta sola (Capsula, Solari) farebbe una riga tutta uguale.
        let p = if own.len() >= 4 { &s.look } else { self.v.cfg.palette() };
        let num = |x: f32| n0((x > 0.0).then_some(x));
        let ty = y + h / 2.0;
        for (dx, tw, c, text) in [(0.0, 130.0, CLOCK, day.to_string()), (130.0, w - 530.0, GPU, game.to_string()), (w - 400.0, 160.0, CPU, dur(s.secs)), (w - 240.0, 120.0, FPS, num(s.avg)), (w - 120.0, 120.0, RAM, num(s.low))] {
            let (c, t) = (if hot { mix(p[c], ink(p[c]), 0.14) } else { p[c] }, ink(p[c]));
            self.g.rect(x + dx, y, tw, h, c);
            if dx < w - 300.0 { self.free(&text, x + dx + 14.0, ty + 6.0, tw - 24.0, Font::Bold, 17.0, t); } else { self.g.text(&text, x + dx + tw - 18.0, ty + 8.0, Font::Wide, 23.0, t, 1.0, Al::R); }
        }
    }
    /// Riga del tema Capsula: l'anello dice quanto si è vicini alla partita con più FPS.
    fn pill(&self, s: &Summary, day: &str, game: &str, [x, y, w, h]: [f32; 4], best: f32, hot: bool) {
        let (k, my) = (&self.k, y + h / 2.0);
        let back = mix(k.bg, k.ink, if hot { 0.2 } else { 0.07 });
        // La tinta del gioco, schiarita quanto basta per staccare dalla riga.
        let own = if s.look == [0; 9] { self.v.cfg.palette()[GPU] } else { s.look[GPU] };
        let c = (0..=10).map(|n| mix(own, k.ink, n as f32 / 10.0)).find(|c| contrast(*c, back) >= 3.0).unwrap_or(k.ink);
        self.g.rrect(x, y, w, h, h / 2.0, back, 1.0);
        self.g.ring(x + h / 2.0, my, 16.0, 5.0, s.avg / best, c, mix(back, k.ink, 0.18));
        let fw = self.g.text(&n0((s.avg > 0.0).then_some(s.avg)), x + w - 50.0, my + 8.0, k.bold, 23.0, k.ink, 1.0, Al::R);
        self.g.text("fps", x + w - 44.0, my + 8.0, k.body, 14.0, k.ink, 0.85, Al::L);
        let tw = w - h - 50.0 - fw - 18.0;
        self.free(game, x + h + 2.0, my - 3.0, tw, k.bold, 16.0, k.ink);
        self.g.text(&format!("{day}, {}", dur(s.secs)), x + h + 2.0, my + 15.0, k.body, 13.5, k.ink, 0.85, Al::L);
    }
    /// Una partita riaperta: la cartolina e il confronto con la volta prima.
    fn open(&mut self, i: usize, w: f32, h: f32) {
        let v = self.v;
        let Some(s) = v.log.get(i) else { return };
        let (side, theme) = (328.0, v.ui.style);
        let cw = ((h - 48.0) * CARD.0 / CARD.1).min(w - side - 120.0);
        let (ch, x) = (cw * CARD.1 / CARD.0, ((w - cw - 48.0 - side) / 2.0).round());
        let y = ((h - ch) / 2.0).round();
        // Una cornice sottile: la cartolina può avere lo stesso colore del pannello.
        self.g.rect(x - 1.0, y - 1.0, cw + 2.0, ch + 2.0, mix(self.k.bg, self.k.ink, 0.3));
        card(self.g, theme, &v.cfg.colors[theme as usize], v.cfg.solid && theme == Solari, s, x, y, cw);
        let (x, bw) = (x + cw + 48.0, (side - 16.0) / 3.0);
        for (n, (t, name)) in THEMES.into_iter().zip(theme_names()).enumerate() { self.button(name, x + (bw + 8.0) * n as f32, y, bw, theme == t, Act::Style(t)) }
        self.button(tr(if v.ui.copied { K::Copied } else { K::Copy }), x, y + 60.0, side, true, Act::Copy);
        self.button(tr(K::Close), x, y + 112.0, side, false, Act::Close);
        // Solo quando si è aperta da sola: dallo storico la si è voluta vedere.
        let never = v.ui.ended && v.cfg.card;
        if never { self.button(tr(K::DontShow), x, y + 164.0, side, false, Act::NoCard) }
        let Some(b) = v.log[i + 1..].iter().find(|b| !b.game.is_empty() && b.game == s.game) else { return };
        let ty = y + if never { 256.0 } else { 204.0 };
        self.title(tr(K::Before), x, ty, side);
        if let Some(d) = when(b.day, "d MMMM yyyy") { self.free(&d, x, ty + 24.0, side, self.k.body, 15.0, self.k.ink); }
        for (n, (l, a, b, unit, up)) in [(tr(K::AvgFps), b.avg, s.avg, "", true), (tr(K::Low), b.low, s.low, "", true), ("GPU max", b.gpu, s.gpu, "°", false), ("CPU max", b.cpu, s.cpu, "°", false)].into_iter().filter(|x| x.1 > 0.0 && x.2 > 0.0).enumerate() {
            let y = ty + 66.0 + 56.0 * n as f32;
            self.fit(l, x, y, 130.0, self.k.body, 15.0, self.k.ink, 0.85, Al::L);
            let diff = b.round() - a.round();
            // Pieno se è andata meglio: più FPS, o meno gradi.
            let t = if diff == 0.0 { "=".into() } else { format!("{}{:.0}", if diff > 0.0 { "+" } else { "−" }, diff.abs()) };
            self.g.text(&format!("{a:.0}{unit} → {b:.0}{unit}"), x, y + 26.0, self.k.bold, 24.0, self.k.ink, 1.0, Al::L);
            let good = diff != 0.0 && (diff > 0.0) == up;
            let c = if good { self.k.ink } else { self.k.off };
            self.g.rrect(x + side - 74.0, y - 2.0, 74.0, 34.0, self.k.radius, c, 1.0);
            self.g.text(&t, x + side - 37.0, y + 21.0, self.k.bold, 18.0, ink(c), 1.0, Al::C);
        }
    }

    // ---------- salvaschermo ----------
    /// Pulsanti affiancati che riempiono `w`, larghi in proporzione alle scritte.
    fn chips(&mut self, [x, y, w]: [f32; 3], items: Vec<(String, bool, Act)>) {
        let wide: Vec<f32> = items.iter().map(|i| self.g.width(&i.0, self.k.bold, 15.0) + 26.0).collect();
        let k = (w - 6.0 * (items.len() - 1) as f32) / wide.iter().sum::<f32>();
        let mut at = x;
        for ((s, on, a), n) in items.into_iter().zip(wide) { self.tile(&s, [at.round(), y, (at + n * k).round() - at.round(), 38.0], on, a, self.k.bg, self.k.ink); at += n * k + 6.0 }
    }
    /// A sinistra com'è adesso, dal vivo, e i sei stili; a destra le scelte.
    fn saver(&mut self, w: f32, h: f32) {
        let (g, v, s, pad, rw) = (self.g, self.v, self.v.cfg.saver, 32.0, 400.0);
        let (rx, style) = (w - pad - rw, v.cfg.style());
        let (sw, sh) = saver::SIZE;
        let pw = (w - pad * 2.0 - rw - 40.0).min((h - 330.0) * sw / sh).floor();
        let (ph, py) = ((pw * sh / sw).floor(), 76.0);
        self.fit(tr(K::Saver), pad, 56.0, pw, self.k.bold, 28.0, self.k.ink, 1.0, Al::L);
        // Finita la caduta il disegno è quello fermo, ma chi si è mosso va rifatto ancora una volta.
        let ms = if v.d.flip > 0.0 { (1.0 - v.d.flip) * saver::FALL } else { 1e6 };
        g.inset([pad, py, pw, ph], pw / sw, || saver::draw(g, &saver::Scene { cfg: v.cfg, d: v.d, old: v.old, hist: v.hist, ms }, style, sw, sh));
        g.outline(pad - 0.5, py - 0.5, pw + 1.0, ph + 1.0, 0.0, self.k.ink, 0.35, 1.0);
        // I sei stili, due per tema, in piccolo e fermi.
        let (tw, y) = (((pw - 80.0) / 6.0).floor(), py + ph + 22.0);
        let th = (tw * sh / sw).round();
        for i in 0..saver::STYLES {
            let (x, act) = (pad + (tw + 8.0) * i as f32 + 20.0 * (i / 2) as f32, Act::Set(Opt::Style, i));
            if i % 2 == 0 { self.fit(theme_names()[i / 2], x, y + 12.0, tw * 2.0 + 8.0, self.k.body, 15.0, self.k.ink, 0.85, Al::L); }
            if !g.redoing() { g.inset([x, y + 24.0, tw, th], tw / sw, || saver::draw(g, &saver::Scene { cfg: v.cfg, d: v.d, old: v.d, hist: v.hist, ms: f32::MAX }, i, sw, sh)) }
            let (on, hot) = (i == style, v.hover == Some(act));
            g.outline(x - 2.0, y + 22.0, tw + 4.0, th + 4.0, 0.0, self.k.ink, if on { 1.0 } else if hot { 0.7 } else { 0.3 }, if on { 3.0 } else { 1.0 });
            self.hits.push(([x, y + 24.0, tw, th], act));
        }
        let mut ty = y + th + 58.0;
        for k in [Some(K::SaverEnds), Some(K::SaverSkips), (s.stop == 2).then_some(K::StayOn)].into_iter().flatten() { self.fit(tr(k), pad, ty, pw, self.k.body, 16.0, self.k.ink, 0.85, Al::L); ty += 24.0 }
        let bw = ((pw - 8.0) / 2.0).min(240.0);
        self.button(tr(K::Try), pad, h - 76.0, bw, true, Act::Try);
        self.button(tr(K::Close), pad + bw + 8.0, h - 76.0, bw, false, Act::Close);

        let set = |o: Opt, i: usize, on: bool, t: String| (t, on, Act::Set(o, i));
        let (start, stop) = (|i: usize, t: String| set(Opt::Start, i, s.start as usize == i, t), |i: usize, t: String| set(Opt::Stop, i, s.stop as usize == i, t));
        let mut y = 40.0;
        self.title(tr(K::When), rx, y + 16.0, rw);
        self.chips([rx, y + 30.0, rw], vec![start(0, tr(K::Never).into()), start(1, tr(K::BeforeOff).into())]);
        self.chips([rx, y + 74.0, rw], vec![start(2, put(K::AfterMin, 5)), start(3, put(K::AfterMin, 15))]);
        let known = v.ui.off.map_or(tr(K::OffNever).to_string(), |s| put(K::OffAfter, s.div_ceil(60)));
        self.fit(&known, rx, y + 133.0, rw, self.k.body, 15.0, self.k.ink, 0.85, Al::L);
        y += 158.0;
        let rows = [
            (K::Then, vec![stop(0, put(K::AfterMin, 30)), stop(1, put(K::AfterMin, 60)), stop(2, tr(K::Never).into())]),
            (K::Values, ["GPU", "CPU", "RAM", "Watt", "VRAM", tr(K::Music)].iter().enumerate().map(|(i, t)| set(Opt::Value, i, s.values[i], t.to_string())).collect()),
            (K::Clock, [K::Date, K::Seconds, K::Ticks].iter().enumerate().map(|(i, t)| set(Opt::Clock, i, s.clock[i], tr(*t).into())).collect()),
            (K::Light, [tr(K::Full), tr(K::Half), nth(K::Presets, 3)].iter().enumerate().map(|(i, t)| set(Opt::Light, i, s.light as usize == i, t.to_string())).collect()),
        ];
        for (name, items) in rows { self.title(tr(name), rx, y + 16.0, rw); self.chips([rx, y + 30.0, rw], items); y += 92.0 }
        // Solo lo stile Colonne ha una fascia col colore dell'orologio tutta sua.
        if style == 0 {
            self.title(tr(K::ClockColor), rx, y + 16.0, rw);
            self.swatches(rx, y + 32.0, s.color.unwrap_or(v.cfg.colors[0][NET]), |i| Act::Set(Opt::Tint, i));
        }
    }

    // ---------- aggiornamento ----------
    /// La versione nuova: si chiede sempre, e si può dire di no.
    fn news(&mut self, w: f32, h: f32) {
        let Some((version, step)) = &self.v.ui.news else { return };
        let (mid, bw, y) = (w / 2.0, 400.0, (h / 2.0 - 150.0).round());
        let x = (mid - bw / 2.0).round();
        self.fit(&put(K::NewVersion, version), mid, y, w - 120.0, self.k.bold, 44.0, self.k.ink, 1.0, Al::C);
        self.fit(&put(K::YouHave, NOW), mid, y + 38.0, w - 120.0, self.k.body, 18.0, self.k.ink, 0.85, Al::C);
        if let Step::Load(p) = step {
            self.g.rrect(x, y + 92.0, bw, 14.0, self.k.radius, self.k.off, 1.0);
            self.g.rrect(x, y + 92.0, (bw * *p as f32 / 100.0).max(14.0), 14.0, self.k.radius, self.k.ink, 1.0);
            self.fit(&put(K::Loading, p), mid, y + 140.0, bw, self.k.bold, 18.0, self.k.ink, 1.0, Al::C);
            return
        }
        self.fit(tr(if *step == Step::Failed { K::UpdateError } else { K::UpdateHow }), mid, y + 88.0, w - 120.0, self.k.body, 18.0, self.k.ink, 1.0, Al::C);
        for (i, (k, a)) in [(K::UpdateNow, Act::Install), (K::Whats, Act::Whats), (K::Later, Act::Later), (K::Skip, Act::Skip)].into_iter().enumerate() { self.button(tr(k), x, y + 124.0 + 52.0 * i as f32, bw, i == 0, a) }
    }

    // ---------- orologio ----------
    /// Altoparlante: con le onde se l'orologio si sente, con una croce se tace.
    fn speaker(&mut self, r: [f32; 4], bg: u32, t: u32) {
        let on = self.v.cfg.ticks();
        self.tile("", r, false, Act::Ticking, bg, t);
        let (g, x, y) = (self.g, r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        let c = if on { t } else { mix(bg, t, 0.75) };
        let at = |p: &[(f32, f32)]| p.iter().map(|p| Vector2 { x: x + p.0, y: y + p.1 }).collect::<Vec<_>>();
        g.curve(&at(&[(-9.5, -2.8), (-6.0, -2.8), (-1.5, -6.8), (-1.5, 6.8), (-6.0, 2.8), (-9.5, 2.8)]), y + 2.8, (c, 1.2), Some((c, 1.0)));
        if on {
            for q in [4.5, 8.5] { g.curve(&at(&(-4..=4).map(|n| { let a = n as f32 * 0.2; (0.5 + q * a.cos(), q * a.sin()) }).collect::<Vec<_>>()), 0.0, (c, 1.8), None) }
        } else { for k in [-1.0, 1.0] { g.dash((x + 2.8, y - 3.2 * k), (x + 9.2, y + 3.2 * k), c, 1.0, 1.8) } }
    }
    /// Etichetta, palette, altoparlante e comandi di timer e sveglia. Mentre si sceglie, la metà alta di ogni cifra sale e quella bassa scende.
    fn clock(&mut self, label: [f32; 3], [fx, fy, fh]: [f32; 3], [bx, by, bw]: [f32; 3], sound: [f32; 4], l: &Leaf, c: u32, t: u32) {
        let (v, ui) = (self.v, self.v.ui);
        let hm = |m: u32| format!("{:02}:{:02}", m / 60, m % 60);
        let edit = ui.tool.filter(|_| !v.d.ring && (ui.tool != Some(0) || ui.run == Run::Idle));
        let s = match edit { Some(i) => format!("{}, {}", tr([K::Timer, K::Alarm][i]), hms(&v.d.time, false)), None => clock_label(v.d) };
        self.fit(&s, label[0], label[1], label[2], self.k.bold, 16.0, t, 1.0, Al::L);
        if let Some(i) = edit {
            let s = hm(if i == 0 { v.cfg.timer } else { v.cfg.alarm });
            clock(self.g, l, 0.0, &[s.clone(), s], fx, fy, fh);
            let (w, pair) = (row_w(1, fh), row_w(2, fh) + (fh * 0.2).round());
            for n in 0..4 {
                let x = fx + pair * (n / 2) as f32 + (row_w(2, fh) - w) * (n % 2) as f32;
                for (up, y) in [(true, fy), (false, fy + fh / 2.0)] {
                    let a = Act::Digit(n, up);
                    if v.hover == Some(a) { self.g.rect_a(x, y, w, fh / 2.0, t, 0.18) }
                    self.g.text(if up { "+" } else { "−" }, x + w - 3.0, if up { y + 11.0 } else { y + fh / 2.0 - 3.0 }, self.k.bold, 13.0, l.digits(), 0.8, Al::R);
                    self.hits.push(([x, y, w, fh / 2.0], a));
                }
            }
        } else { time_flaps(self.g, l, v.d, true, fx, fy, fh) }
        // Testo, larghezza relativa, acceso, comando.
        let mut b: Vec<(String, f32, bool, Act)> = vec![];
        match edit {
            Some(0) => {
                b.push((tr(K::Go).into(), 2.3, true, Act::Go));
                for m in [5, 20, 45, 60] { b.push((m.to_string(), 1.0, v.cfg.timer == m * 60, Act::Mins(m))) }
                b.push(("×".into(), 0.8, false, Act::Tool(0)));
            }
            Some(_) => { b.push((tr(if v.cfg.alarm_on { K::Disarm } else { K::Arm }).into(), 5.0, true, Act::Go)); b.push(("×".into(), 1.0, false, Act::Tool(1))) }
            None if v.d.ring => b.push((tr(K::Close).into(), 1.0, true, Act::Zero)),
            None => {
                if ui.run == Run::Idle { b.push((tr(K::Timer).into(), 1.0, false, Act::Tool(0))) }
                else { b.push((tr(if ui.run == Run::On { K::Pause } else { K::Resume }).into(), 1.0, true, Act::Go)); b.push((tr(K::Reset).into(), 1.0, false, Act::Zero)) }
                let name = tr(K::Alarm);
                b.push((if v.cfg.alarm_on { format!("{name} {}", hm(v.cfg.alarm)) } else { name.into() }, 1.6, v.cfg.alarm_on, Act::Tool(1)));
            }
        }
        let (mut x, unit) = (bx, (bw - 4.0 * (b.len() - 1) as f32) / b.iter().map(|b| b.1).sum::<f32>());
        for (s, k, on, a) in b { self.tile(&s, [x, by, unit * k, 32.0], on, a, c, t); x += unit * k + 4.0 }
        // Mentre suonano timer o sveglia non c'è: per farli tacere si chiudono.
        if !v.d.ring { self.speaker(sound, c, t) }
    }

    // ---------- musica ----------
    /// Precedente, pausa e successivo, larghi `w` e alti `h`, da `x` in poi: un velo del colore `t` su ciò che c'è sotto.
    fn player(&mut self, song: &Song, [x, y, w, h]: [f32; 4], gap: f32, t: u32) {
        for (n, i) in [1, 0, 2].into_iter().enumerate() {
            let (a, x) = (Act::Music(i), x + (w + gap) * n as f32);
            self.g.rrect(x, y, w, h, self.k.radius.min(h / 2.0), t, if self.v.hover == Some(a) { 0.28 } else { 0.15 });
            sign(self.g, if i > 0 { i + 1 } else { song.playing as usize }, x + w / 2.0, y + h / 2.0, 7.0, t);
            self.hits.push(([x, y, w, h], a));
        }
    }
    /// Blocchi: una striscia larga quanto il pannello, piena fin dove è arrivato il brano.
    fn tape(&mut self, s: &Song, y: f32, w: f32, h: f32) {
        let (c, bx) = (self.v.cfg.palette()[SONG], (w * 0.442).round());
        strip(self.g, s, c, [0.0, y, w, h], 0, Some(bx - 24.0));
        self.player(s, [bx, y + 14.0, 46.0, 44.0], 5.0, ink(c));
    }
    /// Capsula: una scheda, con l'avanzamento attorno al pulsante di pausa.
    fn disc(&mut self, s: &Song, [x, y, w, h]: [f32; 4]) {
        let (g, k, c, mid) = (self.g, (self.k.bg, self.k.ink), *self.v.cfg.palette(), x + w - 260.0);
        g.rrect(x, y, w, h, 30.0, k.0, 1.0);
        cover(g, s, [x + 20.0, y + 12.0, 64.0], 32.0, c[SONG]);
        brief(g, &s.title, x + 104.0, y + 41.0, mid - 104.0 - x - 104.0, self.k.bold, 22.0, k.1);
        brief(g, &s.artist, x + 104.0, y + 65.0, mid - 104.0 - x - 104.0, self.k.body, 16.0, mix(k.0, k.1, 0.78));
        self.fit(&s.time(), x + w - 28.0, y + 41.0, 132.0, self.k.bold, 17.0, k.1, 1.0, Al::R);
        g.text("Spotify", x + w - 28.0, y + 65.0, self.k.body, 16.0, mix(k.0, k.1, 0.78), 1.0, Al::R);
        for (i, r) in [(1, [mid - 88.0, y + 22.0, 44.0]), (0, [mid - 28.0, y + 16.0, 56.0]), (2, [mid + 44.0, y + 22.0, 44.0])] {
            let ([bx, by, d], a) = (r, Act::Music(i));
            g.rrect(bx, by, d, d, d / 2.0, mix(k.0, k.1, if self.v.hover == Some(a) { 0.26 } else { 0.12 }), 1.0);
            sign(g, if i > 0 { i + 1 } else { s.playing as usize }, bx + d / 2.0, by + d / 2.0, if i > 0 { 7.0 } else { 8.0 }, k.1);
            self.hits.push(([bx, by, d, d], a));
        }
        g.ring(mid, y + 44.0, 30.0, 6.0, s.frac(), c[SONG], k.1);
    }
    /// Solari: il titolo è una riga del tabellone, e le lettere prendono colore una alla volta.
    fn letters(&mut self, s: &Song, x: f32, y: f32, w: f32) {
        let (g, v, bg) = (self.g, self.v, self.v.cfg.palette()[BG]);
        let (t, bx) = (ink(bg), x + w - 140.0);
        let fh = (20..=44).rev().map(|h| h as f32).find(|h| row_w(21, *h) <= w - 168.0).unwrap_or(20.0);
        let fw = title(g, (v.cfg.palette(), v.cfg.solid, 0, bg), v.d.flip, (s, &v.d.time), (v.old.song.as_ref(), &v.old.time), 21, false, [x, y + ((44.0 - fh) / 2.0).round(), fh]);
        self.player(s, [bx, y, 44.0, 44.0], 4.0, t);
        let tw = g.text(&s.time(), x + fw, y + 70.0, self.k.bold, 17.0, t, 1.0, Al::R);
        brief(g, &s.artist, x, y + 70.0, fw - tw - 20.0, self.k.bold, 17.0, t);
        g.text("Spotify", x + w, y + 70.0, self.k.bold, 17.0, t, 0.85, Al::R);
    }

    /// Sessione: titolo, media grande, cifre e grafico.
    fn session(&mut self, r: [f32; 4], c: u32, big: (Font, f32), line: (u32, f32), fill: (u32, f32)) {
        let ([x, y, w, h], g, v) = (r, self.g, self.v);
        let (t, body, bold, board) = (ink(c), self.k.body, self.k.bold, v.cfg.theme == Solari);
        // Riga in alto: titolo, eventuale pulsante per attivare i sensori, lingua.
        let name = LANGS[v.cfg.lang].1;
        let lw = g.width(name, bold, 15.0) + 32.0;
        let title = tr(if v.live { K::Live } else { K::Last });
        let tw = self.fit(title, x, y + 16.0, 210.0, bold, 20.0, t, 1.0, Al::L);
        let mut free = w - tw - lw - 28.0;
        if let Some((s, a)) = v.note {
            let bw = (g.width(s, bold, 15.0) + 32.0).min(free);
            self.tile(s, [x + w - lw - 8.0 - bw, y - 12.0, bw, 44.0], true, a, c, t);
            free -= bw + 8.0;
        }
        self.tile(name, [x + w - lw, y - 12.0, lw, 44.0], false, Act::Lang, c, t);
        let leaf = |i: usize| solari(v.cfg.palette(), v.cfg.solid, i, 0, c);
        // Con la musica, in Blocchi, lo spazio è poco: tutto più vicino.
        let tight = big.0 == Font::Wide && big.1 < 110.0;
        let base = y + if board { 34.0 + big.1 } else { (if tight { 46.0 } else { 50.0 }) + big.1 * 0.7 };
        let Some(s) = v.ses.filter(|s| s.fps.len() > 1) else {
            self.fit(tr(K::NoGames), x - 1.0, y + 92.0, w, big.0, 44.0, t, 1.0, Al::L);
            self.fit(tr(K::PlayHint), x, y + 124.0, w, body, 17.0, t, 0.85, Al::L);
            return;
        };
        if !s.game.is_empty() && free > 90.0 { self.free(&s.game, x + tw + 12.0, y + 16.0, free - 12.0, body, 20.0, t); }
        let has = |x: f32| (x > 0.0).then_some(x);
        let n = if board { let s = right(&n0(has(s.avg)), 3); row(g, &leaf(FPS), 0.0, &s, &s, x, base - big.1, big.1) } else { g.text(&n0(has(s.avg)), x - big.1 * 0.04, base, big.0, big.1, t, 1.0, Al::L) };
        let used = n + 12.0 + g.text(tr(K::AvgFps), x + n + 12.0, base, bold, 19.0, t, 1.0, Al::L);
        let (vf, vs) = if big.0 == Font::Wide { (Font::Wide, 30.0) } else { (Font::FBold, 26.0) };
        // In ordine di importanza: se la finestra è stretta le ultime cifre si tralasciano.
        let (mut cols, mut room) = (vec![], w - used);
        for (l, val, i) in [(tr(K::Low), with(has(s.low), ""), RAM), ("GPU max", with(has(s.gpu), "°"), GPU), ("CPU max", with(has(s.cpu), "°"), CPU), (tr(K::AvgPower), with(has(s.watt), if board { "W" } else { " W" }), WATT)] {
            let val = val.unwrap_or("–".into());
            let cw = if board { row_w(val.chars().count(), 34.0) } else { g.width(&val, vf, vs) }.max(g.width(l, body, 15.0));
            room -= cw + 32.0;
            if room < 0.0 { break }
            cols.push((l, val, cw, i));
        }
        let mut fx = x + w;
        for (l, val, cw, i) in cols.iter().rev() {
            g.text(l, fx - cw, base - if board { 43.0 } else { 34.0 }, body, 15.0, t, 0.85, Al::L);
            if board { row(g, &leaf(*i), 0.0, val, val, fx - cw, base - 34.0, 34.0); } else { g.text(val, fx - cw, base, vf, vs, t, 1.0, Al::L); }
            fx -= cw + 32.0;
        }
        let (up, down) = if tight { (12.0, 23.0) } else { (26.0, 26.0) };
        let (cy, ch) = (base + up, y + h - down - base - up);
        if board { if !g.redoing() { columns(g, &s.fps, 72, [x, cy, w, ch], if v.cfg.solid { v.cfg.palette()[FPS] } else { leaf(FPS).digits() }, if v.cfg.solid { Some(mix(c, v.cfg.palette()[FPS], 0.3)) } else { Some(leaf(FPS).back()) }, c, 1.0) } } else {
            let (lo, hi) = fps_range(s.fps.iter().copied());
            g.curve(&points(&s.fps, s.fps.len(), x, cy, w, ch, lo, hi), cy + ch, line, Some(fill));
            if let Some(m) = [240.0, 200.0, 165.0, 144.0, 120.0, 100.0, 90.0, 60.0, 30.0].into_iter().find(|m| *m < s.avg * 0.85 && *m > lo) {
                let ly = cy + ch - (m - lo) / (hi - lo) * ch;
                g.hline(x, ly.round(), w, t, 0.4);
                g.text(&format!("{m:.0} fps"), x + w, ly.round() + 16.0, body, 13.0, t, 1.0, Al::R);
            }
        }
        for (s, px, al) in [(tr(K::Start).to_string(), x, Al::L), (dur(s.secs / 2), x + w / 2.0, Al::C), (dur(s.secs), x + w, Al::R)] { g.text(&s, px, y + h - 6.0, body, 13.0, t, 0.85, al); }
    }

    /// Le schede in una colonna stretta, come nei temi Capsula e Solari.
    fn column(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.tabs(x, y, w);
        let y0 = y + 62.0;
        let mut y = y0;
        match self.v.ui.tab {
            0 => {
                y += self.metrics(x, y, w, 4) + 18.0;
                self.themes(x, y, w);
                y += 44.0 + 24.0;
                y += self.colors(x, y) + 14.0;
                // La tavolozza aperta prende il posto dei comandi sotto.
                if self.v.ui.pick.is_some() { return }
                #[cfg(test)]
                assert!(y + 137.0 <= y0 - 62.0 + h, "posizione fuori dal pannello: {y} {h}");
                self.place(x, y, 164.0, 86.0);
                self.slider(0, x + 188.0, y, w - 188.0, false);
                self.slider(1, x + 188.0, y + 68.0, w - 188.0, false);
            }
            1 => {
                self.button(tr(K::AlertsOn), x, y, w, self.v.cfg.alerts, Act::Alerts);
                for i in 0..6 { self.alert(i, x, y + 58.0 + 46.0 * i as f32, w) }
                self.sounds(x, y + 58.0 + 276.0 + 24.0, w);
            }
            2 => {
                y += self.keys(x, y, w) + 18.0;
                for (s, on, a) in self.switches() { self.button(&s, x, y, w, on, a); y += 52.0 }
                y += 14.0;
                self.slider(2, x, y, w, true);
                self.profile(x, y + 52.0, w);
            }
            _ => self.history(x, y, w, h - (y - y0) - 62.0),
        }
    }
    /// Le stesse schede stese in larghezza, come nel tema Blocchi.
    fn wide(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (rw, y1) = (352.0, y + 62.0);
        let (rx, lw) = (x + w - rw, w - rw - 56.0);
        self.tabs(x, y, lw.min(560.0));
        if self.v.ui.tab == 3 { return self.history(x, y1, w, h - 62.0) }
        self.themes(rx, y, rw);
        match self.v.ui.tab {
            0 => {
                let y2 = y1 + self.metrics(x, y1, lw, 3) + 22.0;
                // Il mini schermo prende l'altezza che resta, con la sua scritta sotto.
                let ph = (y + h - y2 - 51.0).min(96.0);
                #[cfg(test)]
                assert!(ph >= 80.0, "poco posto per la posizione: {ph}");
                self.place(x, y2, 192.0, ph);
                let sw = ((lw - 224.0 - 32.0) / 2.0).min(300.0);
                self.slider(0, x + 224.0, y2, sw, false);
                self.slider(1, x + 224.0 + sw + 32.0, y2, sw, false);
                self.button(tr(K::Row), x + 224.0, y2 + 80.0, 168.0, self.v.cfg.row, Act::Row);
                self.colors(rx, y1 + 6.0);
                if self.v.ui.pick.is_none() { self.profile(rx, y1 + 200.0, rw) }
            }
            1 => {
                self.button(tr(K::AlertsOn), x, y1, lw.min(280.0), self.v.cfg.alerts, Act::Alerts);
                let cw = (lw - 24.0) / 2.0;
                for i in 0..6 { self.alert(i, x + (cw + 24.0) * (i / 3) as f32, y1 + 62.0 + 50.0 * (i % 3) as f32, cw) }
                self.sounds(rx, y1, rw);
            }
            _ => {
                let y2 = y1 + self.keys(x, y1, lw) + if self.v.cfg.show[MUSIC] { 12.0 } else { 18.0 };
                let bw = (lw - 16.0) / 3.0;
                for (i, (s, on, a)) in self.switches().into_iter().enumerate() { self.button(&s, x + (bw + 8.0) * (i % 3) as f32, y2 + 52.0 * (i / 3) as f32, bw, on, a) }
                self.slider(2, x, y2 + if self.v.cfg.show[MUSIC] { 112.0 } else { 122.0 }, lw.min(420.0), true);
                self.profile(rx, y1, rw);
            }
        }
    }
    /// Interruttori, e il salvaschermo che ha una pagina sua. Con winget gli aggiornamenti li cerca lui.
    fn switches(&self) -> Vec<(String, bool, Act)> {
        let mut l = vec![(tr(K::OnlyGame).into(), self.v.cfg.only_game, Act::OnlyGame), (tr(K::Startup).into(), self.v.auto, Act::Startup), (tr(K::Card).into(), self.v.cfg.card, Act::Card)];
        if !self.v.ui.managed { l.push((tr(K::Updates).into(), self.v.cfg.updates, Act::Updates)) }
        // Non si accende né si spegne: apre la sua pagina, e la freccia lo dice.
        l.push((format!("{} →", tr(K::Saver)), false, Act::Saver));
        // In Linux non tutti gli ambienti hanno un posto per l'icona con il menu: si deve poter uscire anche da qui.
        if cfg!(target_os = "linux") { l.push((tr(K::Quit).into(), false, Act::Quit)) }
        l
    }
}
fn theme_names() -> [&'static str; 3] { [tr(K::Blocks), tr(K::Capsule), "Solari"] }

pub fn panel(g: &Gfx, v: &View, w: f32, h: f32) -> Vec<Hit> {
    let (c, theme) = (*v.cfg.palette(), v.cfg.theme);
    let bg = c[BG];
    let t = ink(bg);
    let time = v.cfg.show[TIME];
    // Nel pannello il brano resta anche in pausa, per poterlo riprendere.
    let song = v.d.song.as_ref().filter(|_| v.cfg.show[MUSIC]);
    let k = match theme {
        Blocchi => Kit { body: Font::Bold, bold: Font::Bold, radius: 0.0, bg, ink: t, off: mix(bg, t, 0.17) },
        Capsula => { let card = mix(bg, t, 0.075); Kit { body: Font::FMed, bold: Font::FBold, radius: 22.0, bg: card, ink: t, off: mix(card, t, 0.12) } }
        Solari => { let card = mix(bg, t, 0.05); Kit { body: Font::Bold, bold: Font::Bold, radius: 0.0, bg: card, ink: t, off: mix(card, t, 0.14) } }
    };
    let mut p = P { g, v, k, hits: vec![] };
    g.rect(0.0, 0.0, w, h, bg);
    let (pad, gap, rw) = (24.0, 16.0, 420.0);
    let (lw, rx) = (w - pad * 2.0 - gap - rw, w - pad - rw);
    if let Some(i) = v.ui.open.filter(|i| *i < v.log.len()) { p.open(i, w, h) } else if v.ui.page == Page::Saver { p.saver(w, h) } else if v.ui.page == Page::News && v.ui.news.is_some() { p.news(w, h) } else { match theme {
        Blocchi => {
            let (sh, lh) = (412.0, 176.0);
            let mh = if song.is_some() { 72.0 } else { 0.0 };
            let top = h - sh - lh - mh;
            g.rect(0.0, 0.0, w, top, c[FPS]);
            let big = if song.is_some() { ((top - 240.0) * 0.5 + 104.0).clamp(88.0, 109.0) } else if top < 310.0 { 112.0 } else { 132.0 };
            p.session([32.0, 28.0, w - 64.0, top - if song.is_some() { 31.0 } else { 40.0 }], c[FPS], (Font::Wide, big), (ink(c[FPS]), 2.5), (shade(c[FPS]), 1.0));
            let bs = blocks(v);
            let n = if time { 4 } else { 3 };
            let col = |i: usize| (w * i as f32 / n as f32).round();
            if time {
                let (x, cw, c) = (col(3), w - col(3), if v.d.ring { ink(c[CLOCK]) } else { c[CLOCK] });
                g.rect(x, top, cw, lh, c);
                let fh = (30..=70).rev().map(|h| h as f32).find(|h| flaps_w(true, *h) <= cw - 40.0).unwrap_or(30.0);
                p.clock([x + 20.0, top + 32.0, cw - 40.0 - if v.d.ring { 0.0 } else { 44.0 }], [x + 20.0, top + 44.0 + ((82.0 - fh) / 2.0).round(), fh], [x + 20.0, top + 132.0, cw - 40.0], [x + cw - 56.0, top + 12.0, 36.0, 28.0], &plain(v.cfg, c, ink(c), (0, 0.0), 1.0, 1.0), c, ink(c));
            }
            for (i, b) in bs[1..].iter().enumerate() {
                let (x0, x1) = (col(i), col(i + 1));
                draw_block(g, b, c[b.comp], [x0, top, x1 - x0, lh], 56.0, 52.0, 0);
            }
            if let Some(s) = song { p.tape(s, top + lh, w, mh) }
            p.wide(32.0, top + lh + mh + 24.0, w - 64.0, sh - 24.0 - 14.0);
        }
        Capsula => {
            let (card, ch) = (p.k.bg, 212.0);
            // Orologio in una scheda tutta sua, sopra la sessione.
            let above = if time { 100.0 + gap } else { 0.0 };
            let top = above + if song.is_some() { 88.0 + gap } else { 0.0 };
            let sh = h - pad * 2.0 - gap - ch - top;
            if time {
                let (fh, bg) = (56.0, if v.d.ring { t } else { card });
                let fw = flaps_w(true, fh);
                g.rrect(pad, pad, lw, 100.0, 30.0, bg, 1.0);
                let bw = (lw - 52.0 - fw - 24.0 - 40.0).min(300.0);
                p.clock([pad + 28.0, pad + 36.0, lw - 56.0 - fw - 24.0], [pad + lw - 28.0 - fw, pad + 22.0, fh], [pad + 24.0, pad + 52.0, bw], [pad + 28.0 + bw, pad + 52.0, 36.0, 32.0], &plain(v.cfg, bg, if v.d.ring { ink(bg) } else { digits_ink(&c, bg) }, (0, 0.0), 1.0, 1.0), bg, ink(bg));
            }
            if let Some(s) = song { p.disc(s, [pad, pad + above, lw, 88.0]) }
            for r in [[pad, pad + top, lw, sh], [rx, pad, rw, h - pad * 2.0]] { g.rrect(r[0], r[1], r[2], r[3], 30.0, card, 1.0) }
            p.session([pad + 28.0, pad + top + 26.0, lw - 56.0, sh - 44.0], card, (Font::FBold, 116.0), (c[FPS], 2.5), (c[FPS], 0.18));
            let cw = (lw - gap * 2.0) / 3.0;
            for (i, (k, val, f, rows)) in rings(v).iter().enumerate() {
                let (x, y) = (pad + (cw + gap) * i as f32, h - pad - ch);
                let mid = x + cw / 2.0;
                g.rrect(x, y, cw, ch, 30.0, card, 1.0);
                g.ring(mid, y + 76.0, 50.0, 9.0, *f, c[*k], t);
                g.text(val, mid + 1.0, y + 87.0, Font::FBold, 32.0, t, 1.0, Al::C);
                let warn = alert_comp(v.d) == Some(*k);
                if warn { g.rrect(mid - 60.0, y + 196.0, 120.0, 5.0, 2.5, t, 1.0) }
                g.text(if warn { alert_text(v.d).unwrap_or_default() } else { [&v.d.gpu_name, &v.d.cpu_name, "RAM"][i] }, mid, y + 160.0, Font::FBold, 16.0, t, 1.0, Al::C);
                p.fit(&rows.iter().map(|r| r.trim_start_matches(["GPU ", "CPU ", "RAM "][i])).filter(|r| !r.is_empty()).collect::<Vec<_>>().join(", "), mid, y + 184.0, cw - 20.0, Font::FMed, 15.0, t, 0.78, Al::C);
            }
            p.column(rx + 28.0, pad + 24.0, rw - 56.0, h - pad * 2.0 - 48.0);
        }
        Solari => {
            let mut y = pad;
            if time {
                let (fh, l) = (72.0, solari(&c, v.cfg.solid, CLOCK, 0, bg));
                let fw = flaps_w(true, fh);
                let bw = (lw - fw - 24.0 - 40.0).min(300.0);
                p.clock([pad, y + 18.0, lw], [pad, y + 32.0, fh], [pad + fw + 24.0, y + 72.0, bw], [pad + fw + 28.0 + bw, y + 72.0, 36.0, 32.0], &l, bg, t);
                if v.d.ring { g.rect(pad, y + 108.0, fw, 5.0, t) }
                y += 136.0;
            }
            if let Some(s) = song {
                let top = if time { y - 8.0 } else { y };
                p.letters(s, pad, top, lw);
                y = top + 98.0;
            }
            // Il tabellone occupa tutta la larghezza: ne segue l'altezza delle palette.
            let fh = (16..=40).rev().map(|h| h as f32).find(|h| board_w(*h) <= lw).unwrap_or(16.0);
            let keep = |c: usize| c != FPS && c != CLOCK && c != SONG;
            let bh = ((fh * 1.4).round() + (fh * 0.3).round()) * if v.d.ping.is_some() { 4.0 } else { 3.0 };
            let by = h - pad - bh + (fh * 0.3).round();
            board(g, v, pad, by, fh, 0, bg, keep);
            p.session([pad, y + 12.0, lw, by - 18.0 - y - 12.0], bg, (Font::Bold, 112.0), (0, 0.0), (0, 0.0));
            g.rect(rx, 0.0, w - rx, h, p.k.bg);
            p.column(rx + 28.0, pad + 24.0, rw - 56.0, h - pad * 2.0 - 48.0);
        }
    } }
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
    /// Una lingua in ogni tema, scheda e stato dell'orologio, alla dimensione minima: testi mai stretti oltre il 70% e nessun pulsante fuori o sopra un altro.
    fn fits(lang: usize) {
        let mut g = Gfx::new(&crate::gfx::Res::new().unwrap()).unwrap();
        let (hist, s, old) = (crate::demo::history(1), crate::demo::session(), crate::demo::data(-1));
        let log = vec![s.clone(); 40];
        crate::lang::set(lang);
        let (w, h) = PANEL_MIN;
        let mut errors = vec![];
        for theme in THEMES { for state in 0..13 { for ses in [Some(&s), None] {
            let mut d = crate::demo::data(0);
            let mut cfg = Config { lang, theme, alerts: true, ..Default::default() };
            // Con e senza musica: cambia il posto della sessione e delle scorciatoie.
            if state % 4 == 2 && ses.is_none() { cfg.show[MUSIC] = false }
            let mut ui = Ui { tab: state % 4, game: "Fallout 76".into(), ..Default::default() };
            match state { 1 => ui.tool = Some(0), 2 => { ui.tool = Some(1); cfg.alarm_on = true } 3 => { d.digits = Some([[0, 0, 1, 9, 5, 9]; 2]); ui.run = Run::On; cfg.alarm_on = true } 4 => { d.digits = Some([[0; 6]; 2]); d.ring = true } 5 => ui.run = Run::Paused, 6 => { ui.open = Some(0); ui.style = theme; ui.ended = true } 8 => ui.pick = Some(CLOCK), _ => {} }
            // Salvaschermo in ogni stile che cambia la pagina, e le facce dell'aggiornamento.
            if state >= 9 { ui.page = if state < 11 { Page::Saver } else { Page::News } }
            if state == 9 { cfg.saver = Saver { stop: 2, values: [true; VALUES], ..Default::default() }; ui.off = Some(1800) }
            if state >= 11 { ui.news = Some(("10.10.10".into(), if state == 11 { Step::Failed } else if ses.is_some() { Step::Load(100) } else { Step::Ask })) }
            let v = View { cfg: &cfg, d: &d, old: &old, hist: &hist, ses, live: true, log: if ses.is_some() { &log } else { &[] }, note: Some((tr(if state % 2 == 0 { K::Admin } else { K::Driver }), Act::Admin)), busy_keys: &KEYS[..2], capture: Some(Capture { slot: 2, left: 8, taken: None }), auto: false, hover: None, focus: None, ui: &ui };
            g.begin(w as i32, h as i32, 1.0).unwrap();
            let hits = panel(&g, &v, w, h);
            g.end().unwrap();
            for (i, (a, x)) in hits.iter().enumerate() {
                if a[0] < 0.0 || a[1] < 0.0 || a[0] + a[2] > w || a[1] + a[3] > h { errors.push(format!("{} {theme:?} {state} fuori: {x:?} {a:?}", LANGS[lang].0)) }
                for (b, y) in &hits[i + 1..] {
                    if a[0] + 0.5 < b[0] + b[2] && b[0] + 0.5 < a[0] + a[2] && a[1] + 0.5 < b[1] + b[3] && b[1] + 0.5 < a[1] + a[3] { errors.push(format!("{} {theme:?} {state} sovrapposti: {x:?} {y:?}", LANGS[lang].0)) }
                }
            }
        } } }
        assert!(errors.is_empty(), "{errors:#?}");
    }
    // Una prova per lingua: girano insieme.
    macro_rules! ogni_lingua { ($($n:ident $i:literal),*) => { $(#[test] fn $n() { fits($i) })* #[test] fn lingue_tutte_provate() { assert_eq!(LANGS.len(), [$($i),*].len()) } } }
    ogni_lingua!(ci_sta_en 0, ci_sta_it 1, ci_sta_fr 2, ci_sta_de 3, ci_sta_es 4, ci_sta_pt 5, ci_sta_nl 6, ci_sta_pl 7, ci_sta_tr 8, ci_sta_ru 9, ci_sta_ja 10, ci_sta_zh 11);
}
