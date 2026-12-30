//! Impostazioni salvate in %APPDATA%\HUD\hud.ini (testo semplice, chiave=valore).
use std::{fs, io::Write, path::PathBuf};

pub const FPS: usize = 0;
pub const GPU: usize = 1;
pub const CPU: usize = 2;
pub const RAM: usize = 3;
pub const BG: usize = 4;
pub const WATT: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme { Blocchi = 0, Capsula = 1 }

/// Colori di un tema: FPS, GPU, CPU, RAM, sfondo, watt.
pub type Palette = [u32; 6];

pub const PRESETS: [[(&str, Palette); 5]; 2] = [
    [
        ("Original", [0xffffff, 0x7aa2ff, 0xff8052, 0xffd23f, 0x111111, 0x6fd08c]),
        ("Sunset", [0xffe9c4, 0xff9db0, 0xff8052, 0xffc766, 0x2a1420, 0xc79bf2]),
        ("Ice", [0xffffff, 0xa8e6ff, 0x8fb0ff, 0xcfc4ff, 0x101a2b, 0x9ff0d8]),
        ("Night", [0x24272e, 0x2b4a94, 0x8f3d22, 0x6e5510, 0x0c0d10, 0x2c6146]),
        ("Grays", [0xffffff, 0xd2d2d2, 0xababab, 0xe6e6e6, 0x111111, 0x8c8c8c]),
    ],
    [
        ("Aqua", [0x7fe0d0, 0x7fe0d0, 0x7fe0d0, 0x7fe0d0, 0x101517, 0x7fe0d0]),
        ("Amber", [0xffb86b, 0xffb86b, 0xffb86b, 0xffb86b, 0x17130e, 0xffb86b]),
        ("Pink", [0xff9db0, 0xff9db0, 0xff9db0, 0xff9db0, 0x1a1215, 0xff9db0]),
        ("Mixed", [0xffffff, 0x7aa2ff, 0xff8052, 0xffd23f, 0x121316, 0x6fd08c]),
        ("White", [0xffffff, 0xffffff, 0xffffff, 0xffffff, 0x111111, 0xffffff]),
    ],
];

/// Valori mostrabili, in ordine: FPS, temperatura e uso GPU, memoria video, temperatura e uso CPU, RAM, watt, orologio.
const METRIC_KEYS: [&str; 9] = ["fps", "gpu_temp", "gpu_uso", "vram", "cpu_temp", "cpu_uso", "ram", "watt", "orologio"];
/// Posizione dell'orologio in `Config::show`.
pub const TIME: usize = 8;
const COLOR_KEYS: [&str; 6] = ["fps", "gpu", "cpu", "ram", "sfondo", "watt"];

/// Punti predefiniti: angoli e metà dei lati.
pub const POINTS: [[f32; 2]; 8] = [[0.0, 0.0], [50.0, 0.0], [100.0, 0.0], [0.0, 50.0], [100.0, 50.0], [0.0, 100.0], [50.0, 100.0], [100.0, 100.0]];
/// Cursori del pannello: minimo, massimo, passo.
pub const SLIDERS: [(u32, u32, u32); 3] = [(50, 250, 5), (0, 90, 5), (0, TIMES.len() as u32 - 1, 1)];
/// Tempi della media, in secondi: 1 = valore istantaneo. Il cursore sceglie la posizione nella lista.
pub const TIMES: [u32; 10] = [1, 2, 3, 5, 10, 15, 20, 30, 45, 60];

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    /// Indice in `lang::LANGS`.
    pub lang: usize,
    pub theme: Theme,
    pub colors: [Palette; 2],
    pub show: [bool; 9],
    /// Posizione in percentuale dello spazio libero: 0,0 = in alto a sinistra, 100,100 = in basso a destra.
    pub pos: [f32; 2],
    /// Tema Blocchi: tessere affiancate invece che in colonna.
    pub row: bool,
    pub scale: u32,
    /// Trasparenza dello sfondo in percentuale; i numeri restano pieni.
    pub clear: u32,
    /// Tempo della media (indice in `TIMES`) e minimo/massimo in piccolo.
    pub avg: u32,
    pub minmax: bool,
    pub only_game: bool,
    /// Tasti funzione (con Ctrl+Maiusc): tema, espandi, mostra, pannello.
    pub keys: [Key; 4],
}

impl Default for Config {
    fn default() -> Self {
        Config {
            lang: 0,
            theme: Theme::Blocchi,
            colors: [PRESETS[0][0].1, PRESETS[1][0].1],
            show: [true, true, false, false, true, false, true, false, true],
            pos: [100.0, 0.0],
            row: false,
            scale: 100,
            clear: 0,
            avg: 4,
            minmax: true,
            only_game: false,
            keys: KEYS,
        }
    }
}

pub fn dir() -> PathBuf {
    let d = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("HUD");
    let _ = fs::create_dir_all(&d);
    d
}

/// Scorciatoia: modificatori e codice del tasto, come li vuole Windows.
pub type Key = (u32, u32);
pub const ALT: u32 = 1;
pub const CTRL: u32 = 2;
pub const SHIFT: u32 = 4;
/// Ctrl+Alt con lettere che sulla tastiera italiana non scrivono nulla: T tema, G grande, H nascondi, P pannello.
pub const KEYS: [Key; 4] = [(CTRL | ALT, 0x54), (CTRL | ALT, 0x47), (CTRL | ALT, 0x48), (CTRL | ALT, 0x50)];
/// Servono Alt oppure Ctrl+Maiusc, così non si rubano tasti comuni come Ctrl+C; esclusi quelli riservati a Windows.
pub fn valid_key((m, k): Key) -> bool {
    m < 8 && (m & ALT != 0 || m == CTRL | SHIFT) && (0x20..0xFF).contains(&k) && !matches!(k, 0x5B | 0x5C | 0xA0..=0xA5) && !(m & ALT != 0 && matches!(k, 0x20 | 0x2E | 0x73))
}
/// Tasti premuti -> scorciatoia: se manca qualcosa a lettere, cifre e F1-F24 si aggiunge Ctrl+Alt, così basta premere la lettera.
pub fn complete_key((m, k): Key) -> Option<Key> {
    let plain = matches!(k, 0x30..=0x39 | 0x41..=0x5A | 0x70..=0x87);
    [(m, k), (m | CTRL | ALT, k)].into_iter().take(if plain { 2 } else { 1 }).find(|x| valid_key(*x))
}
pub fn key_name((m, k): Key) -> String {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let key = match k {
        0x30..=0x39 | 0x41..=0x5A => (k as u8 as char).to_string(),
        0x70..=0x87 => format!("F{}", k - 0x6F),
        _ => unsafe {
            let (sc, mut b) = (MapVirtualKeyW(k, MAPVK_VK_TO_VSC_EX), [0u16; 32]);
            let n = GetKeyNameTextW(((sc & 0xFF) << 16 | (sc >> 8 & 1) << 24 | ((0x21..=0x2E).contains(&k) as u32) << 24) as i32, &mut b);
            if n > 0 { String::from_utf16_lossy(&b[..n as usize]) } else { format!("#{k}") }
        },
    };
    [(CTRL, "Ctrl"), (ALT, "Alt"), (SHIFT, crate::lang::tr(crate::lang::K::Shift))].iter().filter(|x| m & x.0 != 0).map(|x| x.1.to_string()).chain([key]).collect::<Vec<_>>().join("+")
}

/// Scrive accanto e poi sostituisce: se il PC si spegne a metà resta il file precedente, intero.
fn replace(path: &std::path::Path, text: &str) {
    let tmp = path.with_extension("nuovo");
    let write = || -> std::io::Result<()> { let mut f = fs::File::create(&tmp)?; f.write_all(text.as_bytes())?; f.sync_all() };
    if write().and_then(|_| fs::rename(&tmp, path)).is_err() { let _ = fs::write(path, text); }
}

impl Config {
    pub fn palette(&self) -> &Palette { &self.colors[self.theme as usize] }
    pub fn slider(&self, i: usize) -> u32 { [self.scale, self.clear, self.avg][i] }
    pub fn secs(&self) -> u32 { TIMES[self.avg as usize] }
    /// Su un solo secondo minimo e massimo coincidono col valore: non si mostrano.
    pub fn show_mm(&self) -> bool { self.minmax && self.secs() > 1 }
    pub fn set_slider(&mut self, i: usize, v: u32) {
        let v = v.clamp(SLIDERS[i].0, SLIDERS[i].1);
        *[&mut self.scale, &mut self.clear, &mut self.avg][i] = v;
    }

    pub fn parse(s: &str) -> Config {
        let mut c = Config::default();
        for l in s.trim_start_matches('\u{feff}').lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "lingua" => c.lang = crate::lang::find(v).unwrap_or(0),
                "tema" => c.theme = if v == "capsula" { Theme::Capsula } else { Theme::Blocchi },
                "posizione" => match v.split_once(',') {
                    Some((x, y)) => if let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>()) {
                        if x.is_finite() && y.is_finite() { c.pos = [x.clamp(-50.0, 150.0), y.clamp(-50.0, 150.0)] }
                    },
                    // Prima versione: un numero da 0 a 5, con le tessere affiancate al centro.
                    None => if let Some(i) = v.parse::<usize>().ok().filter(|x| *x < 6) { c.pos = POINTS[[0, 1, 2, 5, 6, 7][i]]; c.row = i % 3 == 1 }
                },
                "riga" => c.row = v == "1",
                "dimensione" => if let Ok(x) = v.parse() { c.set_slider(0, x) },
                "trasparenza" => if let Ok(x) = v.parse() { c.set_slider(1, x) },
                "media" => if let Ok(x) = v.parse::<u32>() { c.avg = (0..TIMES.len()).min_by_key(|i| TIMES[*i].abs_diff(x)).unwrap_or(0) as u32 },
                "min_max" => c.minmax = v == "1",
                "solo_in_gioco" => c.only_game = v == "1",
                // Formato: modificatori:tasto (codici di Windows).
                "scorciatoie" => for (i, p) in v.split(',').take(4).enumerate() {
                    if let Some((m, k)) = p.split_once(':') { if let (Ok(m), Ok(k)) = (m.trim().parse(), k.trim().parse()) { if valid_key((m, k)) { c.keys[i] = (m, k) } } }
                },
                // Prime versioni: tasti funzione con Ctrl+Maiusc. Se erano quelli di partenza si passa ai nuovi.
                "tasti" if v != "F9,F10,F11,F12" => for (i, p) in v.split(',').take(4).enumerate() {
                    if let Some(n) = p.trim().trim_start_matches(['F', 'f']).parse::<u32>().ok().filter(|n| (1..=24).contains(n)) { c.keys[i] = (CTRL | SHIFT, 0x6F + n) }
                },
                _ => {
                    if let Some(i) = k.strip_prefix("mostra_").and_then(|k| METRIC_KEYS.iter().position(|m| *m == k)) { c.show[i] = v == "1" }
                    for (t, pre) in ["blocchi_", "capsula_"].iter().enumerate() {
                        let Some(i) = k.strip_prefix(pre).and_then(|k| COLOR_KEYS.iter().position(|m| *m == k)) else { continue };
                        let h = v.trim_start_matches('#');
                        if h.len() == 6 { if let Ok(x) = u32::from_str_radix(h, 16) { c.colors[t][i] = x } }
                    }
                }
            }
        }
        // File salvato prima che i watt avessero un colore: si prende quello della combinazione in uso.
        for (t, pre) in ["blocchi_watt", "capsula_watt"].iter().enumerate() {
            if s.contains(pre) { continue }
            if let Some(p) = PRESETS[t].iter().find(|p| p.1[..WATT] == c.colors[t][..WATT]) { c.colors[t] = p.1 }
        }
        c
    }

    pub fn render(&self) -> String {
        let mut s = format!("lingua={}\ntema={}\nposizione={:.2},{:.2}\nriga={}\ndimensione={}\ntrasparenza={}\nmedia={}\nmin_max={}\nsolo_in_gioco={}\nscorciatoie={}\n",
            crate::lang::LANGS[self.lang].0, if self.theme == Theme::Capsula { "capsula" } else { "blocchi" }, self.pos[0], self.pos[1], self.row as u8, self.scale, self.clear, self.secs(), self.minmax as u8, self.only_game as u8,
            self.keys.map(|k| format!("{}:{}", k.0, k.1)).join(","));
        for (i, k) in METRIC_KEYS.iter().enumerate() { s += &format!("mostra_{k}={}\n", self.show[i] as u8) }
        for (t, pre) in ["blocchi", "capsula"].iter().enumerate() {
            for (i, k) in COLOR_KEYS.iter().enumerate() { s += &format!("{pre}_{k}=#{:06x}\n", self.colors[t][i]) }
        }
        s
    }

    pub fn load() -> Config { fs::read_to_string(dir().join("hud.ini")).map(|s| Config::parse(&s)).unwrap_or_default() }
    pub fn save(&self) { replace(&dir().join("hud.ini"), &self.render()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scorciatoie() {
        assert_eq!(KEYS.map(key_name), ["Ctrl+Alt+T", "Ctrl+Alt+G", "Ctrl+Alt+H", "Ctrl+Alt+P"]);
        assert!(KEYS.iter().all(|k| valid_key(*k)));
        // Ctrl+C, Maiusc+A, Alt+F4, solo Alt, Ctrl+Alt+Canc.
        assert_eq!((complete_key((0, 0x4A)), complete_key((CTRL, 0x4A)), complete_key((ALT, 0x4A))), (Some((CTRL | ALT, 0x4A)), Some((CTRL | ALT, 0x4A)), Some((ALT, 0x4A))));
        assert_eq!((complete_key((0, 0x0D)), complete_key((CTRL | ALT, 0x11)), complete_key((0, 0x20))), (None, None, None));
        for k in [(CTRL, 0x43), (SHIFT, 0x41), (ALT, 0x73), (ALT, 0x12), (CTRL | ALT, 0x2E)] { assert!(!valid_key(k)) }
        assert_eq!(Config::parse("tasti=F9,F10,F11,F12\n").keys, KEYS);
        assert_eq!(Config::parse("tasti=F1,F2,F3,F4\n").keys[0], (CTRL | SHIFT, 0x70));
    }
    #[test]
    fn salvataggio_sostituisce_il_file() {
        let d = std::env::temp_dir().join(format!("hud-prova-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let p = d.join("hud.ini");
        for t in ["media=30\n", "media=5\n"] { replace(&p, t); assert_eq!(fs::read_to_string(&p).unwrap(), t) }
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        fs::remove_dir_all(&d).unwrap();
    }
    /// Il file della prima versione si legge ancora.
    #[test]
    fn vecchia_posizione() {
        let c = Config::parse("posizione=2\ndimensione=100\n");
        assert_eq!((c.pos, c.row, c.scale, c.clear), ([100.0, 0.0], false, 100, 0));
        assert_eq!((Config::parse("tema=blocchi\n").lang, Config::parse("lingua=it\n").lang), (0, 1));
        let c = Config::parse("posizione=4\n");
        assert_eq!((c.pos, c.row), ([50.0, 100.0], true));
    }
    #[test]
    fn watt_da_file_senza_colore() {
        let hex = |p: &Palette| COLOR_KEYS[..WATT].iter().zip(p).map(|(k, c)| format!("blocchi_{k}=#{c:06x}\n")).collect::<String>();
        for (_, p) in &PRESETS[0] { assert_eq!(Config::parse(&hex(p)).colors[0], *p) }
    }
    #[test]
    fn andata_e_ritorno() {
        let mut c = Config::default();
        c.lang = 11; c.theme = Theme::Capsula; c.colors[1][2] = 0x0a0b0c; c.colors[0][WATT] = 0x123456; c.show[7] = true; c.pos = [37.25, 101.5]; c.row = true; c.scale = 130; c.clear = 45; c.avg = 7; c.minmax = false; c.only_game = true; c.keys = [(3, 74), (6, 0x70), (1, 0xDC), (7, 48)];
        assert_eq!(Config::parse(&c.render()), c);
    }
    #[test]
    fn file_rovinato_non_blocca() {
        let c = Config::parse("tema=boh\nposizione=99\nposizione=NaN,3\nposizione=1,\ndimensione=9999\ntrasparenza=-4\nmedia=9999\nblocchi_gpu=#zz\nblocchi_cpu=#ééé\ntasti=F99,x\n===\n");
        assert_eq!(c.pos, [100.0, 0.0]); assert_eq!((c.scale, c.clear, c.secs()), (250, 0, 60)); assert_eq!(c.colors, Config::default().colors); assert_eq!(c.keys, KEYS);
    }
}
