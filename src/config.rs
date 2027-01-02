//! Impostazioni salvate in `hud.ini` (testo semplice, chiave=valore): in Windows sta in %APPDATA%\HUD, in Linux in ~/.config/hud.
use std::{fs, io::Write, path::PathBuf};

pub const FPS: usize = 0;
pub const GPU: usize = 1;
pub const CPU: usize = 2;
pub const RAM: usize = 3;
pub const BG: usize = 4;
pub const WATT: usize = 5;
pub const NET: usize = 6;
pub const CLOCK: usize = 7;
pub const SONG: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme { Blocchi = 0, Capsula = 1, Solari = 2 }
pub const THEMES: [Theme; 3] = [Theme::Blocchi, Theme::Capsula, Theme::Solari];
const THEME_KEYS: [&str; 3] = ["blocchi", "capsula", "solari"];

/// Colori di un tema: FPS, GPU, CPU, RAM, sfondo, watt, ping, orologio, musica. In Solari sono i colori delle cifre, oppure delle palette se `solid`.
pub type Palette = [u32; 9];

pub const PRESETS: [[(&str, Palette); 5]; 3] = [
    [
        ("Original", [0xffffff, 0x7aa2ff, 0xff8052, 0xffd23f, 0x111111, 0x6fd08c, 0xc4a1ff, 0x6fd08c, 0xff9db0]),
        ("Sunset", [0xffe9c4, 0xff9db0, 0xff8052, 0xffc766, 0x2a1420, 0xc79bf2, 0x9db4ff, 0xc79bf2, 0xffc4d0]),
        ("Ice", [0xffffff, 0xa8e6ff, 0x8fb0ff, 0xcfc4ff, 0x101a2b, 0x9ff0d8, 0xc2f5b8, 0x9ff0d8, 0xf3c9ea]),
        ("Night", [0x24272e, 0x2b4a94, 0x8f3d22, 0x6e5510, 0x0c0d10, 0x2c6146, 0x5a3a80, 0x2c6146, 0x8a2f4d]),
        ("Grays", [0xffffff, 0xd2d2d2, 0xababab, 0xe6e6e6, 0x111111, 0x8c8c8c, 0xc0c0c0, 0x8c8c8c, 0x9c9c9c]),
    ],
    [
        ("Aqua", [0x7fe0d0, 0x7fe0d0, 0x7fe0d0, 0x7fe0d0, 0x101517, 0x7fe0d0, 0x7fe0d0, 0xffffff, 0x7fe0d0]),
        ("Amber", [0xffb86b, 0xffb86b, 0xffb86b, 0xffb86b, 0x17130e, 0xffb86b, 0xffb86b, 0xffffff, 0xffb86b]),
        ("Pink", [0xff9db0, 0xff9db0, 0xff9db0, 0xff9db0, 0x1a1215, 0xff9db0, 0xff9db0, 0xffffff, 0xff9db0]),
        ("Mixed", [0xffffff, 0x7aa2ff, 0xff8052, 0xffd23f, 0x121316, 0x6fd08c, 0xc4a1ff, 0xffffff, 0xff9db0]),
        ("White", [0xffffff, 0xffffff, 0xffffff, 0xffffff, 0x111111, 0xffffff, 0xffffff, 0xffffff, 0xffffff]),
    ],
    [
        ("Station", [0xffd23f, 0xf6f3ea, 0xf6f3ea, 0xf6f3ea, 0x0b0b0c, 0xffd23f, 0xf6f3ea, 0xffd23f, 0xffd23f]),
        ("Airport", [0xffc91f, 0xffc91f, 0xffc91f, 0xffc91f, 0x0d0d0d, 0xffc91f, 0xffc91f, 0xffc91f, 0xffc91f]),
        ("Platform", [0xffffff, 0xffffff, 0xffffff, 0xffffff, 0x0a2a6b, 0xffffff, 0xffffff, 0xffffff, 0xffffff]),
        ("Ivory", [0x16140f, 0x16140f, 0x16140f, 0x16140f, 0xd8ceb4, 0x16140f, 0x16140f, 0x16140f, 0x16140f]),
        ("Orange", [0xffffff, 0xffffff, 0xffffff, 0xffffff, 0xe2511c, 0xffffff, 0xffffff, 0xffffff, 0xffffff]),
    ],
];

/// Tavolozza da cui si scelgono i colori: otto tinte in cinque toni, dal chiaro (testi, cifre) allo scuro (sfondi). Sono quelle delle combinazioni pronte, più i toni che mancavano.
pub const SWATCHES: [u32; 40] = [
    0xffffff, 0xa8e6ff, 0x9ff0d8, 0xc2f5b8, 0xffe9c4, 0xffb86b, 0xffc4d0, 0xcfc4ff,
    0xd2d2d2, 0x7aa2ff, 0x7fe0d0, 0x6fd08c, 0xffd23f, 0xff8052, 0xff9db0, 0xc4a1ff,
    0x8c8c8c, 0x3f6fe0, 0x2fa898, 0x3f9e60, 0xdba51e, 0xe2511c, 0xdc4a72, 0x8a5ad6,
    0x24272e, 0x2b4a94, 0x1f6660, 0x2c6146, 0x6e5510, 0x8f3d22, 0x8a2f4d, 0x5a3a80,
    0x111111, 0x101a2b, 0x0e2426, 0x0f2118, 0x211a08, 0x24120b, 0x2a1420, 0x1c1330,
];

/// Valori mostrabili, in ordine: FPS, temperatura e uso GPU, memoria video, temperatura e uso CPU, RAM, watt, orologio, ping, frequenze di GPU, CPU e RAM, musica.
const METRIC_KEYS: [&str; METRICS] = ["fps", "gpu_temp", "gpu_uso", "vram", "cpu_temp", "cpu_uso", "ram", "watt", "orologio", "ping", "gpu_mhz", "cpu_ghz", "ram_mhz", "musica"];
pub const METRICS: usize = 14;
/// Posizione dell'orologio in `Config::show`.
pub const TIME: usize = 8;
/// Posizione del ping: compare solo quando c'è un server a cui misurarlo.
pub const PING: usize = 9;
/// Da qui le frequenze: GPU, CPU, RAM.
pub const CLOCKS: usize = 10;
/// Posizione della musica: compare solo con Spotify aperto, nella HUD e nel pannello.
pub const MUSIC: usize = 13;
/// Avvisi, in ordine: temperatura GPU e CPU, memoria video, RAM, scatti, pacchetti persi. Per ciascuno tre soglie tra cui scegliere.
/// L'uso della GPU non c'è apposta: al 98% sta solo lavorando bene.
pub const ALERTS: [([u32; 3], &str); 6] = [([80, 85, 90], "°"), ([80, 85, 88], "°"), ([90, 95, 98], "%"), ([90, 95, 98], "%"), ([33, 50, 66], "%"), ([1, 2, 5], "%")];
const ALERT_KEYS: [&str; 6] = ["gpu_temp", "cpu_temp", "vram", "ram", "scatti", "pacchetti"];
const SOUND_KEYS: [&str; 3] = ["minuto", "secondo", "timer"];
const COLOR_KEYS: [&str; 9] = ["fps", "gpu", "cpu", "ram", "sfondo", "watt", "ping", "orologio", "musica"];

/// Punti predefiniti: angoli e metà dei lati.
pub const POINTS: [[f32; 2]; 8] = [[0.0, 0.0], [50.0, 0.0], [100.0, 0.0], [0.0, 50.0], [100.0, 50.0], [0.0, 100.0], [50.0, 100.0], [100.0, 100.0]];
/// Cursori del pannello: minimo, massimo, passo.
pub const SLIDERS: [(u32, u32, u32); 4] = [(50, 250, 5), (0, 90, 5), (0, TIMES.len() as u32 - 1, 1), (0, 100, 5)];
/// Tempi della media, in secondi: 1 = valore istantaneo. Il cursore sceglie la posizione nella lista.
pub const TIMES: [u32; 10] = [1, 2, 3, 5, 10, 15, 20, 30, 45, 60];

/// Salvaschermo: quando parte e quando poi si spegne lo schermo, con le scritte usate nel file.
pub const STARTS: [&str; 4] = ["mai", "prima", "5", "15"];
pub const STOPS: [&str; 3] = ["30", "60", "mai"];
/// Cosa c'è nel salvaschermo oltre all'orologio, in ordine: GPU, CPU, RAM, watt, memoria video, musica.
pub const VALUES: usize = 6;
/// Posizione della musica in `Saver::values`.
pub const TUNE: usize = 5;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Saver {
    pub start: u8, pub stop: u8,
    /// Uno dei sei stili (due per tema); `None` = quello del tema in uso.
    pub style: Option<u8>,
    pub values: [bool; VALUES],
    /// Data, secondi, ticchettio.
    pub clock: [bool; 3],
    /// Piena, media, notte.
    pub light: u8,
    /// Fascia dell'orologio nello stile Colonne; `None` = il colore del ping, l'unico che lì non serve già a un dato.
    pub color: Option<u32>,
}
impl Default for Saver { fn default() -> Saver { Saver { start: 1, stop: 1, style: None, values: [true, true, true, true, false, true], clock: [true, true, false], light: 0, color: None } } }

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    /// Indice in `lang::LANGS`.
    pub lang: usize,
    pub theme: Theme,
    pub colors: [Palette; 3],
    /// Colori ricavati dal gioco in corso, uno schema per tema. Non si salvano.
    pub game: Option<[Palette; 3]>,
    /// Usa i colori del gioco quando si riesce a ricavarli.
    pub game_colors: bool,
    /// Tema Solari: palette colorate con cifre nere o bianche, invece di cifre colorate su palette dello sfondo.
    pub solid: bool,
    /// Ritmo dei fotogrammi nella vista espansa.
    pub rhythm: bool,
    pub show: [bool; METRICS],
    /// Posizione in percentuale dello spazio libero: 0,0 = in alto a sinistra, 100,100 = in basso a destra.
    pub pos: [f32; 2],
    /// Schermo scelto trascinando lì la HUD (un punto al suo interno); `None` = quello del gioco.
    pub screen: Option<[i32; 2]>,
    /// Tema Blocchi: tessere affiancate invece che in colonna.
    pub row: bool,
    pub scale: u32,
    /// Trasparenza dello sfondo in percentuale; i numeri restano pieni.
    pub clear: u32,
    /// Tempo della media (indice in `TIMES`) e minimo/massimo in piccolo.
    pub avg: u32,
    pub minmax: bool,
    pub only_game: bool,
    /// Scorciatoie: tema, espandi, mostra, pannello; poi la musica: pausa, precedente, successivo.
    pub keys: [Key; 7],
    /// Cartolina quando si chiude il gioco.
    pub card: bool,
    /// Suono delle palette: al minuto con la HUD, al secondo con il pannello, alla fine di timer e sveglia.
    pub sound: [bool; 3],
    /// Altoparlante accanto all'orologio: spento tace il ticchettio, non timer e sveglia.
    pub ticking: bool,
    pub volume: u32,
    /// Avvisi: tutti insieme, poi uno per uno (attivo, soglia scelta).
    pub alerts: bool,
    pub alert: [(bool, u8); 6],
    /// Timer in secondi, sveglia in minuti dalla mezzanotte.
    pub timer: u32,
    pub alarm: u32,
    pub alarm_on: bool,
    pub saver: Saver,
    /// Cerca nuove versioni; ultima volta (giorni dal 1970) e versione da non proporre più.
    pub updates: bool,
    pub checked: u32,
    pub skip: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            lang: 0,
            theme: Theme::Blocchi,
            colors: [PRESETS[0][0].1, PRESETS[1][0].1, PRESETS[2][0].1],
            game: None,
            game_colors: true,
            solid: false,
            rhythm: true,
            show: [true, true, false, false, true, false, true, false, true, true, false, false, false, true],
            pos: [100.0, 0.0],
            screen: None,
            row: false,
            scale: 100,
            clear: 0,
            avg: 4,
            minmax: true,
            only_game: false,
            keys: KEYS,
            card: true,
            sound: [true; 3],
            ticking: true,
            volume: 100,
            alerts: false,
            alert: [(true, 1), (true, 1), (true, 1), (false, 1), (true, 1), (true, 1)],
            timer: 1200,
            alarm: 1350,
            alarm_on: false,
            saver: Saver::default(),
            updates: true,
            checked: 0,
            skip: String::new(),
        }
    }
}

pub fn dir() -> PathBuf {
    let d = crate::sys::home();
    let _ = fs::create_dir_all(&d);
    d
}

/// Scorciatoia: modificatori e codice del tasto, come li vuole Windows.
pub type Key = (u32, u32);
pub const ALT: u32 = 1;
pub const CTRL: u32 = 2;
pub const SHIFT: u32 = 4;
/// Il tasto che annulla.
pub const ESC: u32 = 0x1B;
/// Ctrl+Alt con lettere che sulla tastiera italiana non scrivono nulla: T tema, G grande, H nascondi, P pannello.
/// Su Linux Ctrl+Alt+T apre quasi ovunque il terminale: per il tema si usa la Y, lì accanto.
/// Poi M, virgola e punto, vicini sulla tastiera: pausa, brano precedente, brano successivo. Si occupano solo mentre c'è musica.
pub const KEYS: [Key; 7] = [(CTRL | ALT, if cfg!(windows) { 0x54 } else { 0x59 }), (CTRL | ALT, 0x47), (CTRL | ALT, 0x48), (CTRL | ALT, 0x50), (CTRL | ALT, 0x4D), (CTRL | ALT, 0xBC), (CTRL | ALT, 0xBE)];
/// Quante scorciatoie non riguardano la musica.
pub const PLAIN: usize = 4;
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
    let key = match k {
        0x30..=0x39 | 0x41..=0x5A => (k as u8 as char).to_string(),
        0x70..=0x87 => format!("F{}", k - 0x6F),
        _ => crate::sys::key_name(k).unwrap_or_else(|| format!("#{k}")),
    };
    [(CTRL, "Ctrl"), (ALT, "Alt"), (SHIFT, crate::lang::tr(crate::lang::K::Shift))].iter().filter(|x| m & x.0 != 0).map(|x| x.1.to_string()).chain([key]).collect::<Vec<_>>().join("+")
}

/// Scrive accanto e poi sostituisce: se il PC si spegne a metà resta il file precedente, intero.
pub fn replace(path: &std::path::Path, text: &str) {
    let tmp = path.with_extension("nuovo");
    let write = || -> std::io::Result<()> { let mut f = fs::File::create(&tmp)?; f.write_all(text.as_bytes())?; f.sync_all() };
    if write().and_then(|_| fs::rename(&tmp, path)).is_err() { let _ = fs::write(path, text); }
}

impl Config {
    /// Quale serie di colori e di combinazioni usa il tema: le palette colorate usano quella di Blocchi.
    pub fn family(&self) -> usize { if self.theme == Theme::Solari && self.solid { 0 } else { self.theme as usize } }
    pub fn palette(&self) -> &Palette {
        match &self.game { Some(g) if self.game_colors => &g[self.family()], _ => &self.colors[self.theme as usize] }
    }
    /// Copia da `o` solo l'aspetto, cioè ciò che ogni gioco ricorda per conto suo.
    pub fn look(&mut self, o: &Config) {
        (self.theme, self.colors, self.game_colors, self.solid, self.rhythm, self.show) = (o.theme, o.colors, o.game_colors, o.solid, o.rhythm, o.show);
        (self.pos, self.screen, self.row, self.scale, self.clear, self.avg, self.minmax) = (o.pos, o.screen, o.row, o.scale, o.clear, o.avg, o.minmax);
    }
    /// Suoni attivi davvero, tenuto conto dell'altoparlante.
    pub fn sounds(&self) -> [bool; 3] { let [m, s, e] = self.sound; [m && self.ticking, s && self.ticking, e] }
    /// L'orologio si sente?
    pub fn ticks(&self) -> bool { self.volume > 0 && (self.sounds()[0] || self.sounds()[1]) }
    /// L'altoparlante: riaccendendo tornano i suoni scelti, o tutti e due se non ce n'era nessuno.
    pub fn toggle_ticking(&mut self) {
        self.ticking = !self.ticks();
        if !self.ticking { return }
        if !self.sound[0] && !self.sound[1] { self.sound[0] = true; self.sound[1] = true }
        if self.volume == 0 { self.volume = 100 }
    }
    /// Un suono solo. Con l'altoparlante spento i primi due si vedono spenti: si accende soltanto quello toccato.
    pub fn toggle_sound(&mut self, i: usize) {
        if i < 2 && !self.ticking { self.sound[0] = false; self.sound[1] = false; self.ticking = true }
        self.sound[i] ^= true;
    }
    /// Stile del salvaschermo: quello scelto, o il primo del tema in uso.
    pub fn style(&self) -> usize { self.saver.style.map_or(self.theme as usize * 2, |s| s as usize) }
    pub fn slider(&self, i: usize) -> u32 { [self.scale, self.clear, self.avg, self.volume][i] }
    pub fn secs(&self) -> u32 { TIMES[self.avg as usize] }
    /// Su un solo secondo minimo e massimo coincidono col valore: non si mostrano.
    pub fn show_mm(&self) -> bool { self.minmax && self.secs() > 1 }
    pub fn set_slider(&mut self, i: usize, v: u32) {
        let v = v.clamp(SLIDERS[i].0, SLIDERS[i].1);
        *[&mut self.scale, &mut self.clear, &mut self.avg, &mut self.volume][i] = v;
    }

    pub fn parse(s: &str) -> Config {
        let mut c = Config::default();
        for l in s.trim_start_matches('\u{feff}').lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "lingua" => c.lang = crate::lang::find(v).unwrap_or(0),
                "tema" => c.theme = THEME_KEYS.iter().position(|k| *k == v).map_or(Theme::Blocchi, |i| THEMES[i]),
                "posizione" => match v.split_once(',') {
                    Some((x, y)) => if let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>()) {
                        if x.is_finite() && y.is_finite() { c.pos = [x.clamp(-50.0, 150.0), y.clamp(-50.0, 150.0)] }
                    },
                    // Prima versione: un numero da 0 a 5, con le tessere affiancate al centro.
                    None => if let Some(i) = v.parse::<usize>().ok().filter(|x| *x < 6) { c.pos = POINTS[[0, 1, 2, 5, 6, 7][i]]; c.row = i % 3 == 1 }
                },
                "schermo" => c.screen = v.split_once(',').and_then(|(x, y)| Some([x.trim().parse().ok()?, y.trim().parse().ok()?])),
                "riga" => c.row = v == "1",
                "dimensione" => if let Ok(x) = v.parse() { c.set_slider(0, x) },
                "trasparenza" => if let Ok(x) = v.parse() { c.set_slider(1, x) },
                "media" => if let Ok(x) = v.parse::<u32>() { c.avg = (0..TIMES.len()).min_by_key(|i| TIMES[*i].abs_diff(x)).unwrap_or(0) as u32 },
                "min_max" => c.minmax = v == "1",
                "solo_in_gioco" => c.only_game = v == "1",
                "colori_gioco" => c.game_colors = v == "1",
                "palette_colorate" => c.solid = v == "1",
                "ritmo" => c.rhythm = v == "1",
                "cartolina" => c.card = v == "1",
                "suono_orologio" => c.ticking = v == "1",
                "volume" => if let Ok(x) = v.parse() { c.set_slider(3, x) },
                "avvisi" => c.alerts = v == "1",
                "timer" => if let Ok(x) = v.parse::<u32>() { c.timer = x.min(5999) },
                "sveglia" => if let Some((m, on)) = v.split_once(',') { if let Ok(m) = m.trim().parse::<u32>() { c.alarm = m.min(1439); c.alarm_on = on.trim() == "1" } },
                "salvaschermo" => if let Some(i) = STARTS.iter().position(|x| *x == v) { c.saver.start = i as u8 },
                "salva_spegni" => if let Some(i) = STOPS.iter().position(|x| *x == v) { c.saver.stop = i as u8 },
                "salva_stile" => c.saver.style = v.parse().ok().filter(|x| *x < 6),
                "salva_valori" => for (x, v) in c.saver.values.iter_mut().zip(v.split(',')) { *x = v.trim() == "1" },
                "salva_orologio" => for (x, v) in c.saver.clock.iter_mut().zip(v.split(',')) { *x = v.trim() == "1" },
                "salva_luce" => if let Ok(x) = v.parse::<u8>() { c.saver.light = x.min(2) },
                "salva_colore" => c.saver.color = v.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok()),
                "aggiornamenti" => c.updates = v == "1",
                "controllo" => c.checked = v.parse().unwrap_or(0),
                "salta" => c.skip = v.chars().filter(|x| x.is_ascii_alphanumeric() || *x == '.' || *x == '-').take(24).collect(),
                // Formato: modificatori:tasto (codici di Windows).
                "scorciatoie" => for (i, p) in v.split(',').take(KEYS.len()).enumerate() {
                    if let Some((m, k)) = p.split_once(':') { if let (Ok(m), Ok(k)) = (m.trim().parse(), k.trim().parse()) { if valid_key((m, k)) { c.keys[i] = (m, k) } } }
                },
                // Prime versioni: tasti funzione con Ctrl+Maiusc. Se erano quelli di partenza si passa ai nuovi.
                "tasti" if v != "F9,F10,F11,F12" => for (i, p) in v.split(',').take(4).enumerate() {
                    if let Some(n) = p.trim().trim_start_matches(['F', 'f']).parse::<u32>().ok().filter(|n| (1..=24).contains(n)) { c.keys[i] = (CTRL | SHIFT, 0x6F + n) }
                },
                _ => {
                    if let Some(i) = k.strip_prefix("mostra_").and_then(|k| METRIC_KEYS.iter().position(|m| *m == k)) { c.show[i] = v == "1" }
                    if let Some(i) = k.strip_prefix("suono_").and_then(|k| SOUND_KEYS.iter().position(|m| *m == k)) { c.sound[i] = v == "1" }
                    // Formato: attivo,soglia.
                    if let (Some(i), Some((on, t))) = (k.strip_prefix("avviso_").and_then(|k| ALERT_KEYS.iter().position(|m| *m == k)), v.split_once(',')) {
                        if let Some(n) = t.trim().parse().ok().and_then(|t| ALERTS[i].0.iter().position(|x| *x == t)) { c.alert[i] = (on == "1", n as u8) }
                    }
                    for (t, pre) in THEME_KEYS.iter().enumerate() {
                        let Some(i) = k.strip_prefix(pre).and_then(|k| k.strip_prefix('_')).and_then(|k| COLOR_KEYS.iter().position(|m| *m == k)) else { continue };
                        let h = v.trim_start_matches('#');
                        if h.len() == 6 { if let Ok(x) = u32::from_str_radix(h, 16) { c.colors[t][i] = x } }
                    }
                }
            }
        }
        // Chi aveva già dato a un altro comando un tasto della musica se lo tiene: alla musica si aggiunge Maiusc.
        for i in PLAIN..KEYS.len() { if c.keys[..i].contains(&c.keys[i]) { c.keys[i].0 |= SHIFT } }
        // File salvato prima che watt, ping, orologio e musica avessero un colore: si prende quello della combinazione in uso, o il più vicino.
        for (t, pre) in THEME_KEYS.iter().enumerate() {
            let has = |k| s.contains(&format!("{pre}_{k}"));
            if has("musica") { continue }
            let (p, n) = (&mut c.colors[t], if has("ping") { SONG } else if has("watt") { NET } else { WATT });
            if let Some(x) = PRESETS[t].iter().find(|x| x.1[..n] == p[..n]) { *p = x.1; continue }
            if n < SONG { (p[NET], p[CLOCK]) = [(p[NET], p[WATT]), (p[WATT], crate::ui::ink(p[BG])), (p[RAM], p[WATT])][t] }
            p[SONG] = [PRESETS[0][0].1[SONG], p[WATT], p[CLOCK]][t];
        }
        c
    }

    pub fn render(&self) -> String {
        let mut s = format!("lingua={}\ntema={}\nposizione={:.2},{:.2}\nriga={}\ndimensione={}\ntrasparenza={}\nmedia={}\nmin_max={}\nsolo_in_gioco={}\nscorciatoie={}\n",
            crate::lang::LANGS[self.lang].0, THEME_KEYS[self.theme as usize], self.pos[0], self.pos[1], self.row as u8, self.scale, self.clear, self.secs(), self.minmax as u8, self.only_game as u8,
            self.keys.map(|k| format!("{}:{}", k.0, k.1)).join(","));
        s += &format!("colori_gioco={}\npalette_colorate={}\nritmo={}\ncartolina={}\nvolume={}\navvisi={}\ntimer={}\nsveglia={},{}\n", self.game_colors as u8, self.solid as u8, self.rhythm as u8, self.card as u8, self.volume, self.alerts as u8, self.timer, self.alarm, self.alarm_on as u8);
        if let Some([x, y]) = self.screen { s += &format!("schermo={x},{y}\n") }
        let (v, bits) = (&self.saver, |b: &[bool]| b.iter().map(|x| if *x { "1" } else { "0" }).collect::<Vec<_>>().join(","));
        s += &format!("salvaschermo={}\nsalva_spegni={}\nsalva_stile={}\nsalva_valori={}\nsalva_orologio={}\nsalva_luce={}\nsalva_colore={}\n", STARTS[v.start as usize], STOPS[v.stop as usize],
            v.style.map_or("tema".into(), |x| x.to_string()), bits(&v.values), bits(&v.clock), v.light, v.color.map_or("tema".into(), |c| format!("#{c:06x}")));
        s += &format!("aggiornamenti={}\ncontrollo={}\nsalta={}\n", self.updates as u8, self.checked, self.skip);
        s += &format!("suono_orologio={}\n", self.ticking as u8);
        for (i, k) in SOUND_KEYS.iter().enumerate() { s += &format!("suono_{k}={}\n", self.sound[i] as u8) }
        for (i, k) in ALERT_KEYS.iter().enumerate() { s += &format!("avviso_{k}={},{}\n", self.alert[i].0 as u8, ALERTS[i].0[self.alert[i].1 as usize]) }
        for (i, k) in METRIC_KEYS.iter().enumerate() { s += &format!("mostra_{k}={}\n", self.show[i] as u8) }
        for (t, pre) in THEME_KEYS.iter().enumerate() {
            for (i, k) in COLOR_KEYS.iter().enumerate() { s += &format!("{pre}_{k}=#{:06x}\n", self.colors[t][i]) }
        }
        s
    }

    pub fn load() -> Config { fs::read_to_string(dir().join("hud.ini")).map(|s| Config::parse(&s)).unwrap_or_default() }
    pub fn save(&self) { replace(&dir().join("hud.ini"), &self.render()) }
    /// Profilo di un gioco: stesso formato, ma se ne legge solo l'aspetto.
    fn profile(exe: &str) -> PathBuf {
        let d = dir().join("giochi");
        let _ = fs::create_dir_all(&d);
        d.join(format!("{}.ini", exe.replace(|c: char| !c.is_alphanumeric() && c != '-' && c != '_', "_")))
    }
    pub fn load_profile(exe: &str) -> Option<Config> { fs::read_to_string(Self::profile(exe)).ok().map(|s| Config::parse(&s)) }
    pub fn save_profile(&self, exe: &str) { replace(&Self::profile(exe), &self.render()) }
    pub fn drop_profile(exe: &str) { let _ = fs::remove_file(Self::profile(exe)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// L'altoparlante spegne il ticchettio, mai timer e sveglia, e riaccendendolo tornano le scelte di prima.
    #[test]
    fn altoparlante() {
        let mut c = Config { sound: [true, false, true], ..Default::default() };
        c.toggle_ticking();
        assert_eq!((c.ticks(), c.sounds()), (false, [false, false, true]));
        c = Config::parse(&c.render());
        assert!(!c.ticks());
        c.toggle_ticking();
        assert_eq!((c.ticks(), c.sounds()), (true, [true, false, true]));
        // Dalla scheda Avvisi si accende solo il suono toccato.
        c.toggle_ticking(); c.toggle_sound(1);
        assert_eq!((c.ticks(), c.sounds()), (true, [false, true, true]));
        // Spenti uno per uno, o a volume zero: l'altoparlante risulta spento, e un clic li fa risentire.
        c.toggle_sound(1);
        assert!(!c.ticks());
        c.volume = 0; c.toggle_ticking();
        assert_eq!((c.ticks(), c.sounds(), c.volume), (true, [true; 3], 100));
        c.toggle_ticking(); c.toggle_sound(2);
        assert_eq!(c.sounds(), [false; 3]);
    }
    /// Ogni tinta della tavolozza è diversa, e ogni colonna va dal chiaro allo scuro.
    #[test]
    fn tavolozza() {
        let l = |c: u32| crate::ui::contrast(c, 0);
        for (i, c) in SWATCHES.iter().enumerate() {
            assert!(!SWATCHES[..i].contains(c), "{c:06x}");
            if i >= 8 { assert!(l(SWATCHES[i - 8]) > l(*c), "{c:06x}") }
        }
    }
    #[test]
    fn scorciatoie() {
        assert_eq!(KEYS.map(key_name), [if cfg!(windows) { "Ctrl+Alt+T" } else { "Ctrl+Alt+Y" }, "Ctrl+Alt+G", "Ctrl+Alt+H", "Ctrl+Alt+P", "Ctrl+Alt+M", "Ctrl+Alt+,", "Ctrl+Alt+."]);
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
    /// Dalla 0.1.2 si aggiorna senza perdere niente; le novità partono con i valori scelti.
    #[test]
    fn dalla_versione_precedente() {
        let c = Config::parse("lingua=en\ntema=capsula\nposizione=100.00,50.00\nriga=0\ndimensione=70\ntrasparenza=0\nmedia=10\nmin_max=0\nsolo_in_gioco=1\nscorciatoie=3:84,3:71,3:72,3:80\nmostra_fps=1\nmostra_gpu_temp=0\nmostra_orologio=1\nblocchi_fps=#010203\ncapsula_watt=#7fe0d0\n");
        let d = Config::default();
        assert_eq!((c.lang, c.theme, c.pos, c.scale, c.minmax, c.only_game, c.keys[0]), (0, Theme::Capsula, [100.0, 50.0], 70, false, true, (3, 84)));
        assert_eq!((c.show[1], c.show[TIME], c.show[PING], &c.show[CLOCKS..MUSIC], c.colors[0][FPS], c.colors[2]), (false, true, true, &[false; 3][..], 0x010203, d.colors[2]));
        assert_eq!((c.alerts, c.alert, c.sounds(), c.volume, c.card, c.rhythm, c.game_colors), (false, d.alert, [true; 3], 100, true, true, true));
        assert_eq!(c.alert.map(|a| a.0), [true, true, true, false, true, true]);
        // Dalla 0.5: la musica è accesa, con i suoi tasti e il colore della combinazione in uso; un colore cambiato a mano non lo tocca.
        assert_eq!((c.show[MUSIC], &c.keys[PLAIN..], c.colors.map(|p| p[SONG])), (true, &KEYS[PLAIN..], [0xff9db0, 0x7fe0d0, 0xffd23f]));
        assert_eq!(Config::parse("scorciatoie=3:84,3:77,3:72,3:80\n").keys[1..5], [(3, 77), (3, 72), (3, 80), (7, 77)]);
        // Dalla 0.2.0: salvaschermo nello stile del tema, aggiornamenti accesi ma da controllare.
        assert_eq!((c.saver, c.style(), c.updates, c.checked, c.skip.as_str()), (Saver::default(), 2, true, 0, ""));
    }
    #[test]
    fn watt_da_file_senza_colore() {
        let hex = |p: &Palette| COLOR_KEYS[..WATT].iter().zip(p).map(|(k, c)| format!("blocchi_{k}=#{c:06x}\n")).collect::<String>();
        for (_, p) in &PRESETS[0] {
            assert_eq!(Config::parse(&hex(p)).colors[0], *p);
            // La 0.1.2 salvava anche i watt, ma non ping e orologio.
            assert_eq!(Config::parse(&(hex(p) + &format!("blocchi_watt=#{:06x}\n", p[WATT]))).colors[0], *p);
        }
        let c = Config::parse("blocchi_fps=#010203\nblocchi_watt=#445566\n").colors[0];
        assert_eq!((c[NET], c[CLOCK]), (PRESETS[0][0].1[NET], 0x445566));
    }
    #[test]
    fn andata_e_ritorno() {
        let mut c = Config::default();
        c.lang = 11; c.theme = Theme::Capsula; c.colors[1][2] = 0x0a0b0c; c.colors[0][WATT] = 0x123456; c.show[7] = true; c.pos = [37.25, 101.5]; c.screen = Some([-960, 540]); c.row = true; c.scale = 130; c.clear = 45; c.avg = 7; c.minmax = false; c.only_game = true; c.keys = [(3, 74), (6, 0x70), (1, 0xDC), (7, 48), (3, 0x4B), (1, 0xBC), (6, 0xBE)]; c.colors[0][SONG] = 0x0d0e0f; c.show[MUSIC] = false;
        c.colors[2][3] = 0x445566; c.game_colors = false; c.solid = true; c.rhythm = false; c.card = false; c.sound = [false, true, false]; c.ticking = false; c.volume = 35; c.alerts = true; c.alert[4] = (false, 2); c.timer = 61; c.alarm = 0; c.alarm_on = true; c.show[PING] = false; c.show[CLOCKS + 1] = true;
        c.saver = Saver { start: 3, stop: 2, style: Some(5), values: [false, true, false, true, true, false], clock: [false, true, true], light: 2, color: Some(0x0a0b0c) };
        (c.updates, c.checked, c.skip) = (false, 20_818, "0.3.1".into());
        assert_eq!(Config::parse(&c.render()), c);
        c.theme = Theme::Solari;
        assert_eq!(Config::parse(&c.render()).theme, Theme::Solari);
        // Un profilo cambia l'aspetto e nient'altro.
        let mut b = Config::default();
        b.look(&c);
        assert_eq!((b.theme, b.pos, b.screen, b.solid, b.lang, b.volume, b.keys), (Theme::Solari, c.pos, c.screen, true, 0, 100, KEYS));
        assert_eq!((b.saver, b.updates, b.skip.as_str()), (Saver::default(), true, ""));
    }
    #[test]
    fn file_rovinato_non_blocca() {
        let c = Config::parse("tema=boh\nschermo=3\nschermo=a,1\nposizione=99\nposizione=NaN,3\nposizione=1,\ndimensione=9999\ntrasparenza=-4\nmedia=9999\navviso_ram=1,7\nsveglia=x\ntimer=-1\nblocchi_gpu=#zz\nblocchi_cpu=#ééé\ntasti=F99,x\n===\nsalvaschermo=9\nsalva_stile=6\nsalva_luce=77\nsalva_colore=#ééé\nsalva_valori=1\ncontrollo=-3\nsalta=<b>0.3.1\n");
        assert_eq!((c.saver, c.checked, c.skip.as_str()), (Saver { light: 2, ..Default::default() }, 0, "b0.3.1"));
        assert_eq!(c.pos, [100.0, 0.0]); assert_eq!((c.scale, c.clear, c.secs()), (250, 0, 60)); assert_eq!(c.colors, Config::default().colors); assert_eq!(c.keys, KEYS); assert_eq!((c.alert, c.alarm, c.timer), (Config::default().alert, 1350, 1200));
    }
}
