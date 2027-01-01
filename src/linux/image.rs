//! Immagini e nome dei programmi: bastano le copertine che Steam ha già sul disco.
use std::path::{Path, PathBuf};
use zune_jpeg::{zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions}, JpegDecoder};

/// Cartella di Steam: quella normale, oppure quella di Flatpak o Snap.
pub fn steam_root() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    [".local/share/Steam", ".steam/steam", ".var/app/com.valvesoftware.Steam/.local/share/Steam", "snap/steam/common/.local/share/Steam"].iter().map(|p| home.join(p)).find(|p| p.join("appcache").exists())
}
/// I programmi per Linux non hanno un nome scritto dentro.
pub fn description(_: &Path) -> Option<String> { None }
/// Al massimo 96 punti per lato, in RGB.
pub fn pixels(p: &Path) -> Result<Vec<[u8; 3]>, ()> {
    let data = std::fs::read(p).map_err(|_| ())?;
    let mut d = JpegDecoder::new_with_options(ZCursor::new(&data[..]), DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB));
    let px = d.decode().map_err(|_| ())?;
    let (w, h) = d.dimensions().ok_or(())?;
    Ok(shrink(&px, w, h))
}
fn shrink(px: &[u8], w: usize, h: usize) -> Vec<[u8; 3]> {
    if w == 0 || h == 0 || px.len() < w * h * 3 { return vec![] }
    let k = w.max(h).div_ceil(96).max(1);
    // Media di ogni quadretto: un solo punto preso a caso darebbe colori sbagliati.
    (0..h / k).flat_map(|y| (0..w / k).map(move |x| (x, y))).map(|(x, y)| {
        let mut s = [0u32; 3];
        for j in 0..k { for i in 0..k { let o = ((y * k + j) * w + x * k + i) * 3; for c in 0..3 { s[c] += px[o + c] as u32 } } }
        s.map(|v| (v / (k * k) as u32) as u8)
    }).collect()
}
/// L'icona di un programma per Linux sta altrove e non sempre c'è: senza copertina restano i colori scelti.
pub fn icon(_: &Path) -> Result<Vec<[u8; 3]>, ()> { Err(()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rimpicciolita() {
        let px: Vec<u8> = (0..200 * 100).flat_map(|i| if i % 200 < 100 { [200, 0, 0] } else { [0, 0, 100] }).collect();
        let s = shrink(&px, 200, 100);
        assert_eq!((s.len(), s[0], s[65]), (66 * 33, [200, 0, 0], [0, 0, 100]));
        assert!(shrink(&px, 0, 5).is_empty() && shrink(&px[..10], 200, 100).is_empty() && pixels(Path::new("/nessuno")).is_err());
    }
}
