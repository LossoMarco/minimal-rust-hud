//! I tre temi (Blocchi, Capsula e Solari) nella HUD, compatta ed espansa. Colori, testi e palette servono anche a pannello e cartoline.
use crate::config::*;
use crate::gfx::{Al, Font, Gfx};
use crate::lang::{decimal, tr, K};
use crate::music::Song;
use crate::sensors::Data;
use crate::session::{pace, History, Summary};
use crate::update::Step;
use std::collections::VecDeque;
use crate::sys::{Time, Vector2};
use Theme::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Toggle(usize), Theme(Theme), Preset(usize), Point(usize), Slide(usize), Row, MinMax, Startup, Lang, Run(usize), Key(usize), OnlyGame, Admin, Driver, Quit,
    /// Scheda del pannello; ritmo dei fotogrammi; colori presi dal gioco; torna all'aspetto generale.
    Tab(usize), Rhythm, GameColors, Forget,
    /// Apre o chiude la tavolozza per un colore; sceglie una tinta.
    Pick(usize), Paint(usize),
    /// Avvisi: tutti, uno solo, soglia di uno. Suoni: uno solo, altoparlante dell'orologio. Cartolina a fine partita.
    Alerts, Alert(usize), Limit(usize, usize), Sound(usize), Ticking, Card,
    /// Storico: apre una partita, scorre l'elenco. Cartolina aperta: stile, copia, chiudi.
    Open(usize), Scroll(bool), Style(Theme), Copy, Close,
    /// Timer (0) e sveglia (1): apre la scelta, cambia una cifra, minuti pronti, avvia o ferma, azzera.
    Tool(usize), Digit(usize, bool), Mins(u32), Go, Zero,
    /// Comandi della musica, nell'ordine di `music::CMDS`.
    Music(usize),
    /// Salvaschermo: apre le impostazioni, cambia una scelta, lo fa partire.
    Saver, Set(Opt, usize), Try,
    /// Aggiornamenti: li cerca o no, apre la proposta, installa, mostra cosa cambia, rimanda, salta la versione. Cartolina: non più a fine partita.
    Updates, News, Install, Whats, Later, Skip, NoCard,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Opt { Start, Stop, Style, Value, Clock, Light, Tint }
/// Pagina che prende il posto del pannello.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Page { #[default] Main, Saver, News }
pub type Hit = ([f32; 4], Act);

/// Scorciatoia in attesa dei tasti nuovi: quale, secondi rimasti, combinazione appena rifiutata perché già di un altro comando.
#[derive(Clone, Copy)]
pub struct Capture { pub slot: usize, pub left: u32, pub taken: Option<Key> }

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Run { #[default] Idle, On, Paused }
/// Cosa sta guardando l'utente nel pannello.
#[derive(Clone)]
pub struct Ui {
    pub tab: usize,
    /// Prima partita mostrata nello storico; partita aperta e stile della sua cartolina.
    pub from: usize, pub open: Option<usize>, pub style: Theme, pub copied: bool,
    /// Scelta di timer (0) o sveglia (1) in corso, e stato del timer.
    pub tool: Option<usize>, pub run: Run,
    /// Colore che si sta scegliendo dalla tavolozza.
    pub pick: Option<usize>,
    /// Gioco di cui si sta usando il profilo.
    pub game: String,
    /// Cartolina aperta da sola, perché la partita è appena finita.
    pub ended: bool,
    pub page: Page,
    /// Secondi dopo cui Windows spegne lo schermo; versione nuova, a che punto è e la scritta che la annuncia; programma gestito da winget.
    pub off: Option<u32>, pub news: Option<(String, Step)>, pub tag: String, pub managed: bool,
}
impl Default for Ui { fn default() -> Ui { Ui { tab: 0, from: 0, open: None, style: Blocchi, copied: false, tool: None, run: Run::Idle, pick: None, game: String::new(), ended: false, page: Page::Main, off: None, news: None, tag: String::new(), managed: false } } }

pub struct View<'a> {
    pub cfg: &'a Config, pub d: &'a Data,
    /// Dati mostrati il secondo prima: le palette cadono da quelli.
    pub old: &'a Data,
    pub hist: &'a History,
    pub ses: Option<&'a Summary>, pub live: bool, pub log: &'a [Summary],
    pub note: Option<(&'a str, Act)>, pub busy_keys: &'a [Key], pub capture: Option<Capture>, pub auto: bool,
    pub hover: Option<Act>, pub focus: Option<usize>, pub ui: &'a Ui,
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
pub fn contrast(a: u32, b: u32) -> f32 { let (x, y) = (lum(a).max(lum(b)), lum(a).min(lum(b))); (x + 0.05) / (y + 0.05) }
/// Testo e alone su uno sfondo `c` trasparente al `clear`%. Da metà in poi conta più il gioco che lo sfondo:
/// il testo scuro diventa del colore della tessera con bordo scuro, leggibile su qualsiasi scena.
fn face(c: u32, clear: u32) -> (u32, (u32, f32)) {
    let (t, h) = if clear >= 50 && lum(c) > MID { (c, 0x111111) } else { (ink(c), c) };
    (t, (h, clear as f32 / 100.0 * 0.6))
}
pub fn tint(c: u32) -> u32 { if lum(c) > MID { mix(c, 0xffffff, 0.55) } else { mix(c, 0, 0.45) } }
/// Ombra sotto i grafici: più scura ma anche più satura, così il colore non si spegne.
pub fn shade(c: u32) -> u32 {
    if lum(c) <= MID { return mix(c, 0xffffff, 0.16) }
    let ch = [16, 8, 0].map(|s| (c >> s & 255) as f32);
    let (hi, lo) = (ch[0].max(ch[1]).max(ch[2]), ch[0].min(ch[1]).min(ch[2]));
    let k = 0.82 + 0.12 * ((hi - lo) / hi * 2.5).min(1.0);
    ch.iter().fold(0, |a, v| a << 8 | ((hi - (hi - v) * 1.25) * k).clamp(0.0, 255.0) as u32)
}

// ---------- testo ----------
pub fn n0(v: Option<f32>) -> String { v.map(|x| format!("{x:.0}")).unwrap_or("–".into()) }
/// Con un decimale: solo per il dato principale di RAM e VRAM.
pub fn n1(v: Option<f32>) -> String { v.map(|x| decimal(format!("{x:.1}"))).unwrap_or("–".into()) }
pub fn with(v: Option<f32>, unit: &str) -> Option<String> { v.map(|x| format!("{x:.0}{unit}")) }
/// Frequenze: GHz con due decimali per la CPU, MHz per GPU e RAM.
pub fn ghz(d: &Data, unit: &str) -> Option<String> { d.cpu_ghz.map(|x| decimal(format!("{x:.2}")) + unit) }
/// Le voci che entrano in `n` caratteri: quelle in fondo che non ci stanno si tralasciano intere.
pub fn pack(v: &[String], n: usize) -> String { (0..=v.len()).rev().map(|k| v[..k].join(" ")).find(|s| s.chars().count() <= n).unwrap_or_default() }
pub fn ratio(a: Option<f32>, b: Option<f32>) -> Option<f32> { Some(a? / b?) }
pub fn some(x: Vec<Option<String>>) -> Vec<String> { x.into_iter().flatten().collect() }
pub fn dur(s: u32) -> String {
    match (s / 3600, s / 60 % 60) { (0, 0) => format!("{s} s"), (0, m) => format!("{m} min"), (h, m) => format!("{h} h {m} min") }
}
/// Data nella lingua scelta, nel formato di Windows ("ddd", "dddd d MMMM"…).
pub fn date(t: &Time, fmt: &str) -> String {
    crate::sys::date(t, fmt).trim_end_matches('.').to_string()
}
pub fn hms(t: &Time, secs: bool) -> String { if secs { format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond) } else { format!("{:02}:{:02}", t.wHour, t.wMinute) } }
/// Cosa mostrano le palette dell'orologio, adesso e prima: l'ora, oppure il timer. Con quattro cifre il timer è in minuti e secondi, sopra l'ora in ore e minuti.
fn clock_text(d: &Data, secs: bool) -> [String; 2] {
    let Some(v) = d.digits else { return [hms(&d.time, secs), hms(&d.old, secs)] };
    let from = if v[0][0] + v[0][1] > 0 { 0 } else { 2 };
    v.map(|n| if secs { format!("{}{}:{}{}:{}{}", n[0], n[1], n[2], n[3], n[4], n[5]) } else { format!("{}{}:{}{}", n[from], n[from + 1], n[from + 2], n[from + 3]) })
}

// ---------- palette ----------
/// Aspetto di una fila di palette: due metà di tono diverso, cifre, alone, opacità, e lo sfondo che c'è dietro (colore, opacità).
#[derive(Clone, Copy)]
pub struct Leaf { font: Font, size: f32, tones: [u32; 2], ink: u32, halo: (u32, f32), a: f32, under: (u32, f32) }
impl Leaf { pub fn digits(&self) -> u32 { self.ink } pub fn tones(&self) -> [u32; 2] { self.tones } pub fn back(&self) -> u32 { self.tones[1] } }
/// Larghezza di una paletta, spazio tra due palette e tra due coppie, per palette alte `h`.
fn flap(h: f32) -> (f32, f32, f32) { ((h * 0.64).round(), (h * 0.05).round().max(1.0), (h * 0.2).round()) }
pub fn flaps_w(secs: bool, h: f32) -> f32 {
    let ((w, gap, sep), n) = (flap(h), if secs { 3.0 } else { 2.0 });
    n * (w * 2.0 + gap) + (n - 1.0) * sep
}
/// Larghezza di `n` palette in fila.
pub fn row_w(n: usize, h: f32) -> f32 { let (w, gap, _) = flap(h); n as f32 * (w + gap) - gap }
/// Le due metà di una paletta: stesso colore dello sfondo `c`, appena più scure o più chiare, purché le cifre si leggano sempre.
fn flap_tones(c: u32) -> [u32; 2] {
    let (near, far) = if lum(c) > MID { (0, 0xffffff) } else { (0xffffff, 0) };
    let k = if near == 0 { [0.2, 0.11] } else { [0.09, 0.17] };
    let v = k.map(|k| mix(c, near, k));
    if v.iter().all(|x| contrast(*x, ink(c)) >= 4.5) { v } else { [mix(c, far, 0.28), mix(c, far, 0.16)] }
}
/// Le due metà di una paletta di colore proprio `c`, come nel tema Solari: quella sopra è appena più scura.
pub fn leaf_tones(c: u32) -> [u32; 2] {
    let v = if ink(c) == 0x111111 { [mix(c, 0, 0.11), c] } else { [c, mix(c, 0xffffff, 0.07)] };
    if v.iter().all(|x| contrast(*x, ink(c)) >= 4.5) { v } else { let far = ink(c) ^ if ink(c) == 0x111111 { 0xeeeeee } else { 0xffffff }; [mix(c, far, 0.24), mix(c, far, 0.14)] }
}
/// Colore delle palette per cifre `t` sullo sfondo `bg`: della stessa tinta, ma staccate da quello.
fn leaf_color(bg: u32, t: u32) -> u32 {
    if lum(t) <= MID { return mix(bg, 0xffffff, 0.7) }
    // Sfondo chiaro e cifre chiare: le palette devono essere scure.
    if lum(bg) > 0.09 { return mix(mix(bg, 0, 0.9), 0xffffff, 0.03) }
    let ch = [16, 8, 0].map(|s| (bg >> s & 255) as f32);
    let (hi, lo) = (ch[0].max(ch[1]).max(ch[2]), ch[0].min(ch[1]).min(ch[2]));
    let add = 16.0 * (1.0 - (hi - lo) / hi.max(1.0));
    ch.iter().fold(0, |a, v| a << 8 | (v * 1.45 + add).min(255.0) as u32)
}
/// Palette alla maniera degli altri temi: ricavate dallo sfondo `c` che hanno dietro, con cifre `t`.
pub fn plain(cfg: &Config, c: u32, t: u32, halo: (u32, f32), a: f32, under: f32) -> Leaf { Leaf { halo, a, under: (c, under), ..tinted(cfg.theme, c, t) } }
/// Le stesse, opache, per il tema dato.
pub fn tinted(theme: Theme, c: u32, t: u32) -> Leaf { Leaf { font: if theme == Capsula { Font::FBold } else { Font::Bold }, size: 0.86, tones: flap_tones(c), ink: t, halo: (0, 0.0), a: 1.0, under: (c, 1.0) } }
/// Un colore scelto a mano può confondersi con le palette: si porta verso il nero o il bianco quanto basta.
pub fn legible(c: u32, on: [u32; 2]) -> u32 { let e = ink(on[0]); (0..=20).map(|k| mix(c, e, k as f32 / 20.0)).find(|x| on.iter().all(|t| contrast(*x, *t) >= 4.5)).unwrap_or(e) }
/// Cifre dell'orologio nel tema Capsula: il loro colore, leggibile sulle palette dello sfondo `bg`.
pub fn digits_ink(p: &Palette, bg: u32) -> u32 { legible(p[CLOCK], flap_tones(bg)) }
/// Palette del tema Solari per la riga `i`, su sfondo opaco all'`a`.
pub fn solari(p: &Palette, solid: bool, i: usize, clear: u32, bg: u32) -> Leaf {
    let a = 1.0 - clear as f32 / 100.0;
    let c = p[i];
    let base = if solid { c } else { leaf_color(p[BG], c) };
    let tones = leaf_tones(base);
    let t = if solid { ink(base) } else { legible(c, tones) };
    let (t, h) = if clear >= 50 && lum(t) <= MID { (tones[1], 0x111111) } else { (t, tones[0]) };
    Leaf { font: Font::Bold, size: 0.8, tones, ink: t, halo: (h, clear as f32 / 100.0 * 0.6), a, under: (bg, a) }
}
/// Una paletta senza segni, che cambia solo colore: `new` e `old` sono i toni delle due metà. Con `None` non partecipa al giro in corso.
pub fn pixel(g: &Gfx, bg: u32, flip: Option<f32>, new: [u32; 2], old: [u32; 2], [x, y, w, h]: [f32; 4]) {
    if flip.is_none() && g.redoing() { return }
    let f = flip.unwrap_or(0.0);
    let (mid, cut) = (y + h / 2.0, (h / 26.0).max(1.5));
    let half = |c: u32, side: usize, from: f32, to: f32| {
        let (p, l) = (if side == 0 { mid - cut / 2.0 - to * (h - cut) / 2.0 } else { mid + cut / 2.0 + from * (h - cut) / 2.0 }, (to - from) * (h - cut) / 2.0);
        if l > 0.05 { g.rect(x, p, w, l, c) }
    };
    let draw = || {
        if f <= 0.0 { half(new[0], 0, 0.0, 1.0); half(new[1], 1, 0.0, 1.0); return }
        let turn = ((1.0 - f).powf(1.7) * std::f32::consts::PI).cos();
        let (up, down) = (turn.max(0.0), (-turn).max(0.0));
        half(new[0], 0, up, 1.0);
        half(old[1], 1, down, 1.0);
        half(mix(old[0], 0, (1.0 - up) * 0.3), 0, 0.0, up);
        half(mix(new[1], 0, (1.0 - down) * 0.3), 1, 0.0, down);
    };
    if flip.is_none() { draw() } else { g.live([x, y, w, h], (bg, 1.0), draw) }
}
/// Una paletta divisa a metà dal perno. Quando cambia, la metà sopra con il segno vecchio cade sul perno e scopre quello nuovo. Aspetto e segno: adesso e prima.
fn cell(g: &Gfx, [l, b]: [&Leaf; 2], flip: f32, n: char, o: char, x: f32, y: f32, h: f32) {
    let same = n == o && l.ink == b.ink && l.tones == b.tones;
    if same && g.redoing() { return }
    let w = flap(h).0;
    let (size, mid, cut) = (h * l.size, y + h / 2.0, (h / 26.0).clamp(1.5, 6.0));
    // Mezza paletta: `side` 0 sopra e 1 sotto, visibile solo tra `from` e `to` (frazioni della sua altezza, dal perno in fuori).
    let half = |(ch, l): (char, &Leaf), side: usize, from: f32, to: f32, dark: f32| {
        if to - from < 0.01 { return }
        let (s, edge) = if side == 0 { (-1.0, mid - cut / 2.0) } else { (1.0, mid + cut / 2.0) };
        let (p, q) = (edge + s * from * (h - cut) / 2.0, edge + s * to * (h - cut) / 2.0);
        g.clip([x, p.min(q), w, (p - q).abs()], || {
            g.rect_a(x, y, w, h, mix(l.tones[side], 0, dark), l.a);
            if ch == NOTE { note(g, x + w / 2.0, mid, size * 0.72, l.ink) } else if ch != ' ' { g.glyph(ch, x + w / 2.0, mid + size * 0.345, l.font, size, w * 0.9, l.ink) }
        });
    };
    let (n, o) = ((n, l), (o, b));
    let draw = || {
        if same || flip <= 0.0 { half(n, 0, 0.0, 1.0, 0.0); half(n, 1, 0.0, 1.0, 0.0); return }
        // Cade accelerando, come per il suo peso: da 1 (in alto) a 0 (di taglio) a -1 (in basso).
        let turn = ((1.0 - flip).powf(1.7) * std::f32::consts::PI).cos();
        // Ferme dietro: sopra il segno nuovo, sotto il vecchio; si disegna solo ciò che la paletta in movimento non copre.
        let (up, down) = (turn.max(0.0), (-turn).max(0.0));
        half(n, 0, up, 1.0, 0.0);
        half(o, 1, down, 1.0, 0.0);
        let (ch, side, k) = if turn > 0.0 { (o, 0, up) } else { (n, 1, down) };
        let edge = if side == 0 { mid - cut / 2.0 } else { mid + cut / 2.0 };
        if k > 0.02 { g.squash(edge, k, || half(ch, side, 0.0, 1.0, (1.0 - k) * 0.3)) }
    };
    if same { draw() } else { g.live([x, y, w, h], l.under, draw) }
}
/// Una scritta su palette, una lettera ciascuna; `old` è quella che c'era prima. Restituisce la larghezza.
pub fn row(g: &Gfx, l: &Leaf, flip: f32, new: &str, old: &str, x: f32, y: f32, h: f32) -> f32 {
    let ((w, gap, _), halo) = (flap(h), g.halo.replace(l.halo));
    let (mut cx, mut o) = (x, old.chars());
    for n in new.chars() { cell(g, [l, l], flip, n, o.next().unwrap_or(' '), cx, y, h); cx += w + gap }
    g.halo.set(halo);
    cx - gap - x
}
/// Lo stesso per l'ora: i due punti non hanno una paletta, sono lo spazio tra le coppie.
pub fn clock(g: &Gfx, l: &Leaf, flip: f32, [new, old]: &[String; 2], x: f32, y: f32, h: f32) {
    let ((w, gap, sep), halo) = (flap(h), g.halo.replace(l.halo));
    let mut x = x;
    for (n, o) in new.chars().zip(old.chars()) {
        if n == ':' { x += sep - gap; continue }
        cell(g, [l, l], flip, n, o, x, y, h);
        x += w + gap;
    }
    g.halo.set(halo);
}
pub fn time_flaps(g: &Gfx, l: &Leaf, d: &Data, secs: bool, x: f32, y: f32, h: f32) { clock(g, l, d.flip, &clock_text(d, secs), x, y, h) }
/// Allineamento su `n` palette: a destra i numeri, a sinistra le scritte (che, se lunghe, si tagliano).
pub fn right(s: &str, n: usize) -> String { format!("{s:>n$}") }
pub fn left(s: &str, n: usize) -> String { format!("{:<n$}", s.chars().take(n).collect::<String>()) }

// ---------- musica ----------
/// La nota musicale non c'è nei caratteri della HUD: la si disegna, alta `h` e centrata in `x`, `y`.
const NOTE: char = '♪';
fn note(g: &Gfx, x: f32, y: f32, h: f32, c: u32) {
    let k = h / 15.5;
    for (a, b, w, h, r) in [(-3.7, -7.75, 11.0, 3.0, 0.0), (-3.7, -7.75, 2.0, 13.0, 0.0), (5.3, -7.75, 2.0, 11.0, 0.0), (-7.3, 3.25, 5.6, 4.5, 2.2), (1.7, 1.25, 5.6, 4.5, 2.2)] { g.rrect(x + a * k, y + b * k, w * k, h * k, r * k, c, 1.0) }
}
/// Il brano da mostrare nella HUD: non quello in pausa da un pezzo.
pub fn song<'a>(cfg: &Config, d: &'a Data) -> Option<&'a Song> { d.song.as_ref().filter(|s| cfg.show[MUSIC] && !s.quiet) }
/// Una scritta che può essere lunga quanto vuole: si stringe un poco, poi si taglia con i puntini. Restituisce la larghezza.
pub fn brief(g: &Gfx, s: &str, x: f32, y: f32, w: f32, f: Font, size: f32, c: u32) -> f32 {
    let size = size * (w / g.width(s, f, size).max(1.0)).clamp(0.84, 1.0);
    let all = g.width(s, f, size);
    if all <= w + 0.5 { return g.text(s, x, y, f, size, c, 1.0, Al::L) }
    let cut = |n: usize| s.chars().take(n).collect::<String>().trim_end().to_string() + "…";
    let count = s.chars().count();
    let (mut n, fits) = (((count as f32 * w / all) as usize + 2).min(count), |n: usize| n == 0 || g.width(&cut(n), f, size) <= w);
    while !fits(n) { n -= 1 }
    g.text(&cut(n), x, y, f, size, c, 1.0, Al::L)
}
/// Segni dei comandi, alti il doppio di `s`: 0 avvia, 1 pausa, 2 precedente, 3 successivo.
pub fn sign(g: &Gfx, i: usize, x: f32, y: f32, s: f32, c: u32) {
    let tri = |from: f32, to: f32| { let p = [(from, -s), (to, 0.0), (from, s)].map(|p| Vector2 { x: x + p.0 * s, y: y + p.1 }); g.curve(&p, y + s, (c, 1.0), Some((c, 1.0))) };
    let bar = |at: f32, w: f32| g.rrect(x + at * s, y - s, w * s, s * 2.0, 0.5, c, 1.0);
    match i { 0 => tri(-0.65, 1.0), 1 => { bar(-0.8, 0.55); bar(0.25, 0.55) } 2 => { bar(-1.0, 0.35); tri(1.0, -0.45) } _ => { tri(-1.0, 0.45); bar(0.65, 0.35) } }
}
/// La copertina; finché non c'è, una nota sul colore `c`.
pub fn cover(g: &Gfx, song: &Song, [x, y, s]: [f32; 3], r: f32, c: u32) {
    if let Some(p) = &song.cover { return g.pic(p, x, y, s, r) }
    g.rrect(x, y, s, s, r, mix(c, ink(c), 0.14), 1.0);
    note(g, x + s / 2.0, y + s / 2.0, s * 0.48, ink(c));
}
/// La striscia della musica, come le altre tessere: il colore pieno arriva fin dove è arrivato il brano. I testi non passano `stop`.
pub fn strip(g: &Gfx, s: &Song, c: u32, [x, y, w, h]: [f32; 4], clear: u32, stop: Option<f32>) {
    let (a, (t, halo), full) = (1.0 - clear as f32 / 100.0, face(c, clear), (w * s.frac()).round());
    g.rect_a(x, y, full, h, c, a);
    g.rect_a(x + full, y, w - full, h, tint(c), a);
    cover(g, s, [x, y, h], 0.0, c);
    g.halo.set(halo);
    let (one, two, big, small) = (y + h * 0.46, y + h * 0.78, h * 0.3, h * 0.22);
    let end = x + w - h * 0.44;
    let tw = g.text(&s.time(), end, one, Font::Wide, big, t, 1.0, Al::R).max(g.text("Spotify", end, two, Font::Bold, small, t, 1.0, Al::R));
    let (tx, stop) = (x + h * 1.28, stop.unwrap_or(end - tw - h * 0.4));
    brief(g, &s.title, tx, one, stop - tx, Font::Wide, big, t);
    brief(g, &s.artist, tx, two, stop - tx, Font::Bold, small, t);
    g.halo.set((0, 0.0));
}
/// Palette della parte già suonata e di quella che manca: cifre di un altro colore, oppure palette più chiare se sono loro a essere colorate.
fn played(p: &Palette, solid: bool, clear: u32, bg: u32) -> [Leaf; 2] {
    let l = solari(p, solid, SONG, clear, bg);
    if solid { let mut q = *p; q[SONG] = tint(p[SONG]); return [l, solari(&q, true, SONG, clear, bg)] }
    let far = |a: u32, b: u32| (0..3).map(|i| (a >> (i * 8) & 255).abs_diff(b >> (i * 8) & 255)).max() > Some(70);
    // Se il tema ha un colore solo, la parte che manca è più spenta.
    let rest = Some(legible(p[GPU], l.tones)).filter(|c| far(*c, l.ink)).unwrap_or_else(|| (0..=10).map(|k| mix(l.tones[1], l.ink, 0.5 + k as f32 / 20.0)).find(|c| l.tones.iter().all(|t| contrast(*c, *t) >= 3.0)).unwrap_or(l.ink));
    [l, Leaf { ink: rest, ..l }]
}
/// Il brano su `n` palette: le lettere prendono colore una alla volta, man mano che va avanti. `now` e `was`: brano e ora, adesso e un secondo prima.
pub fn title(g: &Gfx, looks: (&Palette, bool, u32, u32), flip: f32, now: (&Song, &Time), was: (Option<&Song>, &Time), n: usize, artist: bool, [x, y, h]: [f32; 3]) -> f32 {
    let (p, solid, clear, bg) = looks;
    let (l, (w, gap, _)) = (played(p, solid, clear, bg), flap(h));
    let text = |s: Option<&Song>, t: &Time| { let s = s.map_or((String::new(), 0.0), |s| (s.page(n, artist, t), s.frac())); let lit = (s.0.chars().count() as f32 * s.1).round() as usize; (left(&s.0, n), lit) };
    let (a, b) = (text(Some(now.0), now.1), text(was.0, was.1));
    let halo = g.halo.replace(l[0].halo);
    for (i, (c, o)) in a.0.chars().zip(b.0.chars()).enumerate() { cell(g, [&l[(i >= a.1) as usize], &l[(i >= b.1) as usize]], flip, c, o, x + (w + gap) * i as f32, y, h) }
    g.halo.set(halo);
    row_w(n, h)
}

// ---------- avvisi ----------
/// Testo dell'avviso in corso.
pub fn alert_text(d: &Data) -> Option<&'static str> { d.alert.map(|i| tr([K::GpuHot, K::CpuHot, K::VramFull, K::RamFull, K::Stutter, K::Lost][i])) }
/// Lo stesso con il valore che lo ha fatto scattare, dove c'è posto.
fn alert_full(d: &Data) -> Option<String> {
    let i = d.alert?;
    let v = match i { 0 => with(d.gpu_t, "°"), 1 => with(d.cpu_t, "°"), 2 => d.vram.map(|x| decimal(format!("{x:.1}")) + " GB"), 3 => with(ratio(d.ram, d.ram_tot).map(|x| x * 100.0), "%"), 5 => with(d.loss, "%"), _ => None };
    Some(format!("{} {}", if i == 5 { tr(K::Loss) } else { alert_text(d)? }, v.unwrap_or_default()).trim_end().to_string())
}
/// Riquadro su cui compare l'avviso, tra quelli grandi.
pub fn alert_comp(d: &Data) -> Option<usize> { d.alert.map(|i| [GPU, CPU, GPU, RAM, FPS, NET][i]) }

// ---------- compatta ----------
/// Al posto del colore: l'orologio si disegna a parte.
struct Item { id: usize, label: &'static str, val: String, mm: String, frac: Option<f32>, comp: usize, alert: bool }
fn items(cfg: &Config, d: &Data) -> Vec<Item> {
    let it = |label, val, frac, comp| Item { id: 0, label, val, mm: String::new(), frac, comp, alert: false };
    let (g, c) = (d.gpu_u.map(|x| x / 100.0), d.cpu_u.map(|x| x / 100.0));
    let deg = |v: Option<f32>| v.map(|x| format!("{x:.0}°")).unwrap_or("–".into());
    let pct = |v: Option<f32>| v.map(|x| format!("{x:.0}%")).unwrap_or("–".into());
    let all = [
        it("FPS", n0(d.fps), None, FPS), it("GPU", deg(d.gpu_t), g, GPU), it("GPU", pct(d.gpu_u), g, GPU), it("VRAM", n1(d.vram), ratio(d.vram, d.vram_tot), GPU), it("CPU", deg(d.cpu_t), c, CPU),
        it("CPU", pct(d.cpu_u), c, CPU), it("RAM", n1(d.ram), ratio(d.ram, d.ram_tot), RAM), it("Watt", n0(d.watt()), None, WATT), it("", clock_text(d, false)[0].clone(), None, CLOCK), it("Ping", n0(d.ping), None, NET),
        it("GPU", n0(d.gpu_mhz), None, GPU), it("CPU", ghz(d, "").unwrap_or("–".into()), None, CPU), it("RAM", n0(d.ram_mhz), None, RAM),
    ];
    let hot = d.alert.map(|i| [1, 4, 3, 6, 0, PING][i]);
    // Un dato con un avviso si mostra anche se è nascosto, per il tempo dell'avviso.
    let mut v: Vec<Item> = all.into_iter().enumerate().filter(|(i, _)| hot == Some(*i) || (cfg.show[*i] && (*i != PING || d.ping.is_some()))).map(|(i, mut x)| {
        x.id = i;
        if hot == Some(i) { x.alert = true; x.label = alert_text(d).unwrap_or(x.label); if i == PING { x.val = pct(d.loss) } }
        else if let (true, Some((lo, hi))) = (cfg.show_mm(), d.mm.get(i).copied().flatten()) { x.mm = format!("{lo:.0}/{hi:.0}") }
        // Le frequenze hanno l'unità al posto di minimo e massimo.
        if i >= CLOCKS { x.mm = if i == CLOCKS + 1 { "GHz" } else { "MHz" }.into() }
        x
    }).collect();
    // Ogni frequenza accanto al suo componente; l'orologio chiude sempre la fila.
    v.sort_by_key(|i| [0, 1, 2, 4, 5, 6, 8, 10, 12, 11, 3, 7, 9][i.id]);
    v
}
/// I dati in fila con il posto del brano (`None`): subito prima dell'orologio, che resta l'ultimo.
fn queue(it: &[Item], music: bool) -> Vec<Option<&Item>> {
    let mut v: Vec<_> = it.iter().map(Some).collect();
    if music { v.insert(it.iter().position(|i| i.comp == CLOCK).unwrap_or(it.len()), None) }
    v
}
/// Cambia solo quando cambia qualcosa di visibile: se è uguale non si ridisegna.
pub fn compact_key(cfg: &Config, d: &Data) -> String {
    let s: String = items(cfg, d).iter().map(|i| format!("{}{} {} {:.0};", i.label, i.val, i.mm, i.frac.unwrap_or(0.0) * 100.0)).collect();
    // Il brano avanza a passi: si ridisegna quando se ne vede uno. Solari scrive anche i minuti.
    let m = song(cfg, d).map(|m| format!("{}\n{}{}{}{}", m.title, m.artist, m.playing, m.cover.is_some(), if cfg.theme == Solari { m.now() + &m.page(WIDE, false, &d.time) } else { format!("{:.0}", m.frac() * 72.0) })).unwrap_or_default();
    s + &m + if d.ring { "!" } else { "" }
}
/// Larghezza delle tessere: più ampia quando ci sono minimo e massimo.
fn tw(cfg: &Config) -> f32 { if cfg.show_mm() { 216.0 } else { 168.0 } }
const TH: f32 = 48.0;
/// Altezza delle palette nella HUD compatta.
const FH: f32 = 36.0;
/// Tessera della musica nella colonna; palette del titolo in Solari.
const SH: f32 = 64.0;
const WIDE: usize = 21;
/// Posto per titolo e artista nella capsula, e per artista e minuti accanto alle palette.
fn song_w(g: &Gfx, s: &Song, solari: bool) -> f32 {
    if solari { return row_w(WIDE, FH) + 12.0 + g.width(&s.artist, Font::Bold, 15.0).max(g.width(&s.time(), Font::Bold, 13.0)).min(170.0) }
    53.0 + g.width(&s.title, Font::FBold, 15.0).max(g.width(&s.artist, Font::FMed, 13.0)).min(190.0)
}
/// Numeri accanto a cui sta l'unità, invece dell'anello.
fn unit(i: &Item) -> Option<&'static str> { match i.id { 0 => Some("fps"), 7 => Some("W"), PING => Some("ms"), CLOCKS.. => Some(i.label), _ => None }.map(|u| if i.alert { i.label } else { u }) }
fn pill_w(g: &Gfx, i: &Item) -> f32 {
    let mm = g.width(&i.mm, Font::FMed, 13.0);
    match unit(i) {
        _ if i.comp == CLOCK => flaps_w(false, FH),
        Some(u) => g.width(&i.val, Font::FBold, 27.0) + 6.0 + g.width(u, Font::FMed, 15.0).max(mm),
        None => 53.0 + g.width(i.label, Font::FMed, 15.0).max(mm),
    }
}
/// Palette per ogni dato: sempre le stesse, così la HUD non cambia larghezza quando un numero perde una cifra.
fn cells(i: &Item) -> usize { [3, 3, 4, 4, 3, 4, 4, 3, 5, 3, 4, 4, 4][i.id].max(i.val.chars().count()) }
fn solari_w(g: &Gfx, i: &Item) -> f32 {
    if i.comp == CLOCK { return flaps_w(false, FH) }
    row_w(cells(i), FH) + 8.0 + g.width(i.label, Font::Bold, 15.0).max(g.width(&i.mm, Font::Bold, 13.0))
}
pub fn compact_size(g: &Gfx, cfg: &Config, d: &Data) -> (f32, f32) {
    let (it, m) = (items(cfg, d), song(cfg, d));
    if it.is_empty() && m.is_none() { return (0.0, 0.0) }
    let (n, one) = (it.len() as f32, m.is_some() as u32 as f32);
    match cfg.theme {
        Blocchi if cfg.row => (tw(cfg) * (n + one), TH),
        Blocchi => (tw(cfg), TH * n + SH * one),
        Capsula => ((it.iter().map(|i| pill_w(g, i)).chain(m.map(|m| song_w(g, m, false))).sum::<f32>() + 24.0 * (n + one - 1.0) + 50.0).ceil(), 60.0),
        // Il titolo ha una riga sua, che l'orologio chiude.
        Solari => {
            let line = |w: &[f32]| w.iter().sum::<f32>() + 22.0 * (w.len() as f32 - 1.0).max(0.0);
            let (mut up, mut low) = (vec![], vec![]);
            if let Some(m) = m { low.push(song_w(g, m, true)) }
            for i in &it { if m.is_some() && i.comp == CLOCK { &mut low } else { &mut up }.push(solari_w(g, i)) }
            ((line(&up).max(line(&low)) + 28.0).ceil(), if up.is_empty() || low.is_empty() { 60.0 } else { 108.0 })
        }
    }
}
pub fn compact(g: &Gfx, cfg: &Config, d: &Data, old: &Data) {
    let p = cfg.palette();
    let a = 1.0 - cfg.clear as f32 / 100.0;
    let (it, music) = (items(cfg, d), song(cfg, d));
    match cfg.theme {
        Blocchi => {
            let tw = tw(cfg);
            let mut at = (0.0, 0.0);
            for i in queue(&it, music.is_some()) {
                let (x, y) = at;
                if cfg.row { at.0 += tw } else { at.1 += if i.is_some() { TH } else { SH } }
                let Some(i) = i else {
                    let Some(s) = music else { continue };
                    let (c, full) = (p[SONG], (tw * s.frac()).round());
                    let (h, one, two, big, small) = if cfg.row { (TH, 21.0, 38.0, 15.0, 13.0) } else { (SH, 28.0, 50.0, 18.0, 15.0) };
                    g.rect_a(x, y, full, h, c, a);
                    g.rect_a(x + full, y, tw - full, h, tint(c), a);
                    let (t, halo) = face(c, cfg.clear);
                    g.halo.set(halo);
                    brief(g, &s.title, x + 12.0, y + one, tw - 24.0, Font::Bold, big, t);
                    brief(g, &s.artist, x + 12.0, y + two, tw - if s.playing { 24.0 } else { 46.0 }, Font::Bold, small, t);
                    if !s.playing { sign(g, 1, x + tw - 19.0, y + two - small * 0.36, small * 0.42, t) }
                    continue;
                };
                if i.comp == CLOCK {
                    let c = if d.ring { ink(p[CLOCK]) } else { p[CLOCK] };
                    let (t, halo) = face(c, cfg.clear);
                    g.rect_a(x, y, tw, TH, c, a);
                    g.halo.set(halo);
                    let fw = flaps_w(false, FH);
                    // Con il timer in corso l'ora passa nella scritta.
                    let (day, room) = (if d.digits.is_some() { hms(&d.time, false) } else { date(&d.time, "ddd").to_uppercase() }, tw - 24.0 - fw - 6.0);
                    g.text(&day, x + 12.0, y + 29.5, Font::Bold, 15.0 * (room / g.width(&day, Font::Bold, 15.0).max(1.0)).min(1.0), t, 1.0, Al::L);
                    time_flaps(g, &plain(cfg, c, t, halo, a, a), d, false, x + tw - 12.0 - fw, y + 6.0, FH);
                    continue;
                }
                let c = p[i.comp];
                // Pieno e vuoto affiancati, non sovrapposti: così la trasparenza è uniforme.
                let full = i.frac.map_or(tw, |f| (tw * f.clamp(0.0, 1.0)).round());
                g.rect_a(x, y, full, TH, c, a);
                g.rect_a(x + full, y, tw - full, TH, tint(c), a);
                let (t, halo) = face(c, cfg.clear);
                g.halo.set(halo);
                let vw = g.text(&i.val, x + tw - 12.0, y + 33.0, Font::Wide, 25.0, t, 1.0, Al::R);
                let two = i.id >= CLOCKS;
                let lw = g.text(i.label, x + 12.0, y + if two { 22.0 } else { 29.5 }, Font::Bold, 15.0 * ((tw - 32.0 - vw) / g.width(i.label, Font::Bold, 15.0).max(1.0)).min(1.0), t, 1.0, Al::L);
                if i.alert { g.rect(x, y + TH - 5.0, tw, 5.0, t) }
                if two { g.text(&i.mm, x + 12.0, y + 38.0, Font::Bold, 13.0, t, 1.0, Al::L); }
                else if !i.mm.is_empty() {
                    // Accanto al numero; se i valori sono lunghi si stringe invece di toccare l'etichetta.
                    let (w, room) = (g.width(&i.mm, Font::Bold, 13.0), tw - 24.0 - lw - vw - 16.0);
                    g.text(&i.mm, x + tw - 12.0 - vw - 8.0, y + 33.0, Font::Bold, 13.0 * (room / w).min(1.0), t, 1.0, Al::R);
                }
            }
        }
        Capsula => {
            let (w, h) = compact_size(g, cfg, d);
            let (t, halo) = face(p[BG], cfg.clear);
            g.rrect(0.0, 0.0, w, h, 30.0, p[BG], 0.88 * a);
            g.halo.set(halo);
            let digits = if cfg.clear >= 50 { t } else { digits_ink(p, p[BG]) };
            let mut x = 26.0;
            for i in queue(&it, music.is_some()) {
                let Some(i) = i else {
                    let Some(s) = music else { continue };
                    g.ring(x + 22.0, 30.0, 19.5, 4.0, s.frac(), p[SONG], t);
                    sign(g, !s.playing as usize, x + 22.0, 30.0, 6.5, t);
                    brief(g, &s.title, x + 53.0, 27.0, 190.0, Font::FBold, 15.0, t);
                    brief(g, &s.artist, x + 53.0, 43.5, 190.0, Font::FMed, 13.0, t);
                    x += song_w(g, s, false) + 24.0;
                    continue;
                };
                let wd = pill_w(g, i);
                let small = if i.mm.is_empty() { (39.5, 35.5) } else { (25.0, 27.0) };
                if i.comp == CLOCK { time_flaps(g, &plain(cfg, p[BG], digits, halo, a, 0.88 * a), d, false, x, 12.0, FH) }
                else if let Some(u) = unit(i) {
                    let ux = x + 6.0 + g.text(&i.val, x, 39.5, Font::FBold, 27.0, if i.comp == WATT || i.comp == NET { p[i.comp] } else { t }, 1.0, Al::L);
                    g.text(u, ux, small.0, Font::FMed, 15.0, t, 1.0, Al::L);
                    if !i.mm.is_empty() { g.text(&i.mm, ux, 41.5, Font::FMed, 13.0, t, 1.0, Al::L); }
                } else {
                    g.ring(x + 22.0, 30.0, 19.5, 4.0, i.frac.unwrap_or(0.0), p[i.comp], t);
                    g.text(&i.val, x + 22.5, 35.0, Font::FBold, 14.0, t, 1.0, Al::C);
                    g.text(i.label, x + 53.0, small.1, Font::FMed, 15.0, t, 1.0, Al::L);
                    if !i.mm.is_empty() { g.text(&i.mm, x + 53.0, 43.5, Font::FMed, 13.0, t, 1.0, Al::L); }
                }
                if i.alert || (i.comp == CLOCK && d.ring) { g.rrect(x, 53.0, wd, 4.0, 2.0, t, 1.0) }
                x += wd + 24.0;
            }
        }
        Solari => {
            let (w, h) = compact_size(g, cfg, d);
            let (t, halo) = face(p[BG], cfg.clear);
            g.rect_a(0.0, 0.0, w, h, p[BG], a);
            g.halo.set(halo);
            let before = items(cfg, old);
            let mut x = 14.0;
            for i in &it {
                let wd = solari_w(g, i);
                let (x0, y) = if music.is_some() && i.comp == CLOCK { (w - 14.0 - wd, h - 48.0) } else { (x, 12.0) };
                if i.comp == CLOCK { time_flaps(g, &solari(p, cfg.solid, CLOCK, cfg.clear, p[BG]), d, false, x0, y, FH) } else {
                    let (n, l) = (cells(i), solari(p, cfg.solid, i.comp, cfg.clear, p[BG]));
                    let was = before.iter().find(|o| o.id == i.id).map_or(&i.val, |o| &o.val);
                    let lx = x + 8.0 + row(g, &l, d.flip, &right(&i.val, n), &right(was, n), x, 12.0, FH);
                    g.text(i.label, lx, if i.mm.is_empty() { 35.5 } else { 27.0 }, Font::Bold, 15.0, t, 1.0, Al::L);
                    if !i.mm.is_empty() { g.text(&i.mm, lx, 43.5, Font::Bold, 13.0, t, 1.0, Al::L); }
                }
                if i.alert || (i.comp == CLOCK && d.ring) { g.rect(x0, y + 40.0, wd, 4.0, t) }
                x += wd + 22.0;
            }
            if let Some(s) = music {
                let y = h - 48.0;
                let x = 26.0 + title(g, (p, cfg.solid, cfg.clear, p[BG]), d.flip, (s, &d.time), (song(cfg, old), &old.time), WIDE, false, [14.0, y, FH]);
                brief(g, &s.artist, x, y + 15.0, 170.0, Font::Bold, 15.0, t);
                let tw = g.text(&s.time(), x, y + 31.5, Font::Bold, 13.0, t, 1.0, Al::L);
                if !s.playing { sign(g, 1, x + tw + 14.0, y + 27.0, 5.5, t) }
            }
        }
    }
    g.halo.set((0, 0.0));
}

// ---------- pezzi comuni ----------
pub fn points(q: &[f32], n: usize, x: f32, y: f32, w: f32, h: f32, lo: f32, hi: f32) -> Vec<Vector2> {
    let start = q.iter().rposition(|v| v.is_nan()).map_or(0, |i| i + 1);
    let q = &q[start..];
    let off = n.saturating_sub(q.len());
    q.iter().enumerate().map(|(i, v)| Vector2 { x: x + w * (off + i) as f32 / (n - 1).max(1) as f32, y: y + h - (v.clamp(lo, hi) - lo) / (hi - lo) * h }).collect()
}
fn live_chart(g: &Gfx, q: &VecDeque<f32>, r: [f32; 4], range: (f32, f32), line: (u32, f32), fill: (u32, f32)) {
    if g.redoing() { return }
    let v: Vec<f32> = q.iter().copied().collect();
    g.curve(&points(&v, 60, r[0], r[1], r[2], r[3], range.0, range.1), r[1] + r[3], line, Some(fill));
}
/// Scala per gli FPS: segue i valori senza ingigantire le piccole variazioni.
pub fn fps_range(v: impl Iterator<Item = f32> + Clone) -> (f32, f32) {
    let v = v.filter(|x| !x.is_nan());
    let (lo, hi) = (v.clone().fold(f32::MAX, f32::min), v.fold(0.0, f32::max));
    if hi == 0.0 { return (0.0, 60.0) }
    ((lo - (hi - lo).max(hi * 0.2)).max(0.0), hi + (hi * 0.05).max(4.0))
}
pub struct Block<'a> { title: String, big: String, det: Vec<String>, pub comp: usize, q: &'a VecDeque<f32>, range: (f32, f32), alert: bool }
pub fn blocks<'a>(v: &'a View) -> [Block<'a>; 4] {
    let d = v.d;
    let lost = d.loss.filter(|x| *x >= 0.5);
    let mut b = [
        Block { title: "FPS".into(), big: n0(d.fps), det: some(vec![with(d.low, "").map(|x| format!("{} {x}", tr(K::Low))), with(d.fps.map(|f| 1000.0 / f), " ms"), with(d.ping, " ms").map(|x| format!("Ping {x}")), with(lost, "%").map(|x| format!("{} {x}", tr(K::Lost)))]), comp: FPS, q: &v.hist.fps, range: fps_range(v.hist.fps.iter().copied()), alert: false },
        Block { title: d.gpu_name.clone(), big: with(d.gpu_u, "%").unwrap_or("–".into()), det: some(vec![with(d.gpu_t, "°"), with(d.gpu_w, " W"), with(d.gpu_mhz, " MHz"), with(d.vram, " GB")]), comp: GPU, q: &v.hist.gpu, range: (0.0, 104.0), alert: false },
        Block { title: d.cpu_name.clone(), big: with(d.cpu_u, "%").unwrap_or("–".into()), det: some(vec![with(d.cpu_t, "°"), with(d.cpu_w, " W"), ghz(d, " GHz")]), comp: CPU, q: &v.hist.cpu, range: (0.0, 104.0), alert: false },
        Block { title: "RAM".into(), big: n1(d.ram), det: some(vec![with(d.ram_tot, " GB").map(|x| format!("{} {x}", tr(K::Of))), with(d.ram_mhz, " MHz")]), comp: RAM, q: &v.hist.ram, range: (0.0, d.ram_tot.unwrap_or(32.0)), alert: false },
    ];
    // I pacchetti persi stanno insieme agli FPS.
    if let (Some(c), Some(s)) = (alert_comp(d).map(|c| if c == NET { FPS } else { c }), alert_full(d)) { for b in b.iter_mut().filter(|b| b.comp == c) { b.title = s.clone(); b.alert = true } }
    b
}
pub fn draw_block(g: &Gfx, b: &Block, c: u32, r: [f32; 4], size: f32, ch: f32, clear: u32) {
    let [x, y, w, h] = r;
    let (a, (t, halo)) = (1.0 - clear as f32 / 100.0, face(c, clear));
    g.halo.set(halo);
    g.rect_a(x, y, w, h, c, a);
    live_chart(g, b.q, [x, y + h - ch, w, ch], b.range, (t, 2.5), (shade(c), a));
    g.text(&b.title, x + 20.0, y + 32.0, Font::Bold, 16.0, t, 1.0, Al::L);
    let base = y + 46.0 + size * 0.7;
    g.text(&b.big, x + 19.0, base, Font::Wide, size, t, 1.0, Al::L);
    let k = ((w - 40.0) / (b.det.iter().map(|s| g.width(s, Font::Bold, 16.0) + 16.0).sum::<f32>() - 16.0).max(1.0)).min(1.0);
    let mut dx = x + 20.0;
    for s in &b.det { dx += g.text(s, dx, base + 27.0, Font::Bold, 16.0 * k, t, 1.0, Al::L) + 16.0 * k }
    if b.alert { g.rect(x, y + h - 8.0, w, 8.0, t) }
    g.halo.set((0, 0.0));
}
/// L'orologio come blocco: data in alto (o l'ora, se c'è il timer) e palette larghe quanto il blocco, finché c'è posto in altezza.
fn clock_block(g: &Gfx, v: &View, [x, y, w, h]: [f32; 4], clear: u32) {
    let (p, a) = (v.cfg.palette(), 1.0 - clear as f32 / 100.0);
    let c = if v.d.ring { ink(p[CLOCK]) } else { p[CLOCK] };
    let (t, halo) = face(c, clear);
    g.halo.set(halo);
    g.rect_a(x, y, w, h, c, a);
    let day = clock_label(v.d);
    g.text(&day, x + 20.0, y + 32.0, Font::Bold, 16.0 * ((w - 40.0) / g.width(&day, Font::Bold, 16.0).max(1.0)).min(1.0), t, 1.0, Al::L);
    let fh = (30..=84).rev().map(|h| h as f32).find(|h| flaps_w(true, *h) <= w - 40.0).unwrap_or(30.0);
    time_flaps(g, &plain(v.cfg, c, t, halo, a, a), v.d, true, x + 20.0, y + 48.0 + ((h - 68.0 - fh) / 2.0).round(), fh);
    g.halo.set((0, 0.0));
}
/// Scritta sopra le palette dell'orologio.
pub fn clock_label(d: &Data) -> String {
    if d.ring { tr(K::TimeUp).into() } else if d.digits.is_some() { format!("{}, {}", tr(K::Timer), hms(&d.time, false)) } else { date(&d.time, "dddd d MMMM") }
}
/// Le tre schede ad anello del tema Capsula: colore, valore nell'anello, frazione, righe di testo.
pub fn rings(v: &View) -> [(usize, String, f32, Vec<String>); 3] {
    let d = v.d;
    let ring = |t: Option<f32>, u: Option<f32>| with(t, "°").or(with(u, "%")).unwrap_or("–".into());
    [
        (GPU, ring(d.gpu_t, d.gpu_u), d.gpu_u.unwrap_or(0.0) / 100.0, some(vec![Some(format!("GPU {}", with(d.gpu_u, "%").unwrap_or_default())), with(d.gpu_w, " W"), with(d.gpu_mhz, " MHz"), with(d.vram, " GB")])),
        (CPU, ring(d.cpu_t, d.cpu_u), d.cpu_u.unwrap_or(0.0) / 100.0, some(vec![Some(format!("CPU {}", with(d.cpu_u, "%").unwrap_or_default())), with(d.cpu_w, " W"), ghz(d, " GHz")])),
        (RAM, n1(d.ram), ratio(d.ram, d.ram_tot).unwrap_or(0.0), some(vec![with(ratio(d.ram, d.ram_tot).map(|x| x * 100.0), "%").map(|x| format!("RAM {x}")), with(d.ram_tot, " GB").map(|x| format!("{} {x}", tr(K::Of))), with(d.ram_mhz, " MHz")])),
    ]
}

// ---------- tabellone ----------
/// Una riga del tabellone Solari: colore, etichetta, valore, dettagli.
type Line = (usize, String, String, String);
fn lines(cfg: &Config, d: &Data) -> Vec<Line> {
    let up = |s: &str| s.to_uppercase();
    let join = |v: Vec<Option<String>>| pack(&some(v), BOARD[2]);
    let mut l = vec![
        (FPS, "FPS".into(), n0(d.fps), join(vec![with(d.low, "").map(|x| format!("{} {x}", up(tr(K::Low)))), with(d.fps.map(|f| 1000.0 / f), "MS")])),
        (GPU, "GPU".into(), with(d.gpu_u, "%").unwrap_or("–".into()), join(vec![with(d.gpu_t, "°"), with(d.gpu_w, "W"), with(d.gpu_mhz, "MHZ"), with(d.vram, "GB")])),
        (CPU, "CPU".into(), with(d.cpu_u, "%").unwrap_or("–".into()), join(vec![with(d.cpu_t, "°"), with(d.cpu_w, "W"), ghz(d, "GHZ")])),
        (RAM, "RAM".into(), n1(d.ram), join(vec![with(d.ram_tot, "GB").map(|x| format!("{} {x}", up(tr(K::Of)))), with(d.ram_mhz, "MHZ")])),
    ];
    if d.ping.is_some() || alert_comp(d) == Some(NET) { l.push((NET, "PING".into(), n0(d.ping), join(vec![with(d.loss, "%").map(|x| format!("{} {x}", up(tr(K::Lost))))]))) }
    if cfg.show[TIME] {
        let [now, _] = clock_text(d, false);
        // Con il timer in corso l'ora passa nei dettagli.
        let rest = if d.digits.is_some() { format!("{} {}", up(tr(K::Timer)), hms(&d.time, true)) } else { format!(":{:02} {}", d.time.wSecond, up(&date(&d.time, "d MMM"))) };
        l.push((CLOCK, up(&date(&d.time, "ddd")), now, rest));
    }
    // Per i pacchetti persi la riga dice già tutto.
    if let (Some(c), Some(s)) = (alert_comp(d).filter(|c| *c != NET), alert_full(d)) { for x in l.iter_mut().filter(|x| x.0 == c) { x.3 = up(&s) } }
    l
}
/// Palette di etichetta, valore e dettagli.
const BOARD: [usize; 3] = [4, 5, 21];
fn board_parts(h: f32) -> (f32, f32, f32) { let vh = (h * 1.4).round(); (vh, row_w(BOARD[0], h) + (h * 0.6).round(), row_w(BOARD[1], vh) + (h * 0.6).round()) }
pub fn board_w(h: f32) -> f32 { let (_, a, b) = board_parts(h); a + b + row_w(BOARD[2], h) }
fn board_step(h: f32) -> f32 { (h * 1.4).round() + (h * 0.3).round() }
/// Le righe scelte da `keep` con palette alte `h`; quelle del valore sono più grandi. Restituisce l'altezza occupata.
pub fn board(g: &Gfx, v: &View, x: f32, y: f32, h: f32, clear: u32, bg: u32, keep: impl Fn(usize) -> bool) -> f32 {
    let (vh, a, b) = board_parts(h);
    let (p, was, dy) = (v.cfg.palette(), lines(v.cfg, v.old), ((vh - h) / 2.0).round());
    let mut y0 = y;
    // Il brano è una riga come le altre, con le lettere che si colorano: la penultima, o l'ultima se non c'è l'orologio.
    let mut music = song(v.cfg, v.d).filter(|_| keep(SONG));
    let mut tune = |y0: &mut f32| if let Some(s) = music.take() {
        let (l, was) = (solari(p, v.cfg.solid, SONG, clear, bg), song(v.cfg, v.old));
        row(g, &l, v.d.flip, &left("♪", BOARD[0]), &left(if was.is_some() { "♪" } else { "" }, BOARD[0]), x, *y0 + dy, h);
        row(g, &l, v.d.flip, &right(&s.short(), BOARD[1]), &right(&was.map(|s| s.short()).unwrap_or_default(), BOARD[1]), x + a, *y0, vh);
        title(g, (p, v.cfg.solid, clear, bg), v.d.flip, (s, &v.d.time), (was, &v.old.time), BOARD[2], true, [x + a + b, *y0 + dy, h]);
        *y0 += board_step(h);
    };
    for (c, label, val, det) in lines(v.cfg, v.d).into_iter().filter(|l| keep(l.0)) {
        if c == CLOCK { tune(&mut y0) }
        let l = solari(p, v.cfg.solid, c, clear, bg);
        let o = was.iter().find(|o| o.0 == c);
        let old = |i: usize| o.map_or("", |o| [&o.1, &o.2, &o.3][i]);
        for (i, (s, x, y, h)) in [(&label, x, y0 + dy, h), (&val, x + a, y0, vh), (&det, x + a + b, y0 + dy, h)].into_iter().enumerate() {
            let put = |s: &str| if i == 1 { right(s, BOARD[1]) } else { left(s, BOARD[i]) };
            row(g, &l, v.d.flip, &put(s), &put(old(i)), x, y, h);
        }
        if alert_comp(v.d) == Some(c) || (c == CLOCK && v.d.ring) { g.rect(x, y0 + vh + 2.0, board_w(h), 4.0, ink(bg)) }
        y0 += board_step(h);
    }
    tune(&mut y0);
    y0 - y
}

// ---------- ritmo dei fotogrammi ----------
/// Blocchi, il nastro: l'ultimo secondo, una striscia per fotogramma larga quanto è durato. Trama fitta = tanti FPS, una banda piena è uno scatto.
fn ribbon(g: &Gfx, beat: &[f32], [x, y, w, h]: [f32; 4], c: u32, a: f32) {
    let (Some((_, slow)), tot) = (pace(beat), beat.iter().sum::<f32>()) else { return g.rect_a(x, y, w, h, c, a) };
    let (mut at, dark) = (0.0, mix(c, ink(c), 0.3));
    for (i, f) in beat.iter().enumerate() {
        let (p, q) = (x + at / tot * w, x + (at + f) / tot * w);
        g.rect_a(p, y, q - p, h, if *f > slow { ink(c) } else if i % 2 == 1 { dark } else { c }, a);
        at += f;
    }
}
/// Capsula, il Morse: l'ultimo secondo su quattro righe. Un punto per fotogramma puntuale, una linea quando il gioco si pianta.
fn morse(g: &Gfx, beat: &[f32], [x, y, w, h]: [f32; 4], c: u32, t: u32) {
    const ROWS: usize = 4;
    let (Some((med, slow)), tot) = (pace(beat), beat.iter().sum::<f32>()) else { return };
    let (u, step) = (ROWS as f32 * w / tot, h / ROWS as f32);
    let (r, mut at) = ((med * u * 0.3).clamp(1.6, 3.4), 0.0);
    let line = |row: usize, from: f32, len: f32, c: u32| { let yy = y + step * (row as f32 + 0.5); g.dash((x + from, yy), (x + from + len.max(0.01), yy), c, 1.0, r * 2.0) };
    for f in beat {
        let row = ((at / w) as usize).min(ROWS - 1);
        let from = (at - row as f32 * w).min(w);
        if *f > slow {
            // Una linea che non sta nella riga continua in quella dopo.
            let len = f * u - med * u;
            let here = len.min(w - from);
            line(row, from, here, t);
            if len - here > 4.0 && row + 1 < ROWS { line(row + 1, 0.0, (len - here).min(w), t) }
        } else { line(row, from, 0.0, c) }
        at += f * u;
    }
}
/// Solari, le palette: l'ultimo minuto, una al secondo. Chiusa se è andato liscio, caduta quanto è stato lungo il fotogramma peggiore.
fn falls(g: &Gfx, cfg: &Config, worst: &VecDeque<f32>, [x, y, w, h]: [f32; 4]) {
    let (p, a, gap) = (cfg.palette(), 1.0 - cfg.clear as f32 / 100.0, 2.0);
    let (l, pitch) = (solari(p, cfg.solid, FPS, cfg.clear, p[BG]), (w + gap) / 60.0);
    // Cifre scure su palette chiare: la paletta caduta prende un altro colore del tema, altrimenti sembrerebbe un buco.
    let hot = if cfg.solid { p[CPU] } else { l.ink };
    for i in 0..60 {
        let v = (i + worst.len()).checked_sub(60).and_then(|k| worst.get(k)).copied().unwrap_or(0.0);
        let (px, top) = (x + pitch * i as f32, (v * h * 0.9).round());
        g.rect_a(px, y, pitch - gap, top, mix(p[BG], l.tones[1], 0.35), a);
        g.rect_a(px, y + top, pitch - gap, 3.0, if v > 0.0 { mix(p[BG], hot, 0.6) } else { l.tones[0] }, a);
        g.rect_a(px, y + top + 3.0, pitch - gap, h - top - 3.0, if v > 0.0 { hot } else { l.tones[1] }, a);
    }
}

// ---------- espansa ----------
/// Altezza delle palette del tabellone nella HUD espansa.
const EH: f32 = 30.0;
/// Spazio del ritmo dei fotogrammi in fondo.
fn rhythm_h(cfg: &Config) -> f32 { if !cfg.rhythm { 0.0 } else { [40.0, 92.0, 76.0][cfg.theme as usize] } }
pub fn expanded_size(cfg: &Config, d: &Data) -> (f32, f32) {
    let one = song(cfg, d).is_some() as u32 as f32;
    let (w, h) = match cfg.theme {
        Blocchi => (if cfg.show[TIME] { 1515.0 } else { 1232.0 }, 264.0 + SH * one),
        Capsula => (640.0, if cfg.show[TIME] { 390.0 } else { 326.0 } + 64.0 * one),
        Solari => (board_w(EH) + 36.0, (lines(cfg, d).len() as f32 + one) * board_step(EH) + 36.0 - 9.0),
    };
    (w, h + rhythm_h(cfg))
}
pub fn expanded(g: &Gfx, v: &View) {
    let (cfg, p, a) = (v.cfg, v.cfg.palette(), 1.0 - v.cfg.clear as f32 / 100.0);
    let ((w, h), rh) = (expanded_size(cfg, v.d), rhythm_h(cfg));
    let ((t, halo), music) = (face(p[BG], cfg.clear), song(cfg, v.d));
    match cfg.theme {
        Blocchi => {
            let mut x = 0.0;
            for (i, b) in blocks(v).iter().enumerate() {
                let w = if i == 0 { 383.0 } else { 283.0 };
                draw_block(g, b, p[b.comp], [x, 0.0, w, 264.0], if i == 0 { 84.0 } else { 62.0 }, 100.0, cfg.clear);
                x += w;
            }
            // L'orologio chiude la fila a tutta altezza: la musica passa sotto gli altri.
            if cfg.show[TIME] { clock_block(g, v, [x, 0.0, 283.0, h - rh], cfg.clear) }
            if let Some(s) = music { strip(g, s, p[SONG], [0.0, 264.0, x, SH], cfg.clear, None) }
            if rh > 0.0 && !g.redoing() { ribbon(g, &v.hist.beat, [0.0, h - rh, w, rh], p[GPU], a) }
        }
        Capsula => {
            g.rrect(0.0, 0.0, w, h, 34.0, p[BG], 0.92 * a);
            g.halo.set(halo);
            let warn = alert_comp(v.d);
            let fps_warn = warn == Some(FPS);
            let n = g.text(&n0(v.d.fps), 28.0, 74.0, Font::FBold, 64.0, t, 1.0, Al::L);
            let u = if fps_warn { alert_text(v.d).unwrap_or("fps") } else { "fps" };
            let used = 28.0 + n + 9.0 + g.text(u, 28.0 + n + 9.0, 74.0, Font::FMed, 17.0, t, 1.0, Al::L);
            if fps_warn { g.rrect(28.0, 82.0, used - 28.0, 5.0, 2.5, t, 1.0) }
            let mut x = 610.0;
            // Dal più importante: quelli che non ci stanno si tralasciano.
            let lost = with(v.d.loss, "%").filter(|_| warn == Some(NET)).map(|x| format!("{} {x}", tr(K::Lost)));
            for (l, s) in [(tr(K::Low), with(v.d.low, "")), (lost.as_deref().unwrap_or("Ping"), with(v.d.ping, " ms")), (tr(K::Frame), with(v.d.fps.map(|f| 1000.0 / f), " ms"))] {
                let Some(s) = s else { continue };
                let w = g.width(&s, Font::FBold, 22.0).max(g.width(l, Font::FMed, 14.0));
                if x - w < used + 16.0 { break }
                g.text(l, x - w, 46.0, Font::FMed, 14.0, t, 0.74, Al::L);
                g.text(&s, x - w, 73.0, Font::FBold, 22.0, t, 1.0, Al::L);
                if lost.as_deref() == Some(l) { g.rrect(x - w, 82.0, w, 5.0, 2.5, t, 1.0) }
                x -= w + 28.0;
            }
            live_chart(g, &v.hist.fps, [30.0, 94.0, 580.0, 90.0], fps_range(v.hist.fps.iter().copied()), (p[FPS], 2.5), (p[FPS], 0.18));
            for (i, (c, val, f, rows)) in rings(v).iter().enumerate() {
                let x = 30.0 + 197.0 * i as f32;
                g.ring(x + 46.0, 252.0, 41.0, 7.5, *f, p[*c], t);
                g.text(val, x + 46.5, 261.0, Font::FBold, 25.0, t, 1.0, Al::C);
                let y0 = 257.0 - (rows.len() as f32 - 1.0) * 10.5;
                for (k, r) in rows.iter().enumerate() { g.text(if k == 0 && warn == Some(*c) { alert_text(v.d).unwrap_or(r) } else { r }, x + 106.0, y0 + 21.0 * k as f32, if k == 0 { Font::FBold } else { Font::FMed }, 15.0, t, if k == 0 { 1.0 } else { 0.74 }, Al::L); }
                if warn == Some(*c) { g.rrect(x + 4.0, 304.0, 170.0, 5.0, 2.5, t, 1.0) }
            }
            if cfg.show[TIME] {
                let y = h - rh - 68.0;
                g.text(&clock_label(v.d), 30.0, y + 28.0, Font::FBold, 19.0, t, 1.0, Al::L);
                time_flaps(g, &plain(cfg, p[BG], if cfg.clear >= 50 { t } else { digits_ink(p, p[BG]) }, halo, a, 0.92 * a), v.d, true, 610.0 - flaps_w(true, 44.0), y, 44.0);
            }
            if let Some(s) = music {
                let y = 348.0;
                g.ring(54.0, y, 21.5, 5.0, s.frac(), p[SONG], t);
                sign(g, !s.playing as usize, 54.0, y, 7.0, t);
                let tw = g.text(&s.time(), 610.0, y + 6.0, Font::FBold, 17.0, t, 1.0, Al::R);
                brief(g, &s.title, 92.0, y - 3.0, 498.0 - tw, Font::FBold, 17.0, t);
                brief(g, &s.artist, 92.0, y + 17.0, 498.0 - tw, Font::FMed, 15.0, t);
            }
            if rh > 0.0 && !g.redoing() { morse(g, &v.hist.beat, [34.0, h - rh + 2.0, 572.0, rh - 20.0], p[FPS], t) }
        }
        Solari => {
            g.rect_a(0.0, 0.0, w, h, p[BG], a);
            g.halo.set(halo);
            board(g, v, 18.0, 18.0, EH, cfg.clear, p[BG], |_| true);
            if rh > 0.0 && !g.redoing() { falls(g, cfg, &v.hist.worst, [18.0, h - rh, w - 36.0, rh - 18.0]) }
        }
    }
    g.halo.set((0, 0.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::contrast as cr;
    use crate::panel::{panel, PANEL};
    #[test]
    fn testo_leggibile_su_ogni_colore() {
        for r in (0..=255).step_by(15) { for g in (0..=255).step_by(15) { for b in (0..=255).step_by(15) {
            let c = r << 16 | g << 8 | b;
            assert!(cr(c, ink(c)) >= 4.3, "{c:06x} {}", cr(c, ink(c)));
            assert!(cr(tint(c), ink(c)) >= 4.3, "tinta di {c:06x} {}", cr(tint(c), ink(c)));
            for x in flap_tones(c) { assert!(cr(x, ink(c)) >= 4.3 && x != c, "paletta di {c:06x}: {x:06x} {}", cr(x, ink(c))) }
            for clear in [0, 45, 50, 90] { let (t, (h, _)) = face(c, clear); assert!(cr(t, h) >= 4.3, "alone di {c:06x} al {clear}%: {}", cr(t, h)) }
            // Solari: palette di quel colore, cifre di quel colore, sfondo di quel colore.
            for (p, solid) in [([c; 9], true), ([c, c, c, c, 0x0b0b0c, c, c, c, c], false), ([0xffd23f, 0xffffff, 0x111111, 0x7aa2ff, c, 0xffd23f, 0xc4a1ff, 0x6fd08c, 0xff9db0], false)] {
                // Il titolo: parte suonata e parte che manca si leggono entrambe.
                for l in played(&p, solid, 0, p[BG]) { for x in l.tones { assert!(cr(x, l.ink) >= 2.9, "titolo {c:06x} {solid}: {x:06x} {:06x} {}", l.ink, cr(x, l.ink)) } }
                for i in [FPS, CPU, NET, CLOCK] { for clear in [0, 60] {
                let l = solari(&p, solid, i, clear, p[BG]);
                if clear == 0 { for x in l.tones { assert!(cr(x, l.ink) >= 4.3, "solari {c:06x} {solid} {i}: {x:06x} {:06x} {}", l.ink, cr(x, l.ink)) } }
                else { assert!(cr(l.ink, l.halo.0) >= 4.3, "alone solari {c:06x} {solid} {i}") }
            } } }
        } } }
    }
    /// Rifare le sole palette in movimento dà gli stessi pixel di un disegno completo, a ogni scala e punto dell'animazione.
    #[test]
    fn animazione_ridisegna_solo_le_palette() {
        let res = crate::gfx::Res::new().unwrap();
        let (mut a, mut b) = (crate::gfx::Gfx::new(&res).unwrap(), crate::gfx::Gfx::new(&res).unwrap());
        let (hist, s, old, mut d) = (crate::demo::history(1), crate::demo::session(), crate::demo::data(-1), crate::demo::data(0));
        d.old = Time { wHour: 20, wMinute: 59, wSecond: 59, ..d.time };
        let ui = Ui::default();
        for theme in THEMES { for clear in [0, 60] { for scale in [0.7, 1.0, 1.25] { for what in 0..4 {
            let ui = Ui { page: if what == 3 { Page::Saver } else { Page::Main }, ..ui.clone() };
            let cfg = Config { theme, clear, ..Default::default() };
            let (w, h) = match what { 0 => compact_size(&a, &cfg, &d), 1 => expanded_size(&cfg, &d), _ => PANEL };
            let size = ((w * scale) as i32, (h * scale) as i32);
            let draw = |g: &Gfx, flip: f32| {
                let d = Data { flip, ..d.clone() };
                let v = View { cfg: &cfg, d: &d, old: &old, hist: &hist, ses: Some(&s), live: true, log: std::slice::from_ref(&s), note: None, busy_keys: &[], capture: None, auto: false, hover: None, focus: None, ui: &ui };
                match what { 0 => compact(g, &cfg, &d, &old), 1 => expanded(g, &v), _ => { panel(g, &v, w, h); } }
            };
            a.begin(size.0, size.1, scale).unwrap(); draw(&a, 1.0); a.end().unwrap();
            let first = a.pixels().to_vec();
            for flip in [0.6, 0.2, 0.0] {
                let parts = a.redo(|| draw(&a, flip));
                assert!(!parts.is_empty() && parts.iter().all(|r| r[2] > 0 && r[3] > 0 && r[0] + r[2] <= size.0 && r[1] + r[3] <= size.1), "{parts:?} {size:?}");
                b.begin(size.0, size.1, scale).unwrap(); draw(&b, flip); b.end().unwrap();
                assert!(a.like(&b), "{theme:?} {clear} {scale} {what} {flip}");
            }
            assert!(first != a.pixels());
        } } } }
    }
    /// L'avviso compare anche se il suo dato è nascosto, e sparisce senza lasciare traccia.
    #[test]
    fn avviso_nella_compatta() {
        let cfg = Config { show: std::array::from_fn(|i| i == 0 || i == PING), ..Default::default() };
        let d = Data { fps: Some(90.0), vram: Some(11.7), loss: Some(6.0), ..Default::default() };
        let ids = |alert| items(&cfg, &Data { alert, ..d.clone() }).iter().map(|i| (i.id, i.val.clone(), i.alert)).collect::<Vec<_>>();
        assert_eq!(ids(None), [(0, "90".to_string(), false)]);
        assert_eq!(ids(Some(2)), [(0, "90".to_string(), false), (3, "11.7".to_string(), true)]);
        assert_eq!(ids(Some(5))[1], (PING, "6%".to_string(), true));
        assert_eq!(ids(Some(4)), [(0, "90".to_string(), true)]);
        assert!(compact_key(&cfg, &d) != compact_key(&cfg, &Data { alert: Some(4), ..d.clone() }));
    }
    /// Le frequenze stanno accanto al loro componente, con l'unità; nel tabellone una voce che non ci sta si toglie intera.
    #[test]
    fn frequenze() {
        let cfg = Config { show: [true; METRICS], ..Default::default() };
        let d = Data { ping: Some(20.0), ..crate::demo::data(0) };
        let all = items(&cfg, &d);
        assert_eq!(all.iter().map(|i| i.id).collect::<Vec<_>>(), [0, 1, 2, 10, 3, 4, 5, 11, 6, 12, 7, 9, 8]);
        assert_eq!(all.iter().filter(|i| i.id >= CLOCKS).map(|i| format!("{} {} {}", i.label, i.val, i.mm)).collect::<Vec<_>>(), [format!("GPU {:.0} MHz", d.gpu_mhz.unwrap()), "CPU 4.85 GHz".into(), "RAM 6000 MHz".into()]);
        let hot = Data { gpu_t: Some(101.0), gpu_w: Some(1000.0), vram: Some(23.0), ..d };
        let gpu = lines(&cfg, &hot).remove(1).3;
        assert!(gpu.ends_with("MHZ") && gpu.chars().count() <= BOARD[2], "{gpu}");
    }
    /// La musica si vede se la si vuole e se non è in pausa da un pezzo; quando manca la HUD è quella di sempre. Un titolo lungo non passa lo spazio che ha.
    #[test]
    fn musica_nella_hud() {
        let g = Gfx::new(&crate::gfx::Res::new().unwrap()).unwrap();
        let d = crate::demo::data(0);
        let quiet = Data { song: d.song.clone().map(|s| Song { quiet: true, ..s }), ..d.clone() };
        let long = Data { song: d.song.clone().map(|s| Song { title: "Un titolo lunghissimo ".repeat(6), artist: "Nomi e cognomi di tutta l'orchestra ".repeat(4), ..s }), ..d.clone() };
        for theme in THEMES { for row in [false, true] {
            let cfg = Config { theme, row, ..Default::default() };
            let mut off = cfg.clone();
            off.show[MUSIC] = false;
            let size = |cfg: &Config, d: &Data| (compact_size(&g, cfg, d), expanded_size(cfg, d));
            let none = Data { song: None, ..d.clone() };
            assert!(size(&cfg, &d) != size(&off, &d) && size(&off, &d) == size(&cfg, &none) && size(&cfg, &quiet) == size(&cfg, &none), "{theme:?}");
            // La musica sta sempre prima dell'orologio, che chiude la fila.
            let it = items(&cfg, &d);
            let q = queue(&it, true);
            assert!(q[q.len() - 2].is_none() && q[q.len() - 1].is_some_and(|i| i.comp == CLOCK) && queue(&it[..2], true)[2].is_none() && queue(&it, false).len() == it.len());
            assert!(compact_key(&cfg, &d) != compact_key(&cfg, &none) && compact_key(&off, &d) == compact_key(&cfg, &none));
            assert!(size(&cfg, &long).0.0 <= size(&cfg, &none).0.0.max(row_w(WIDE, FH)) + 300.0, "{theme:?}");
        } }
        for w in [60.0, 150.0, 400.0] { for s in ["Breve", "Un titolo lunghissimo che non finisce mai, proprio mai", "とても長い曲のタイトルがここに入ります"] { assert!(brief(&g, s, 0.0, 0.0, w, Font::Bold, 18.0, 0) <= w + 1.0, "{s} in {w}") } }
    }
    #[test]
    fn timer_al_posto_dell_ora() {
        let d = |n| Data { digits: Some([n, n]), ..Default::default() };
        assert_eq!((clock_text(&d([0, 0, 1, 9, 5, 9]), false)[0].as_str(), clock_text(&d([0, 1, 0, 5, 0, 9]), false)[0].as_str(), clock_text(&d([0, 0, 1, 9, 5, 9]), true)[0].as_str()), ("19:59", "01:05", "00:19:59"));
    }
    #[test]
    fn durate() { assert_eq!((dur(45), dur(720), dur(6480)), ("45 s".into(), "12 min".into(), "1 h 48 min".into())) }
}
