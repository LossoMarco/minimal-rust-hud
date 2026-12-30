//! Dati simulati (7800X3D + RTX 5070) per provare la grafica senza giocare: `hud --demo`, `hud --foto cartella`.
use crate::{config::*, lang::{self, tr, K}, gfx::{Gfx, Res}, sensors::Data, session::*, ui};
use windows::Win32::Foundation::SYSTEMTIME;

fn wave(t: f32, a: f32, b: f32, c: f32, p: f32) -> f32 { a * (t * 0.21 + p).sin() + b * (t * 0.57 + p * 2.0 + 1.0).sin() + c * (t * 1.7 + p * 3.0 + 2.0).sin() }

pub fn data(i: i32) -> Data {
    let t = i as f32;
    Data {
        fps: Some(142.0 + wave(t, 4.0, 3.0, 2.0, 0.0) - if i.rem_euclid(37) == 11 { 38.0 } else { 0.0 }), low: Some(108.0),
        gpu_name: "RTX 5070".into(), gpu_u: Some(96.0 + wave(t, 1.0, 1.0, 0.6, 1.0)), gpu_t: Some(64.0 + wave(t, 0.8, 0.5, 0.0, 2.0)),
        gpu_w: Some(221.0 + wave(t, 5.0, 4.0, 3.0, 1.0)), gpu_mhz: Some(2730.0 + wave(t, 12.0, 8.0, 5.0, 3.0)), vram: Some(8.1), vram_tot: Some(12.0),
        cpu_name: "Ryzen 7 7800X3D".into(), cpu_u: Some(41.0 + wave(t, 4.0, 3.0, 3.0, 4.0)), cpu_t: Some(71.0 + wave(t, 1.0, 0.8, 0.5, 5.0)),
        cpu_w: Some(62.0 + wave(t, 3.0, 2.0, 1.0, 4.0)), cpu_ghz: Some(4.85), ram: Some(17.4 + wave(t, 0.1, 0.05, 0.0, 6.0)), ram_tot: Some(32.0), mm: Default::default(),
        time: SYSTEMTIME { wYear: 2026, wMonth: 12, wDayOfWeek: 3, wDay: 30, wHour: 21, wMinute: 47, wSecond: (36 + i).rem_euclid(60) as u16, ..Default::default() }, ..Default::default()
    }
}
pub fn history(t: i32) -> History {
    let mut h = History::default();
    for i in t - 60..t { h.push(&data(i)) }
    h
}
pub fn session() -> Summary {
    let fps = (0..200).map(|i| 139.0 + wave(i as f32 * 0.6, 5.0, 4.0, 3.0, 0.5) - if i == 58 || i == 137 { 34.0 } else { 0.0 }).collect();
    Summary { secs: 6480, avg: 138.4, low: 104.0, gpu: 67.0, cpu: 74.0, watt: 274.0, fps }
}

/// Salva ogni schermata come larghezza, altezza e pixel BGRA grezzi.
pub fn shots(dir: &str, code: &str) -> windows::core::Result<()> {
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
    let mut cfgs = vec![];
    for (t, th) in [Theme::Blocchi, Theme::Capsula].into_iter().enumerate() {
        cfgs.push((format!("{t}"), Config { theme: th, ..Default::default() }, false));
        cfgs.push((format!("{t}-riga"), Config { theme: th, row: true, ..Default::default() }, false));
        let mut c = Config { theme: th, show: [true; 9], pos: [31.0, 0.0], row: true, scale: 140, clear: 45, ..Default::default() };
        c.colors[t] = PRESETS[t][3].1;
        cfgs.push((format!("{t}-variante"), c, false));
        cfgs.push((format!("{t}-velo"), Config { theme: th, clear: 80, minmax: false, ..Default::default() }, false));
        cfgs.push((format!("{t}-vuoto"), Config { theme: th, ..Default::default() }, true));
    }
    for c in &mut cfgs { c.1.lang = l }
    for (n, cfg, _) in cfgs.iter().filter(|c| c.0.len() == 1) {
        for (i, flip) in [0.62, 0.42, 0.2].into_iter().enumerate() {
            let d = Data { old: SYSTEMTIME { wHour: 20, wMinute: 59, wSecond: 59, ..d.time }, flip, ..d.clone() };
            let (w, ht) = ui::compact_size(&g, cfg, &d);
            g.begin(w as i32, ht as i32, 1.0)?; ui::compact(&g, cfg, &d); g.end()?; save(&g, &format!("{n}-caduta{i}"));
            let v = ui::View { cfg, d: &d, hist: &h, ses: None, live: false, note: None, busy_keys: &[], capture: None, auto: false, hover: None, focus: None };
            let (w, ht) = ui::expanded_size(cfg);
            g.begin(w as i32, ht as i32, 1.0)?; ui::expanded(&g, &v); g.end()?; save(&g, &format!("{n}-caduta{i}-espansa"));
        }
    }
    for (n, cfg, empty) in &cfgs {
        let (d, h) = if *empty { (&blank.0, &blank.1) } else { (&d, &h) };
        let note = empty.then_some((tr(K::Admin), ui::Act::Admin));
        let v = ui::View { cfg, d, hist: h, ses: (!empty).then_some(&s), live: false, note, busy_keys: if *empty { &[KEYS[1]] } else { &[] }, capture: empty.then_some(ui::Capture { slot: 2, left: 8, taken: None }), auto: *empty, hover: None, focus: empty.then_some(3) };
        let (w, ht) = ui::compact_size(&g, cfg, d);
        g.begin(w as i32, ht as i32, 1.0)?; ui::compact(&g, cfg, d); g.end()?; save(&g, &format!("{n}-1compatta"));
        let (w, ht) = ui::expanded_size(cfg);
        g.begin(w as i32, ht as i32, 1.0)?; ui::expanded(&g, &v); g.end()?; save(&g, &format!("{n}-2espansa"));
        let (w, ht) = if *empty { ui::PANEL_MIN } else { ui::PANEL };
        g.begin(w as i32, ht as i32, 1.0)?; ui::panel(&g, &v, w, ht); g.end()?; save(&g, &format!("{n}-3pannello"));
    }
    Ok(())
}
