//! Dati simulati (7800X3D + RTX 5070) per provare la grafica senza giocare: `hud --demo`, `hud --foto cartella`.
use crate::{config::*, music::{Pic, Song}, lang::{self, tr, K}, card, gfx::{Gfx, Res}, panel, sensors::Data, session::*, ui, update::Step};
use crate::sys::Time;
use std::{sync::{Arc, OnceLock}, time::Instant};

fn wave(t: f32, a: f32, b: f32, c: f32, p: f32) -> f32 { a * (t * 0.21 + p).sin() + b * (t * 0.57 + p * 2.0 + 1.0).sin() + c * (t * 1.7 + p * 3.0 + 2.0).sin() }

/// Un brano inventato, con una copertina disegnata qui: notte, luna e monti. In Linux la copertina non c'è mai.
fn song(i: i32) -> Song {
    static COVER: OnceLock<Arc<Pic>> = OnceLock::new();
    let cover = COVER.get_or_init(|| {
        let px = (0..160 * 160).flat_map(|n| {
            let (x, y) = ((n % 160) as f32, (n / 160) as f32);
            let hill = [(0.0, 112.0), (40.0, 86.0), (72.0, 110.0), (110.0, 92.0), (160.0, 124.0)].windows(2).find(|p| x < p[1].0).map_or(160.0, |p| p[0].1 + (p[1].1 - p[0].1) * (x - p[0].0) / (p[1].0 - p[0].0));
            if y > hill { [0x1c, 0x51, 0xe2, 255] } else if (x - 102.0).hypot(y - 56.0) < 31.0 { [0x3f, 0xd2, 0xff, 255] } else { [0x4d, 0x24, 0x1c, 255] }
        }).collect();
        Arc::new(Pic { side: 160, px })
    }).clone();
    Song { title: "Midnight Lights".into(), artist: "Nora Vale".into(), playing: true, cover: cfg!(windows).then_some(cover), pos: (134 + i).rem_euclid(232) as f32, len: 232.0, at: Instant::now(), quiet: false }
}
pub fn data(i: i32) -> Data {
    let t = i as f32;
    Data {
        fps: Some(142.0 + wave(t, 4.0, 3.0, 2.0, 0.0) - if i.rem_euclid(37) == 11 { 38.0 } else { 0.0 }), low: Some(108.0),
        ping: Some(38.0 + wave(t, 2.0, 1.0, 1.0, 2.0)), loss: Some(0.0), gpu_name: "RTX 5070".into(), gpu_u: Some(96.0 + wave(t, 1.0, 1.0, 0.6, 1.0)), gpu_t: Some(64.0 + wave(t, 0.8, 0.5, 0.0, 2.0)),
        gpu_w: Some(221.0 + wave(t, 5.0, 4.0, 3.0, 1.0)), gpu_mhz: Some(2730.0 + wave(t, 12.0, 8.0, 5.0, 3.0)), vram: Some(8.1), vram_tot: Some(12.0),
        cpu_name: "Ryzen 7 7800X3D".into(), cpu_u: Some(41.0 + wave(t, 4.0, 3.0, 3.0, 4.0)), cpu_t: Some(71.0 + wave(t, 1.0, 0.8, 0.5, 5.0)),
        cpu_w: Some(62.0 + wave(t, 3.0, 2.0, 1.0, 4.0)), cpu_ghz: Some(4.85), ram: Some(17.4 + wave(t, 0.1, 0.05, 0.0, 6.0)), ram_tot: Some(32.0), ram_mhz: Some(6000.0), mm: Default::default(), song: Some(song(i)),
        time: Time { wYear: 2026, wMonth: 12, wDayOfWeek: 3, wDay: 30, wHour: 21, wMinute: 47, wSecond: (36 + i).rem_euclid(60) as u16, ..Default::default() }, ..Default::default()
    }
}
/// Durata dei fotogrammi di un secondo, con qualche scatto ogni tanto.
pub fn frames(i: i32) -> Vec<f32> {
    let mut v: Vec<f32> = (0..140).map(|k| 6.95 + 0.25 * ((k * 7 + i) as f32).sin()).collect();
    match i.rem_euclid(23) { 0 => { v[31] = 58.0; v[96] = 74.0 } 9 => v[70] = 35.0, _ => {} }
    v
}
pub fn history(t: i32) -> History {
    let mut h = History::default();
    for i in t - 60..t { h.push(&data(i)); h.rhythm(&frames(i)) }
    h
}
pub fn session() -> Summary {
    let fps: Vec<f32> = (0..200).map(|i| 139.0 + wave(i as f32 * 0.6, 5.0, 4.0, 3.0, 0.5) - if i == 58 || i == 137 { 34.0 } else { 0.0 }).collect();
    Summary { secs: 6480, avg: 138.4, low: 104.0, gpu: 67.0, cpu: 74.0, watt: 274.0, fps, game: "Fallout 76".into(), day: [2026, 12, 30], held: [5249, 778, 453], look: PRESETS[0][0].1 }
}
/// Partite di esempio per lo storico.
pub fn log() -> Log {
    let s = session();
    let look = |game: &str| match game { "F1 25" => [0xebf0f2, 0xd53933, 0x4792c7, 0xde8f68, 0x1c100f, 0xff8578, 0xe89692, 0xff8578, 0x98bddb], "Minecraft" => [0xece6e5, 0x508d27, 0xaf6b37, 0x8ac357, 0x1e1007, 0x8cbf72, 0x9eba86, 0x8cbf72, 0xd9a68f], "Fallout 76" => PRESETS[0][0].1, _ => PRESETS[2][0].1 };
    let g = |game: &str, day, secs, avg: f32, low, gpu, cpu| Summary { game: game.into(), day: [2026, 12, day], secs, avg, low, gpu, cpu, fps: s.fps.iter().map(|f| f * avg / s.avg).collect(), look: look(game), ..s.clone() };
    Log(vec![s.clone(), g("F1 25", 29, 3120, 121.0, 88.0, 70.0, 76.0), g("Minecraft", 28, 7800, 144.0, 119.0, 58.0, 71.0), g("Fallout 76", 27, 11100, 134.0, 97.0, 68.0, 74.0), g("F1 25", 26, 4800, 119.0, 90.0, 69.0, 77.0), g("Cyberpunk 2077", 23, 9240, 87.0, 64.0, 72.0, 79.0), g("Red Dead Redemption 2", 21, 5400, 96.0, 71.0, 71.0, 73.0)])
}

/// Salva ogni schermata come larghezza, altezza e pixel BGRA grezzi.
pub fn shots(dir: &str, code: &str, exe: Option<&str>) -> crate::sys::Result<()> {
    // Con il programma di un gioco si vedono solo i tre temi vestiti con i suoi colori.
    let game = exe.map(|e| crate::game::identify(std::path::Path::new(e), ""));
    let l = lang::find(code).unwrap_or(0);
    lang::set(l);
    let res = Res::new()?;
    let mut g = Gfx::new(&res)?;
    let (h, s) = (history(1), session());
    let mut win = Window::default();
    for i in -9..=0 { win.push(&data(i)) }
    let d = win.mean(&data(0), 10);
    let save = |g: &Gfx, n: &str| {
        let mut b = Vec::with_capacity(8 + g.pixels().len());
        b.extend(g.w.to_le_bytes()); b.extend(g.h.to_le_bytes()); b.extend(g.pixels());
        let _ = std::fs::write(std::path::Path::new(dir).join(format!("{n}.raw")), b);
    };
    let blank = (Data { gpu_name: "GPU".into(), cpu_name: "Ryzen AI 7 PRO 350".into(), cpu_u: Some(12.0), ram: Some(9.6), ram_tot: Some(31.0), cpu_ghz: Some(2.4), time: data(0).time, ..Default::default() }, History::default());
    // Nome, impostazioni, dati, cosa si guarda nel pannello; `true` = senza sensori né partite.
    let (log, prev, mut all) = (log().0, win.mean(&data(-1), 10), vec![]);
    for (t, th) in THEMES.into_iter().enumerate() {
        let base = Config { theme: th, lang: l, ..Default::default() };
        let ui = |tab| ui::Ui { tab, ..Default::default() };
        let clock = |digits, ring| Data { digits: Some([digits; 2]), ring, ..d.clone() };
        all.push((format!("{t}"), base.clone(), d.clone(), ui(0), false));
        let mut c = Config { show: [true; METRICS], pos: [31.0, 0.0], row: true, scale: 140, clear: 45, ..base.clone() };
        if t == 2 { c.solid = true; c.colors[2] = PRESETS[0][0].1 } else { c.colors[t] = PRESETS[t][3].1 }
        all.push((format!("{t}-variante"), c, d.clone(), ui::Ui { tab: 1, tool: Some(0), ..Default::default() }, false));
        all.push((format!("{t}-riga"), Config { row: true, alerts: true, rhythm: false, ticking: false, ..base.clone() }, Data { alert: Some(0), ..clock([0, 0, 1, 9, 5, 9], false) }, ui::Ui { tab: 2, run: ui::Run::On, game: "Fallout 76".into(), ..Default::default() }, false));
        all.push((format!("{t}-velo"), Config { clear: 80, minmax: false, ..base.clone() }, Data { alert: Some(5), loss: Some(6.0), ..clock([4, 7, 1, 1, 0, 8], true) }, ui(3), false));
        all.push((format!("{t}-colori"), base.clone(), d.clone(), ui::Ui { pick: Some([NET, CPU, FPS][t]), game: "Fallout 76".into(), ..Default::default() }, false));
        all.push((format!("{t}-vuoto"), base.clone(), blank.0.clone(), ui(3), true));
        all.push((format!("{t}-cartolina"), base, d.clone(), ui::Ui { ended: true, open: Some(0), style: th, ..Default::default() }, false));
    }
    // Il salvaschermo: ogni stile fermo e, nello stile che cambia di più, a metà del cambio di minuto; poi la sua pagina e quella degli aggiornamenti.
    if game.is_none() {
        let idle = |i: i32| Data { gpu_u: Some(5.0), gpu_t: Some(41.0), gpu_w: Some(19.0), vram: Some(1.9), cpu_u: Some(7.0), cpu_t: Some(46.0), cpu_w: Some(28.0), ram: Some(9.4), ..data(i) };
        let mut rest = History::default();
        for i in -60..0 { rest.push(&Data { gpu_u: Some(5.0 + wave(i as f32, 1.0, 0.8, 0.8, 1.0)), cpu_u: Some(8.0 + wave(i as f32, 2.0, 1.4, 1.4, 4.0)), gpu_w: Some(19.0 + wave(i as f32, 1.0, 1.0, 1.0, 2.0)), ..idle(i) }) }
        for style in 0..crate::saver::STYLES {
            for (n, values, ms, light, size) in [("", 4, f32::MAX, 0, (1280, 720)), ("-cinque", 5, f32::MAX, 0, (1720, 720)), ("-uno", 1, f32::MAX, 0, (1280, 800)), ("-minuto", 4, 330.0, 1, (1280, 720))] {
                let mut cfg = Config { lang: l, ..Default::default() };
                // Con la musica, tranne in uno.
                cfg.saver.values = std::array::from_fn(|i| if i == TUNE { values > 1 } else { i < values });
                cfg.saver.light = light;
                let (d, mut old) = (idle(0), idle(-1));
                if ms < f32::MAX { old.time = Time { wHour: 20, wMinute: 59, wSecond: 59, ..d.time } }
                g.begin(size.0, size.1, 1.0)?;
                crate::saver::draw(&g, &crate::saver::Scene { cfg: &cfg, d: &d, old: &old, hist: &rest, ms }, style, size.0 as f32, size.1 as f32);
                g.end()?;
                save(&g, &format!("s{style}{n}"));
            }
        }
        for (t, th) in THEMES.into_iter().enumerate() {
            let cfg = Config { theme: th, lang: l, ..Default::default() };
            all.push((format!("{t}-salva"), cfg.clone(), idle(0), ui::Ui { page: ui::Page::Saver, off: Some(1800), ..Default::default() }, false));
            all.push((format!("{t}-nuova"), cfg, idle(0), ui::Ui { page: ui::Page::News, news: Some(("0.3.1".into(), [Step::Ask, Step::Load(42), Step::Failed][t])), ..Default::default() }, false));
        }
    }
    if let Some((name, tints)) = &game {
        println!("{name}: {tints:x?}");
        all.retain(|a| a.0.len() == 1);
        for a in &mut all { a.1.game = tints.map(|t| crate::game::palettes(&t, &a.1.colors)); a.3.game = name.clone() }
    }
    for (n, cfg, d, ui, empty) in &all {
        let note = empty.then_some((tr(K::Admin), ui::Act::Admin));
        let v = ui::View { cfg, d, old: &prev, hist: if *empty { &blank.1 } else { &h }, ses: (!empty).then_some(&s), live: false, log: if *empty { &[] } else { &log }, note, busy_keys: if *empty { &[KEYS[1]] } else { &[] }, capture: empty.then_some(ui::Capture { slot: 2, left: 8, taken: None }), auto: *empty, hover: None, focus: empty.then_some(3), ui };
        if ui.page != ui::Page::Main {} else if ui.open.is_none() {
            // Con le palette a metà caduta, e ferme.
            for (i, flip) in [0.0, 0.62, 0.42, 0.2].into_iter().enumerate().take(if n.len() == 1 { 4 } else { 1 }) {
                let d = Data { old: if i > 0 { Time { wHour: 20, wMinute: 59, wSecond: 59, ..d.time } } else { d.time }, flip, ..d.clone() };
                let (v, end) = (ui::View { d: &d, ..v }, if i > 0 { format!("-caduta{i}") } else { String::new() });
                let (w, ht) = ui::compact_size(&g, cfg, &d);
                g.begin(w as i32, ht as i32, 1.0)?; ui::compact(&g, cfg, &d, &prev); g.end()?; save(&g, &format!("{n}-1compatta{end}"));
                let (w, ht) = ui::expanded_size(cfg, &d);
                g.begin(w as i32, ht as i32, 1.0)?; ui::expanded(&g, &v); g.end()?; save(&g, &format!("{n}-2espansa{end}"));
            }
        } else {
            g.begin(1080, 1350, 3.0)?; card::card(&g, cfg.theme, &cfg.colors[cfg.theme as usize], false, &s, 0.0, 0.0, 360.0); g.end()?; save(&g, &format!("{n}-immagine"));
        }
        let (w, ht) = if *empty { panel::PANEL_MIN } else { panel::PANEL };
        g.begin(w as i32, ht as i32, 1.0)?; panel::panel(&g, &v, w, ht); g.end()?; save(&g, &format!("{n}-3pannello"));
    }
    Ok(())
}
