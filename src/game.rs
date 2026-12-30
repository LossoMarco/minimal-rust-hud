//! Che gioco è: nome e colori, ricavati solo da file già sul disco (Steam, Xbox, icona del programma). Niente rete.
use crate::config::{Palette, BG, CLOCK, CPU, FPS, GPU, NET, RAM, WATT};
use crate::ui::{contrast, ink, mix};
use std::{fs, path::{Path, PathBuf}};
use windows::core::*;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::{Com::*, Registry::*};
use windows::Win32::UI::{Shell::SHDefExtractIconW, WindowsAndMessaging::{DestroyIcon, HICON}};

/// Colori ricavati dal gioco: tinte vive, sfondo scuro, chiaro per gli FPS. `rich` se le tinte sono abbastanza diverse tra loro.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tints { pick: [u32; 4], bg: u32, light: u32, rich: bool }

/// Minecraft Java gira dentro Java, che non ha immagini del gioco: erba e terra, presi una volta dalla sua copertina.
const MINECRAFT: Tints = Tints { pick: [0x508d27, 0xaf6b37, 0x8ac357, 0x8cbf72], bg: 0x1e1007, light: 0xece6e5, rich: true };

/// Nome e colori del programma `exe`; `title` è il titolo della sua finestra. Legge file: va chiamata fuori dal thread dell'interfaccia.
pub fn identify(exe: &Path, title: &str) -> (String, Option<Tints>) {
    let stem = exe.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    if (stem.eq_ignore_ascii_case("javaw") && title.starts_with("Minecraft")) || stem.eq_ignore_ascii_case("minecraft.windows") { return ("Minecraft".into(), Some(MINECRAFT)) }
    let (name, images) = steam(exe).or_else(|| xbox(exe)).unwrap_or_default();
    let name = if name.is_empty() { description(exe).unwrap_or(stem) } else { name };
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let tints = images.iter().find_map(|p| pixels(p).ok()).or_else(|| icon(exe).ok()).and_then(|p| tints(&p));
    (tidy(&name), tints)
}
/// Via i simboli di marchio, che nei tabelloni non servono.
fn tidy(s: &str) -> String { s.replace(['®', '™', '©'], "").split_whitespace().collect::<Vec<_>>().join(" ") }

/// Il componente del percorso dopo `dir` e tutto ciò che viene prima, `dir` compresa.
fn after(p: &Path, dir: &[&str]) -> Option<(PathBuf, String)> {
    let c: Vec<_> = p.components().collect();
    let i = c.windows(dir.len()).position(|w| w.iter().zip(dir).all(|(a, b)| a.as_os_str().eq_ignore_ascii_case(b)))? + dir.len();
    Some((c[..i].iter().collect(), c.get(i)?.as_os_str().to_string_lossy().to_string()))
}
fn field<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    s.lines().find_map(|l| { let mut q = l.split('"'); (q.nth(1)? == key).then(|| q.nth(1)).flatten() })
}
fn steam(exe: &Path) -> Option<(String, Vec<PathBuf>)> {
    let (common, folder) = after(exe, &["steamapps", "common"])?;
    let (id, name) = fs::read_dir(common.parent()?).ok()?.flatten().filter(|f| f.file_name().to_string_lossy().starts_with("appmanifest_")).find_map(|f| {
        let s = fs::read_to_string(f.path()).ok()?;
        field(&s, "installdir")?.eq_ignore_ascii_case(&folder).then(|| Some((field(&s, "appid")?.to_string(), field(&s, "name")?.to_string())))?
    })?;
    let cache = steam_root()?.join("appcache").join("librarycache");
    // Dalla copertina alle immagini più larghe; le versioni vecchie di Steam mettono tutto nella stessa cartella.
    let mut files = vec![];
    let mut walk = vec![(cache.join(&id), 0)];
    while let Some((d, depth)) = walk.pop() {
        for f in fs::read_dir(d).into_iter().flatten().flatten() { let p = f.path(); if p.is_dir() { if depth < 2 { walk.push((p, depth + 1)) } } else { files.push(p) } }
    }
    let kinds = ["library_600x900", "library_capsule", "library_hero", "library_header", "header"];
    let mut found: Vec<PathBuf> = kinds.iter().flat_map(|k| files.iter().filter(move |p| p.extension().is_some_and(|e| e == "jpg" || e == "png") && p.file_stem().is_some_and(|s| s.to_string_lossy().starts_with(k)))).cloned().collect();
    found.extend(kinds.iter().map(|k| cache.join(format!("{id}_{k}.jpg"))));
    Some((name, found))
}
fn steam_root() -> Option<PathBuf> {
    let (mut b, mut n) = ([0u16; 512], 1024u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Valve\Steam"), w!("SteamPath"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    r.is_ok().then(|| PathBuf::from(String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)])))
}
fn xbox(exe: &Path) -> Option<(String, Vec<PathBuf>)> {
    let (root, name) = after(exe, &["XboxGames"])?;
    let d = root.join(&name).join("Content");
    Some((name, ["SplashScreen.png", "WideLogo.png", "StoreLogo.png"].map(|f| d.join(f)).to_vec()))
}
/// Nome scritto nelle proprietà del file.
fn description(exe: &Path) -> Option<String> {
    let p = HSTRING::from(exe);
    unsafe {
        let n = GetFileVersionInfoSizeW(&p, None);
        if n == 0 { return None }
        let mut b = vec![0u8; n as usize];
        GetFileVersionInfoW(&p, None, n, b.as_mut_ptr() as _).ok()?;
        let (mut v, mut len) = (std::ptr::null_mut(), 0);
        if !VerQueryValueW(b.as_ptr() as _, w!(r"\VarFileInfo\Translation"), &mut v, &mut len).as_bool() || len < 4 { return None }
        let t = (v as *const [u16; 2]).read_unaligned();
        ["ProductName", "FileDescription"].iter().find_map(|k| {
            let q = HSTRING::from(format!(r"\StringFileInfo\{:04x}{:04x}\{k}", t[0], t[1]));
            if !VerQueryValueW(b.as_ptr() as _, &q, &mut v, &mut len).as_bool() || len < 2 { return None }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(v as *const u16, len as usize)).trim_matches(['\0', ' ']).to_string();
            (!s.is_empty()).then_some(s)
        })
    }
}

// ---------- immagini ----------
/// Al massimo 96 pixel per lato, già in RGB; quelli trasparenti si scartano.
fn shrink(f: &IWICImagingFactory, src: &IWICBitmapSource) -> Result<Vec<[u8; 3]>> {
    unsafe {
        let (mut w, mut h) = (0, 0);
        src.GetSize(&mut w, &mut h)?;
        let k = (96.0 / w.max(h).max(1) as f32).min(1.0);
        let (w, h) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
        let c = f.CreateFormatConverter()?;
        c.Initialize(src, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let s = f.CreateBitmapScaler()?;
        s.Initialize(&c, w, h, WICBitmapInterpolationModeFant)?;
        let mut b = vec![0u8; (w * h * 4) as usize];
        s.CopyPixels(std::ptr::null(), w * 4, &mut b)?;
        Ok(b.chunks_exact(4).filter(|p| p[3] > 128).map(|p| [p[2], p[1], p[0]]).collect())
    }
}
fn factory() -> Result<IWICImagingFactory> { unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) } }
fn pixels(p: &Path) -> Result<Vec<[u8; 3]>> {
    let f = factory()?;
    unsafe { let d = f.CreateDecoderFromFilename(&HSTRING::from(p), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?; shrink(&f, &d.GetFrame(0)?.cast()?) }
}
fn icon(exe: &Path) -> Result<Vec<[u8; 3]>> {
    let f = factory()?;
    unsafe {
        let mut h = HICON::default();
        SHDefExtractIconW(&HSTRING::from(exe), 0, 0, Some(&mut h), None, 128).ok()?;
        let r = f.CreateBitmapFromHICON(h).and_then(|b| shrink(&f, &b.cast()?));
        let _ = DestroyIcon(h);
        r
    }
}

// ---------- colori ----------
/// Spazio OKLab: distanze e tinte corrispondono a ciò che vede l'occhio.
fn lab(p: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = p.map(|x| { let c = x as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } });
    let l = (0.41222147 * r + 0.53633254 * g + 0.051445993 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171884 * g + 0.6299787 * b).cbrt();
    [0.21045426 * l + 0.7936178 * m - 0.004072047 * s, 1.9779985 * l - 2.4285922 * m + 0.4505937 * s, 0.025904037 * l + 0.78277177 * m - 0.80867577 * s]
}
/// Ritorno a RGB: se il colore non esiste sullo schermo si toglie saturazione, non tinta.
fn rgb([l, a, b]: [f32; 3]) -> u32 {
    let at = |t: f32| {
        let (a, b) = (a * t, b * t);
        let (x, y, z) = ((l + 0.39633778 * a + 0.21580376 * b).powi(3), (l - 0.105561346 * a - 0.06385417 * b).powi(3), (l - 0.08948418 * a - 1.2914855 * b).powi(3));
        [4.0767417 * x - 3.3077116 * y + 0.23096994 * z, -1.268438 * x + 2.6097574 * y - 0.34131938 * z, -0.0041960863 * x - 0.7034186 * y + 1.7076147 * z]
    };
    let c = (0..40).map(|k| at(1.0 - k as f32 / 40.0)).find(|c| c.iter().all(|v| (-0.002..=1.002).contains(v))).unwrap_or(at(0.0));
    c.iter().fold(0, |s, v| { let v = v.clamp(0.0, 1.0); s << 8 | ((if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u32 })
}
fn chroma(c: &[f32; 3]) -> f32 { c[1].hypot(c[2]) }
fn dist(a: &[f32; 3], b: &[f32; 3]) -> f32 { (0..3).map(|i| (a[i] - b[i]).powi(2)).sum() }
fn turn(a: &[f32; 3], b: &[f32; 3]) -> f32 { let d = (a[2].atan2(a[1]) - b[2].atan2(b[1])).abs(); d.min(std::f32::consts::TAU - d) }

fn tints(px: &[[u8; 3]]) -> Option<Tints> {
    let px: Vec<[f32; 3]> = px.iter().map(|p| lab(*p)).collect();
    if px.len() < 64 { return None }
    // Dodici gruppi di colori simili; partendo da quelli più lontani tra loro il risultato è sempre lo stesso.
    let mut c = vec![px[px.len() / 2]];
    let mut near: Vec<f32> = px.iter().map(|p| dist(p, &c[0])).collect();
    while c.len() < 12 {
        let f = px[(0..px.len()).max_by(|a, b| near[*a].total_cmp(&near[*b]))?];
        for (n, p) in near.iter_mut().zip(&px) { *n = n.min(dist(p, &f)) }
        c.push(f);
    }
    let mut n = vec![0usize; c.len()];
    for _ in 0..20 {
        let mut s = vec![[0f32; 3]; c.len()];
        n.fill(0);
        for p in &px { let i = (0..c.len()).min_by(|a, b| dist(p, &c[*a]).total_cmp(&dist(p, &c[*b])))?; n[i] += 1; for k in 0..3 { s[i][k] += p[k] } }
        for i in 0..c.len() { if n[i] > 0 { c[i] = s[i].map(|v| v / n[i] as f32) } }
    }
    let mut all: Vec<([f32; 3], f32)> = c.into_iter().zip(n).filter(|x| x.1 > 0).map(|(c, n)| (c, n as f32 / px.len() as f32)).collect();
    // Sfondo: la tinta scura più presente, portata quasi al nero.
    let dark = all.iter().filter(|x| x.0[0] < 0.5).max_by(|a, b| a.1.total_cmp(&b.1)).map_or([0.2, 0.0, 0.0], |x| x.0);
    let k = 0.03 / chroma(&dark).max(0.03);
    // Tessere: colori vivi e presenti, prima con tinte ben diverse, poi sempre più vicine.
    all.sort_by(|a, b| (chroma(&b.0) * b.1.powf(0.3)).total_cmp(&(chroma(&a.0) * a.1.powf(0.3))));
    let (mut pick, mut rich): (Vec<[f32; 3]>, usize) = (vec![], 0);
    for gap in [0.6f32, 0.35, 0.18] {
        for (c, share) in &all {
            if pick.len() == 4 || chroma(c) < 0.045 || *share < 0.004 { continue }
            let k = (0.11 / chroma(c)).max(1.0);
            let v = [c[0].clamp(0.58, 0.86), c[1] * k, c[2] * k];
            if pick.iter().all(|q| turn(q, &v) > gap || (gap < 0.3 && (q[0] - v[0]).abs() > 0.12)) { pick.push(v) }
        }
        if gap > 0.3 { rich = pick.len() }
    }
    if pick.is_empty() { return None }
    // Pochi colori: si completa con toni più chiari e più scuri di quelli trovati.
    let base = pick.clone();
    for i in 0.. {
        if pick.len() >= 4 { break }
        let (b, s) = (base[i % base.len()], [0.17, -0.15, 0.09][i % 3]);
        pick.push([if (0.5..0.92).contains(&(b[0] + s)) { b[0] + s } else { b[0] - s }, b[1] * 0.8, b[2] * 0.8]);
    }
    let light = all.iter().max_by(|a, b| a.0[0].total_cmp(&b.0[0]))?.0;
    Some(Tints { pick: std::array::from_fn(|i| rgb(pick[i])), bg: rgb([0.19, dark[1] * k, dark[2] * k]), light: rgb([light[0].max(0.93), light[1] * 0.5, light[2] * 0.5]), rich: rich >= 3 })
}

/// Schiarisce (o scurisce) `c` quanto basta perché si legga su `bg`.
fn readable(c: u32, bg: u32) -> u32 { (0..=20).map(|k| mix(c, ink(bg), k as f32 / 20.0)).find(|x| contrast(*x, bg) >= 5.0).unwrap_or(ink(bg)) }
/// I colori del gioco per i tre temi. Se il gioco è quasi di un solo colore, i riquadri si confonderebbero:
/// la sua tinta va sugli FPS e il resto tiene i colori scelti dall'utente (`own`).
pub fn palettes(t: &Tints, own: &[Palette; 3]) -> [Palette; 3] {
    let on = |c| readable(c, t.bg);
    let mut out = [[0; 8]; 3];
    if t.rich {
        let [a, b, c, d] = t.pick;
        for (o, f) in out.iter_mut().zip([&(|c| c) as &dyn Fn(u32) -> u32, &on, &on]) { 
            (o[FPS], o[GPU], o[CPU], o[RAM], o[WATT], o[BG]) = (f(t.light), f(a), f(b), f(c), f(d), t.bg);
            // Il ping è una versione chiara della tinta principale.
            (o[NET], o[CLOCK]) = (f(mix(a, t.light, 0.5)), f(d));
        }
        out[1][CLOCK] = on(t.light);
    } else {
        out[0] = own[0];
        (out[0][FPS], out[0][BG]) = (t.pick[0], t.bg);
        out[1] = [on(t.pick[0]); 8];
        out[2] = [on(t.light); 8];
        for i in [FPS, WATT, CLOCK] { out[2][i] = on(t.pick[0]) }
        out[1][CLOCK] = on(t.light);
        (out[1][BG], out[2][BG]) = (t.bg, t.bg);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    #[test]
    fn colore_andata_e_ritorno() {
        for c in [0x000000u32, 0xffffff, 0x7aa2ff, 0xff8052, 0x101a2b, 0x508d27] {
            let b = rgb(lab([(c >> 16) as u8, (c >> 8) as u8, c as u8]));
            assert!([16, 8, 0].iter().all(|s| ((c >> s & 255) as i32 - (b >> s & 255) as i32).abs() <= 1), "{c:06x} {b:06x}");
        }
    }
    #[test]
    fn tinte_da_immagini() {
        let stripes = |c: &[[u8; 3]]| (0..4000).map(|i| c[i * c.len() / 4000]).collect::<Vec<_>>();
        let t = tints(&stripes(&[[20, 18, 30], [200, 40, 40], [40, 120, 200], [230, 180, 40], [240, 240, 240]])).unwrap();
        assert!(t.rich, "{t:x?}");
        // Quasi tutto giallo: si riconosce, e i riquadri restano quelli dell'utente.
        let m = tints(&stripes(&[[15, 15, 10], [220, 180, 40], [160, 130, 30], [245, 240, 230]])).unwrap();
        assert!(!m.rich, "{m:x?}");
        let own = Config::default().colors;
        assert_eq!(palettes(&m, &own)[0][GPU], own[0][GPU]);
        // In bianco e nero non c'è niente da prendere.
        assert_eq!(tints(&stripes(&[[0, 0, 0], [128, 128, 128], [255, 255, 255]])), None);
        for t in [t, m, MINECRAFT] { for p in &palettes(&t, &own)[1..] { for i in [FPS, GPU, CPU, RAM, WATT, NET, CLOCK] { assert!(contrast(p[i], p[BG]) >= 4.5, "{p:x?}") } } }
    }
    #[test]
    fn percorsi() {
        let p = Path::new(r"D:\Giochi\SteamLibrary\steamapps\common\F1 25\bin\F1_25.exe");
        assert_eq!(after(p, &["steamapps", "common"]).unwrap(), (PathBuf::from(r"D:\Giochi\SteamLibrary\steamapps\common"), "F1 25".into()));
        assert_eq!(xbox(Path::new(r"C:\XboxGames\Fallout 76\Content\Project76_GamePass.exe")).unwrap().0, "Fallout 76");
        assert!(after(Path::new(r"C:\a.exe"), &["XboxGames"]).is_none());
        assert_eq!(field("\"AppState\"\n{\n\t\"appid\"\t\t\"3059520\"\n\t\"name\"\t\t\"F1® 25\"\n}", "name").map(tidy), Some("F1 25".into()));
        assert_eq!(identify(Path::new(r"C:\j\javaw.exe"), "Minecraft 1.21.4 - Multiplayer").0, "Minecraft");
    }
}
