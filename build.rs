//! Dati di versione dentro l'eseguibile (Proprietà > Dettagli, Gestione attività, richiesta di amministratore).
//! Il file di risorse è scritto a mano: poche righe, e nessuna dipendenza in più.
use std::{env, fs, path::Path};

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

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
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
    fs::write(&out, [resource(0, 0, &[]), resource(16, 1, &info)].concat()).unwrap();
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
