//! Icona e dati di versione dentro l'eseguibile (Esplora file, menu Start, Proprietà > Dettagli, Gestione attività, richiesta di amministratore).
//! Il file di risorse è scritto a mano: poche righe, e nessuna dipendenza in più.
use std::{env, fs, path::Path};
#[path = "src/icon.rs"]
mod icon;

fn wide(s: &str) -> Vec<u8> { s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect() }
fn pad(b: &mut Vec<u8>) { while b.len() % 4 != 0 { b.push(0) } }

/// Un blocco VERSIONINFO: lunghezza, lunghezza del valore, tipo (1 = testo), nome, valore, figli; tutto allineato a 4 byte.
fn block(key: &str, text: bool, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
    let n = if text { value.len() / 2 } else { value.len() } as u16;
    let mut b = vec![0, 0];
    b.extend(n.to_le_bytes());
    b.extend((text as u16).to_le_bytes());
    b.extend(wide(key));
    pad(&mut b);
    b.extend(value);
    for c in children { pad(&mut b); b.extend(c) }
    let len = (b.len() as u16).to_le_bytes();
    b[..2].copy_from_slice(&len);
    b
}
/// Una risorsa nel file .res: lingua inglese, tipo e nome numerici.
fn resource(kind: u16, name: u16, data: &[u8]) -> Vec<u8> {
    let mut b = vec![];
    for x in [data.len() as u32, 32, 0xffff | (kind as u32) << 16, 0xffff | (name as u32) << 16, 0, 0x0409_0030, 0, 0] { b.extend(x.to_le_bytes()) }
    if kind == 0 { b[20..24].fill(0) }
    b.extend(data);
    pad(&mut b);
    b
}

/// L'icona larga `side` punti, a 16 colori: intestazione, tavolozza, righe dal basso in alto, e la maschera (tutta piena).
fn picture(side: u32) -> Vec<u8> {
    let mut colors: Vec<u32> = icon::ICON.iter().map(|r| r.4).collect();
    colors.sort_unstable();
    colors.dedup();
    let at = |x: u32, y: u32| { let on = |p: u32, a: u32, n: u32| { let f = |v: u32| (v * side + 16) / 32; (f(a)..f(a + n)).contains(&p) }; icon::ICON.iter().rev().find(|r| on(x, r.0, r.2) && on(y, r.1, r.3)).map_or(0, |r| colors.binary_search(&r.4).unwrap() as u8) };
    let mut b: Vec<u8> = [40, side, side * 2, 1 | 4 << 16, 0, 0, 0, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect();
    b.extend(colors.iter().chain(&[0; 16]).take(16).flat_map(|c| c.to_le_bytes()));
    for y in (0..side).rev() { for x in (0..side).step_by(2) { b.push(at(x, y) << 4 | at(x + 1, y)) } pad(&mut b) }
    b.resize(b.len() + (side.div_ceil(32) * 4 * side) as usize, 0);
    b
}
/// Tutte le misure, e l'elenco che le tiene insieme.
fn icons() -> Vec<u8> {
    let (mut all, mut list, sides) = (vec![], vec![], [16u32, 20, 24, 32, 40, 48, 64, 256]);
    list.extend([0u16, 1, sides.len() as u16].into_iter().flat_map(u16::to_le_bytes));
    for (i, side) in sides.into_iter().enumerate() {
        let p = picture(side);
        // 256 si scrive zero.
        list.extend([side as u8, side as u8, 16, 0, 1, 0, 4, 0]);
        list.extend((p.len() as u32).to_le_bytes());
        list.extend((i as u16 + 1).to_le_bytes());
        all.extend(resource(3, i as u16 + 1, &p));
    }
    all.extend(resource(14, 1, &list));
    all
}

fn main() {
    for f in ["build.rs", "src/icon.rs"] { println!("cargo:rerun-if-changed={f}") }
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") { return }
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let n: Vec<u32> = version.split(['.', '-', '+']).map_while(|x| x.parse().ok()).collect();
    let (hi, lo) = (n[0] << 16 | n[1], n[2] << 16);
    // VS_FIXEDFILEINFO: firma, versione del formato, file, prodotto, maschera, opzioni, Windows a 32/64 bit, applicazione.
    let fixed: Vec<u8> = [0xfeef_04bd, 0x1_0000, hi, lo, hi, lo, 0x3f, 0, 0x4_0004, 1, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect();
    let strings: Vec<_> = [
        ("CompanyName", "Marco Losso"), ("FileDescription", "Minimal Rust HUD"), ("FileVersion", &version), ("InternalName", "hud"),
        ("LegalCopyright", "© 2026 Marco Losso, MIT License"), ("OriginalFilename", "hud.exe"), ("ProductName", "Minimal Rust HUD"), ("ProductVersion", &version),
    ].iter().map(|(k, v)| block(k, true, &wide(v), &[])).collect();
    let info = block("VS_VERSION_INFO", false, &fixed, &[
        block("StringFileInfo", true, &[], &[block("040904b0", true, &[], &strings)]),
        block("VarFileInfo", true, &[], &[block("Translation", false, &0x04b0_0409u32.to_le_bytes(), &[])]),
    ]);
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("versione.res");
    fs::write(&out, [resource(0, 0, &[]), icons(), resource(16, 1, &info)].concat()).unwrap();
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
