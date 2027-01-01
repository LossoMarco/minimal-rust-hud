//! Il minimo di D-Bus che serve: domande all'ambiente grafico (è bloccato? qualcuno tiene acceso lo schermo?) e notifiche.
use std::{cell::RefCell, io::{Read, Write}, os::{linux::net::SocketAddrExt, unix::net::{SocketAddr, UnixStream}}, time::{Duration, Instant}};

pub enum Arg<'a> { S(&'a str), U(u32), I(i32), /// Elenco di testi vuoto.
    NoTexts, /// Dizionario vuoto.
    NoHints }
struct Bus { s: UnixStream, serial: u32 }
thread_local!(static BUS: RefCell<Option<Bus>> = const { RefCell::new(None) });

fn pad(b: &mut Vec<u8>, n: usize) { while b.len() % n != 0 { b.push(0) } }
fn text(b: &mut Vec<u8>, s: &str) { pad(b, 4); b.extend((s.len() as u32).to_le_bytes()); b.extend(s.as_bytes()); b.push(0) }
/// Una chiamata: intestazione e contenuto, tutto allineato come vuole il protocollo.
fn message(serial: u32, to: &str, path: &str, face: &str, name: &str, args: &[Arg]) -> Vec<u8> {
    let (mut sig, mut body) = (String::new(), vec![]);
    for a in args {
        match a {
            Arg::S(s) => { sig.push('s'); text(&mut body, s) }
            Arg::U(v) => { sig.push('u'); pad(&mut body, 4); body.extend(v.to_le_bytes()) }
            Arg::I(v) => { sig.push('i'); pad(&mut body, 4); body.extend(v.to_le_bytes()) }
            Arg::NoTexts => { sig.push_str("as"); pad(&mut body, 4); body.extend([0; 4]) }
            Arg::NoHints => { sig.push_str("a{sv}"); pad(&mut body, 4); body.extend([0; 4]); pad(&mut body, 8) }
        }
    }
    // 1 = chiamata; 2 = non avviare programmi per rispondere.
    let mut m = vec![b'l', 1, 2, 1];
    m.extend((body.len() as u32).to_le_bytes()); m.extend(serial.to_le_bytes()); m.extend([0; 4]);
    for (code, kind, v) in [(1, 'o', path), (2, 's', face), (3, 's', name), (6, 's', to)] { pad(&mut m, 8); m.extend([code, 1, kind as u8, 0]); text(&mut m, v) }
    if !sig.is_empty() { pad(&mut m, 8); m.extend([8, 1, b'g', 0, sig.len() as u8]); m.extend(sig.as_bytes()); m.push(0) }
    let n = m.len() as u32 - 16;
    m[12..16].copy_from_slice(&n.to_le_bytes());
    pad(&mut m, 8);
    m.extend(body);
    m
}
impl Bus {
    fn open() -> Option<Bus> {
        let a = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_else(|_| format!("unix:path=/run/user/{}/bus", unsafe { libc::getuid() }));
        let s = a.split(';').find_map(|a| {
            let p = a.strip_prefix("unix:")?.split(',').find_map(|p| p.split_once('=').filter(|x| x.0 == "path" || x.0 == "abstract"))?;
            if p.0 == "path" { UnixStream::connect(p.1).ok() } else { UnixStream::connect_addr(&SocketAddr::from_abstract_name(p.1).ok()?).ok() }
        })?;
        s.set_read_timeout(Some(Duration::from_millis(400))).ok()?;
        s.set_write_timeout(Some(Duration::from_millis(400))).ok()?;
        let mut b = Bus { s, serial: 0 };
        let uid: String = unsafe { libc::getuid() }.to_string().bytes().map(|b| format!("{b:02x}")).collect();
        b.s.write_all(format!("\0AUTH EXTERNAL {uid}\r\n").as_bytes()).ok()?;
        let (mut line, mut c) = (vec![], [0]);
        while !line.ends_with(b"\r\n") && line.len() < 400 { b.s.read_exact(&mut c).ok()?; line.push(c[0]) }
        if !line.starts_with(b"OK") { return None }
        b.s.write_all(b"BEGIN\r\n").ok()?;
        b.call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello", &[]).ok()??;
        Some(b)
    }
    /// Il contenuto della risposta; `Ok(None)` se il servizio non c'è o rifiuta, `Err` se il collegamento è caduto.
    fn call(&mut self, to: &str, path: &str, face: &str, name: &str, args: &[Arg]) -> Result<Option<Vec<u8>>, ()> {
        self.serial += 1;
        self.s.write_all(&message(self.serial, to, path, face, name, args)).map_err(|_| ())?;
        let end = Instant::now() + Duration::from_millis(800);
        // In mezzo possono arrivare avvisi che non c'entrano.
        while Instant::now() < end {
            let mut h = [0u8; 16];
            self.s.read_exact(&mut h).map_err(|_| ())?;
            let n = |i: usize| u32::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3]]) as usize;
            let (body, fields) = (n(4), n(12).next_multiple_of(8));
            if h[0] != b'l' || body > 1 << 20 || fields > 1 << 16 { return Err(()) }
            let mut b = vec![0; fields + body];
            self.s.read_exact(&mut b).map_err(|_| ())?;
            if matches!(h[1], 2 | 3) && answers(&b[..fields]) == Some(self.serial) { return Ok((h[1] == 2).then(|| b.split_off(fields))) }
        }
        Err(())
    }
}
/// A quale chiamata risponde un messaggio: il campo numero 5 dell'intestazione.
fn answers(f: &[u8]) -> Option<u32> {
    let (mut i, word) = (0, |i: usize| f.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])));
    while i + 4 < f.len() {
        let (code, kind) = (f[i], f[i + 2]);
        i += 4;
        match kind {
            b'u' => { if code == 5 { return word(i) } i += 4 }
            b's' | b'o' => i += 4 + word(i)? as usize + 1,
            b'g' => i += 1 + *f.get(i)? as usize + 1,
            _ => return None,
        }
        i = i.next_multiple_of(8);
    }
    None
}
pub fn call(to: &str, path: &str, face: &str, name: &str, args: &[Arg]) -> Option<Vec<u8>> {
    BUS.with(|b| {
        let mut b = b.borrow_mut();
        if b.is_none() { *b = Bus::open() }
        let r = b.as_mut()?.call(to, path, face, name, args);
        if r.is_err() { *b = None }
        r.ok()?
    })
}
pub fn number(b: Option<Vec<u8>>) -> Option<u32> { b?.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])) }
pub fn yes(b: Option<Vec<u8>>) -> bool { number(b) == Some(1) }
pub fn notify(title: &str, say: &str) {
    call("org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications", "Notify", &[Arg::S("Minimal Rust HUD"), Arg::U(0), Arg::S(""), Arg::S(title), Arg::S(say), Arg::NoTexts, Arg::NoHints, Arg::I(-1)]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn messaggi() {
        let m = message(7, "a.b", "/c", "d.e", "Fai", &[Arg::S("x"), Arg::U(5), Arg::NoHints]);
        let n = |i: usize| u32::from_le_bytes(m[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!((n(4), n(8), m.len()), (16, 7, 16 + n(12).next_multiple_of(8) + 16));
        assert_eq!(&m[m.len() - 16..], &[1, 0, 0, 0, b'x', 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0]);
        // Firma e mittente prima del numero della chiamata.
        let mut f = vec![8, 1, b'g', 0, 1, b'b', 0, 0];
        f.extend([6, 1, b's', 0, 2, 0, 0, 0, b':', b'1', 0, 0, 0, 0, 0, 0]); f.extend([5, 1, b'u', 0, 9, 0, 0, 0]);
        assert_eq!((answers(&f), answers(&f[..16]), answers(&[])), (Some(9), None, None));
    }
}
