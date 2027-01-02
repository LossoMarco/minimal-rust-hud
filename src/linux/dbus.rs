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
/// Un valore letto da una risposta: ciò che non serve si salta.
#[derive(Clone, PartialEq, Debug)]
pub enum Val { S(String), N(i64), L(Vec<Val>), D(Vec<(String, Val)>), Other }
impl Val {
    pub fn get(&self, k: &str) -> Option<&Val> { if let Val::D(d) = self { d.iter().find(|x| x.0 == k).map(|x| &x.1) } else { None } }
    pub fn num(&self) -> Option<i64> { if let Val::N(n) = self { Some(*n) } else { None } }
    /// Un testo, o un elenco di testi messi in fila.
    pub fn text(&self) -> String { match self { Val::S(s) => s.clone(), Val::L(v) => v.iter().map(Val::text).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "), _ => String::new() } }
}
/// Il primo tipo completo di una firma: `a{sv}`, `(ii)`, `as`…
fn first(s: &[u8]) -> Option<usize> {
    match s.first()? {
        b'a' => Some(1 + first(&s[1..])?),
        b'(' | b'{' => { let mut i = 1; while !matches!(s.get(i)?, b')' | b'}') { i += first(&s[i..])? } Some(i + 1) }
        _ => Some(1),
    }
}
struct Reader<'a> { b: &'a [u8], i: usize }
impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> { let r = self.b.get(self.i..self.i.checked_add(n)?)?; self.i += n; Some(r) }
    fn word(&mut self) -> Option<usize> { self.i = self.i.next_multiple_of(4); Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize) }
    fn string(&mut self, n: usize) -> Option<String> { let s = String::from_utf8_lossy(self.take(n)?).into_owned(); self.take(1)?; Some(s) }
    fn read(&mut self, sig: &[u8], deep: u32) -> Option<Val> {
        if deep > 16 { return None }
        Some(match sig.first()? {
            b's' | b'o' => { let n = self.word()?; Val::S(self.string(n)?) }
            b'g' => { let n = self.take(1)?[0] as usize; Val::S(self.string(n)?) }
            b'y' => Val::N(self.take(1)?[0] as i64),
            b'n' | b'q' => { self.i = self.i.next_multiple_of(2); Val::N(i16::from_le_bytes(self.take(2)?.try_into().ok()?) as i64) }
            b'b' | b'u' | b'i' | b'h' => Val::N(self.word()? as u32 as i32 as i64),
            b'x' | b't' => { self.i = self.i.next_multiple_of(8); Val::N(i64::from_le_bytes(self.take(8)?.try_into().ok()?)) }
            b'd' => { self.i = self.i.next_multiple_of(8); self.take(8)?; Val::Other }
            b'v' => { let n = self.take(1)?[0] as usize; let s = self.string(n)?; self.read(s.as_bytes(), deep + 1)? }
            b'a' => {
                let (n, of) = (self.word()?, &sig[1..1 + first(&sig[1..])?]);
                if matches!(of[0], b'(' | b'{' | b'x' | b't' | b'd') { self.i = self.i.next_multiple_of(8) }
                let end = self.i.checked_add(n).filter(|e| *e <= self.b.len())?;
                let (mut list, mut dict) = (vec![], vec![]);
                while self.i < end {
                    let from = self.i;
                    if of[0] == b'{' { self.i = self.i.next_multiple_of(8); let k = self.read(&of[1..2], deep + 1)?; dict.push((k.text(), self.read(&of[2..of.len() - 1], deep + 1)?)) } else { list.push(self.read(of, deep + 1)?) }
                    // Un elemento che non occupa niente non farebbe finire mai il giro.
                    if self.i == from { return None }
                }
                if of[0] == b'{' { Val::D(dict) } else { Val::L(list) }
            }
            b'(' => { self.i = self.i.next_multiple_of(8); let mut i = 1; while sig.get(i)? != &b')' { let n = first(&sig[i..])?; self.read(&sig[i..i + n], deep + 1)?; i += n } Val::Other }
            _ => return None,
        })
    }
}
/// Il primo valore di una risposta, di tipo `sig`.
pub fn value(b: &[u8], sig: &str) -> Option<Val> { Reader { b, i: 0 }.read(sig.as_bytes(), 0) }
pub fn number(b: Option<Vec<u8>>) -> Option<u32> { b?.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])) }
pub fn yes(b: Option<Vec<u8>>) -> bool { number(b) == Some(1) }
pub fn notify(title: &str, say: &str) {
    call("org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications", "Notify", &[Arg::S("Minimal Rust HUD"), Arg::U(0), Arg::S(""), Arg::S(title), Arg::S(say), Arg::NoTexts, Arg::NoHints, Arg::I(-1)]);
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// Un dizionario come quello con cui risponde Spotify; `None` è un valore di tipo strano, da saltare.
    pub fn dict(v: &[(&str, &str, Vec<u8>)]) -> Vec<u8> {
        let mut b = vec![0; 8];
        for (k, sig, x) in v { pad(&mut b, 8); text(&mut b, k); b.push(sig.len() as u8); b.extend(sig.as_bytes()); b.push(0); pad(&mut b, match sig.as_bytes()[0] { b'x' | b't' | b'd' | b'(' => 8, b's' | b'o' | b'a' | b'i' | b'u' | b'b' => 4, _ => 1 }); b.extend(x) }
        let n = b.len() as u32 - 8;
        b[..4].copy_from_slice(&n.to_le_bytes());
        b
    }
    pub fn txt(s: &str) -> Vec<u8> { let mut b = vec![]; text(&mut b, s); b }
    #[test]
    fn valori() {
        let b = dict(&[("PlaybackStatus", "s", txt("Playing")), ("Rate", "d", vec![0; 8]), ("Position", "x", 5_000_000i64.to_le_bytes().to_vec()), ("CanGoNext", "b", vec![1, 0, 0, 0]), ("Pair", "(yx)", [vec![1, 0, 0, 0, 0, 0, 0, 0], vec![7; 8]].concat())]);
        let v = value(&b, "a{sv}").unwrap();
        assert_eq!((v.get("PlaybackStatus").unwrap().text().as_str(), v.get("Position").unwrap().num(), v.get("CanGoNext").unwrap().num(), v.get("Pair"), v.get("altro")), ("Playing", Some(5_000_000), Some(1), Some(&Val::Other), None));
        // Risposte troncate o senza senso: niente valore, mai un blocco.
        for n in 0..b.len() { assert!(value(&b[..n], "a{sv}").is_none(), "{n}") }
        assert!(value(&b, "a{s").is_none() && value(&[255; 64], "a{sv}").is_none() && value(&[1, b'v', 0].repeat(40), "v").is_none() && value(&[8; 32], "a()").is_none());
        assert_eq!((first(b"a{sv}x"), first(b"(iias)s"), first(b"aas"), first(b"(i")), (Some(5), Some(6), Some(3), None));
    }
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
