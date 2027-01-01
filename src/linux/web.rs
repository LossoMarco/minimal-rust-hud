//! Scaricamento via HTTPS con `curl`, che c'è quasi dappertutto e segue le impostazioni del sistema; impronta dei file.
use crate::update::MOST;
use std::{io::Read, process::{Command, Stdio}};

/// Il nostro programma nelle versioni pubblicate, e come comincia ogni programma.
pub const FILE: &str = "hud-linux-x86_64";
pub const MAGIC: &[u8] = b"\x7fELF";

/// Installata da un pacchetto: la aggiorna il sistema.
pub fn managed() -> bool { std::env::current_exe().is_ok_and(|p| ["/usr", "/opt", "/app", "/nix", "/snap"].iter().any(|d| p.starts_with(d))) }

/// Scarica via HTTPS; `load` riceve la percentuale, quando si conosce la misura.
pub fn fetch(host: &str, path: &str, load: impl Fn(u32)) -> Option<Vec<u8>> {
    let mut p = Command::new("curl").args(["-sSfL", "-i", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "10", "--max-time", "300", "-A", "minimal-rust-hud", "-H", "Accept:", "--suppress-connect-headers"]).arg(format!("https://{host}{path}"))
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let (mut s, mut b, mut all) = (p.stdout.take()?, vec![0u8; 32 << 10], vec![]);
    let mut whole = true;
    while let Ok(n) = s.read(&mut b) {
        if n == 0 { break }
        all.extend_from_slice(&b[..n]);
        if all.len() > MOST { whole = false; let _ = p.kill(); break }
        if let Some((from, Some(size))) = body(&all) { load(((all.len() - from) * 100 / size.max(1)).min(100) as u32) }
    }
    if !p.wait().ok()?.success() || !whole { return None }
    let (from, size) = body(&all)?;
    let out = all.split_off(from);
    size.is_none_or(|n| n == out.len()).then_some(out)
}
/// Dove finiscono le intestazioni (una serie per ogni rimando) e la misura dichiarata dall'ultima.
fn body(b: &[u8]) -> Option<(usize, Option<usize>)> {
    let (mut at, mut size) = (0, None);
    loop {
        if !b.get(at..)?.starts_with(b"HTTP/") { return (at > 0).then_some((at, size)) }
        let end = b[at..].windows(4).position(|w| w == b"\r\n\r\n")?;
        let head = String::from_utf8_lossy(&b[at..at + end]).to_lowercase();
        size = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
        at += end + 4;
        // Dopo un rimando seguono altre intestazioni; dopo la risposta buona comincia il contenuto.
        if head.split_whitespace().nth(1) == Some("200") { return Some((at, size)) }
    }
}

/// SHA-256.
pub fn sha256(data: &[u8]) -> Option<String> {
    // Parti decimali delle radici cubiche e quadrate dei primi 64 numeri primi.
    let primes: Vec<u128> = (2..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).take(64).collect();
    let root = |p: u128, cube: bool| { let (n, mut lo, mut hi) = (if cube { p << 96 } else { p << 64 }, 0u128, 1u128 << 40); while hi - lo > 1 { let m = (lo + hi) / 2; if (if cube { m * m * m } else { m * m }) <= n { lo = m } else { hi = m } } lo as u32 };
    let k: Vec<u32> = primes.iter().map(|p| root(*p, true)).collect();
    let mut h: [u32; 8] = std::array::from_fn(|i| root(primes[i], false));
    let mut tail = data[data.len() / 64 * 64..].to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 { tail.push(0) }
    tail.extend((data.len() as u64 * 8).to_be_bytes());
    for b in data.chunks_exact(64).chain(tail.chunks_exact(64)) {
        let mut w = [0u32; 64];
        for (x, c) in w.iter_mut().zip(b.chunks_exact(4)) { *x = u32::from_be_bytes([c[0], c[1], c[2], c[3]]) }
        for i in 16..64 {
            let (a, e) = (w[i - 15], w[i - 2]);
            w[i] = w[i - 16].wrapping_add(a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3).wrapping_add(w[i - 7]).wrapping_add(e.rotate_right(17) ^ e.rotate_right(19) ^ e >> 10);
        }
        let mut v = h;
        for i in 0..64 {
            let (a, e) = (v[0], v[4]);
            let t = v[7].wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25)).wrapping_add(e & v[5] ^ !e & v[6]).wrapping_add(k[i]).wrapping_add(w[i]);
            let u = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22)).wrapping_add(a & v[1] ^ a & v[2] ^ v[1] & v[2]);
            v = [t.wrapping_add(u), a, v[1], v[2], v[3].wrapping_add(t), e, v[5], v[6]];
        }
        for (x, y) in h.iter_mut().zip(v) { *x = x.wrapping_add(y) }
    }
    Some(h.iter().map(|x| format!("{x:08x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impronte_note() {
        assert_eq!(sha256(b"").unwrap(), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq").unwrap(), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        assert_eq!(sha256(&vec![b'a'; 1_000_000]).unwrap(), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }
    #[test]
    fn intestazioni() {
        let b = b"HTTP/2 302\r\ncontent-length: 0\r\nlocation: x\r\n\r\nHTTP/2 200\r\nContent-Length: 5\r\n\r\nHTTP/";
        assert_eq!(body(b), Some((b.len() - 5, Some(5))));
        assert_eq!((body(b"HTTP/2 200\r\n"), body(b"HTTP/1.1 200 OK\r\n\r\nciao"), body(b"")), (None, Some((19, None)), None));
    }
}
