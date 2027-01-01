//! Scaricamento via HTTPS e impronta dei file, con le funzioni di Windows.
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::{Networking::WinHttp::*, Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE}};
use crate::update::MOST;

/// Il nostro programma nelle versioni pubblicate, e come comincia ogni programma.
pub const FILE: &str = "hud.exe";
pub const MAGIC: &[u8] = b"MZ";

/// Installata con winget: la aggiorna lui, altrimenti ne perderebbe il conto.
pub fn managed() -> bool { std::env::current_exe().is_ok_and(|p| p.to_string_lossy().to_lowercase().contains("\\winget\\")) }
pub fn sha256(data: &[u8]) -> Option<String> {
    let mut h = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut h) }.is_ok().then(|| h.iter().map(|b| format!("{b:02x}")).collect())
}

struct Handle(*mut c_void);
impl Handle { fn new(h: *mut c_void) -> Option<Handle> { (!h.is_null()).then_some(Handle(h)) } }
impl Drop for Handle { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }
/// Scarica via HTTPS; `load` riceve la percentuale, quando si conosce la misura.
pub fn fetch(host: &str, path: &str, load: impl Fn(u32)) -> Option<Vec<u8>> {
    unsafe {
        let s = Handle::new(WinHttpOpen(w!("minimal-rust-hud"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        let _ = WinHttpSetTimeouts(s.0, 10_000, 10_000, 15_000, 20_000);
        let c = Handle::new(WinHttpConnect(s.0, &HSTRING::from(host), 443, 0))?;
        let r = Handle::new(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(path), None, None, std::ptr::null(), WINHTTP_FLAG_SECURE))?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let number = |what: u32| { let (mut v, mut n) = (0u32, 4u32); WinHttpQueryHeaders(r.0, what | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut v as *mut _ as _), &mut n, std::ptr::null_mut()).ok().map(|_| v) };
        if number(WINHTTP_QUERY_STATUS_CODE) != Some(200) { return None }
        let all = number(WINHTTP_QUERY_CONTENT_LENGTH).unwrap_or(0) as usize;
        let (mut out, mut b) = (Vec::with_capacity(all.min(MOST)), vec![0u8; 32 << 10]);
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n).ok()?;
            if n == 0 { break }
            out.extend_from_slice(&b[..n as usize]);
            if out.len() > MOST { return None }
            if all > 0 { load((out.len() * 100 / all).min(100) as u32) }
        }
        (all == 0 || out.len() == all).then_some(out)
    }
}

