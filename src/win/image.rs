//! Immagini e nome dei programmi, con le funzioni di Windows.
use crate::music::Pic;
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::{Com::*, Registry::*};
use windows::Win32::UI::{Shell::SHDefExtractIconW, WindowsAndMessaging::{DestroyIcon, HICON}};

pub fn steam_root() -> Option<PathBuf> {
    let (mut b, mut n) = ([0u16; 512], 1024u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Valve\Steam"), w!("SteamPath"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    r.is_ok().then(|| PathBuf::from(String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)])))
}
/// Nome scritto nelle proprietà del file.
pub fn description(exe: &Path) -> Option<String> {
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
fn factory() -> Result<IWICImagingFactory> { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) } }
/// Copertina di un brano, tagliata quadrata.
pub fn cover(s: &IStream) -> Result<Pic> {
    let f = factory()?;
    unsafe {
        let c = f.CreateFormatConverter()?;
        c.Initialize(&f.CreateDecoderFromStream(s, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let (mut w, mut h) = (0, 0);
        c.GetSize(&mut w, &mut h)?;
        let side = w.min(h);
        let r = WICRect { X: ((w - side) / 2) as i32, Y: ((h - side) / 2) as i32, Width: side as i32, Height: side as i32 };
        let mut px = vec![0u8; (side * side * 4) as usize];
        c.CopyPixels(&r, side * 4, &mut px)?;
        Ok(Pic { side: side as usize, px })
    }
}
pub fn pixels(p: &Path) -> Result<Vec<[u8; 3]>> {
    let f = factory()?;
    unsafe { let d = f.CreateDecoderFromFilename(&HSTRING::from(p), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?; shrink(&f, &d.GetFrame(0)?.cast()?) }
}
pub fn icon(exe: &Path) -> Result<Vec<[u8; 3]>> {
    let f = factory()?;
    unsafe {
        let mut h = HICON::default();
        SHDefExtractIconW(&HSTRING::from(exe), 0, 0, Some(&mut h), None, 128).ok()?;
        let r = f.CreateBitmapFromHICON(h).and_then(|b| shrink(&f, &b.cast()?));
        let _ = DestroyIcon(h);
        r
    }
}

