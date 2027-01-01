//! Un ping senza permessi speciali, e con quali server parla il gioco secondo il kernel.
//! Dei collegamenti TCP si sa quanti pacchetti passano; di quelli UDP solo se ce n'è uno aperto verso un server.
use crate::{fps, net};
use std::{collections::{HashMap, HashSet}, mem::{size_of, zeroed}, sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex}, time::{Duration, Instant}};

static ON: AtomicBool = AtomicBool::new(false);
/// Pacchetti già visti di ogni collegamento TCP.
static SEEN: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);
pub fn follow(on: bool) { ON.store(on, Relaxed); *SEEN.lock().unwrap() = None }

/// Un giro al secondo: riferisce a `net` i pacchetti passati.
pub fn look() {
    if !ON.load(Relaxed) { return }
    let socks: HashSet<u32> = std::fs::read_dir(format!("/proc/{}/fd", fps::target())).into_iter().flatten().flatten().filter_map(|f| std::fs::read_link(f.path()).ok()?.to_str()?.strip_prefix("socket:[")?.strip_suffix(']')?.parse().ok()).collect();
    if socks.is_empty() { return }
    let udp = std::fs::read_to_string("/proc/net/udp").unwrap_or_default();
    // Una partita ne manda almeno tanti: bastano a riconoscerla, e un collegamento TCP molto attivo la supera.
    for ip in connected(&udp).into_iter().filter(|x| socks.contains(&x.0)).map(|x| x.1) { for _ in 0..10 { net::packet(ip, 0) } }
    let mut seen = SEEN.lock().unwrap();
    let old = seen.replace(HashMap::new());
    for (sock, ip, n) in tcp().into_iter().filter(|x| socks.contains(&x.0)) {
        if let Some(o) = old.as_ref().and_then(|o| o.get(&sock)) { for _ in 0..n.wrapping_sub(*o).min(500) { net::packet(ip, 0) } }
        if let Some(s) = &mut *seen { s.insert(sock, n); }
    }
}
/// Collegamenti UDP con un destinatario fisso: numero e indirizzo.
fn connected(s: &str) -> Vec<(u32, u32)> {
    s.lines().skip(1).filter_map(|l| {
        let w: Vec<&str> = l.split_whitespace().collect();
        let ip = u32::from_str_radix(w.get(2)?.split(':').next()?, 16).ok()?;
        (ip != 0 && *w.get(3)? == "01").then_some((w.get(9)?.parse().ok()?, ip))
    }).collect()
}
/// Collegamenti TCP aperti: numero, indirizzo, pacchetti nei due versi. Lo si chiede al kernel, come fa il comando `ss`.
fn tcp() -> Vec<(u32, u32, u32)> {
    let mut out = vec![];
    unsafe {
        let s = libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, libc::NETLINK_INET_DIAG);
        if s < 0 { return out }
        // Lunghezza, tipo, opzioni (domanda, elenco intero), due numeri; poi IPv4, TCP, dettagli, solo collegamenti aperti.
        let mut q = vec![];
        q.extend(72u32.to_ne_bytes()); q.extend(20u16.to_ne_bytes()); q.extend(0x301u16.to_ne_bytes()); q.extend([0; 8]);
        q.extend([libc::AF_INET as u8, libc::IPPROTO_TCP as u8, 2, 0]); q.extend(2u32.to_ne_bytes()); q.extend([0; 48]);
        let wait = libc::timeval { tv_sec: 0, tv_usec: 200_000 };
        libc::setsockopt(s, libc::SOL_SOCKET, libc::SO_RCVTIMEO, &wait as *const _ as _, size_of::<libc::timeval>() as u32);
        if libc::send(s, q.as_ptr() as _, q.len(), 0) == q.len() as isize {
            let mut b = vec![0u8; 64 << 10];
            loop {
                let n = libc::recv(s, b.as_mut_ptr() as _, b.len(), 0);
                if n <= 0 || !diag(&b[..n as usize], &mut out) { break }
            }
        }
        libc::close(s);
    }
    out
}
/// Legge una risposta; `false` quando l'elenco è finito.
fn diag(mut b: &[u8], out: &mut Vec<(u32, u32, u32)>) -> bool {
    let word = |b: &[u8], i: usize| b.get(i..i + 4).map(|b| u32::from_ne_bytes([b[0], b[1], b[2], b[3]]));
    let half = |b: &[u8], i: usize| b.get(i..i + 2).map(|b| u16::from_ne_bytes([b[0], b[1]]) as usize);
    while let (Some(len), Some(kind)) = (word(b, 0), half(b, 4)) {
        let len = len as usize;
        if kind != 20 || len < 88 || len > b.len() { return false }
        let (m, mut at) = (&b[16..len], 72);
        let (ip, sock) = (word(m, 24).unwrap_or(0), word(m, 68).unwrap_or(0));
        while let (Some(l), Some(t)) = (half(m, at), half(m, at + 2)) {
            if l < 4 { break }
            // I due contatori stanno in fondo ai dettagli, da quando esistono.
            if t == 2 && l >= 4 + 144 { if let (Some(a), Some(b)) = (word(m, at + 4 + 136), word(m, at + 4 + 140)) { out.push((sock, ip, a.wrapping_add(b))) } }
            at += l.next_multiple_of(4);
        }
        b = &b[len.next_multiple_of(4).min(b.len())..];
    }
    true
}

pub struct Pinger { s: i32, seq: std::cell::Cell<u16> }
impl Pinger {
    pub fn new() -> Option<Pinger> {
        unsafe {
            let s = libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK, libc::IPPROTO_ICMP);
            if s < 0 { return None }
            let on = 1i32;
            libc::setsockopt(s, libc::IPPROTO_IP, libc::IP_RECVERR, &on as *const _ as _, 4);
            Some(Pinger { s, seq: Default::default() })
        }
    }
    /// Ritardo in ms, chi ha risposto e se è il server stesso: con `ttl` basso risponde un nodo a metà strada.
    pub fn ping(&self, ip: u32, ttl: u8, wait: u32) -> Option<(u32, u32, bool)> {
        unsafe {
            let hops = ttl as i32;
            libc::setsockopt(self.s, libc::IPPROTO_IP, libc::IP_TTL, &hops as *const _ as _, 4);
            self.seq.set(self.seq.get().wrapping_add(1));
            let seq = self.seq.get().to_be_bytes();
            let mut to: libc::sockaddr_in = zeroed();
            (to.sin_family, to.sin_addr.s_addr) = (libc::AF_INET as u16, ip);
            // Il kernel aggiunge da sé numero del programma e controllo.
            let mut m = [0u8; 40];
            (m[0], m[6], m[7]) = (8, seq[0], seq[1]);
            let t0 = Instant::now();
            let send = || libc::sendto(self.s, m.as_ptr() as _, m.len(), 0, &to as *const _ as _, size_of::<libc::sockaddr_in>() as u32);
            // Un errore rimasto da un ping precedente fa fallire il primo invio.
            if send() < 0 && send() < 0 { return None }
            let end = t0 + Duration::from_millis(wait as u64);
            loop {
                let left = end.saturating_duration_since(Instant::now()).as_micros().div_ceil(1000) as i32;
                let mut p = libc::pollfd { fd: self.s, events: libc::POLLIN, revents: 0 };
                if left == 0 || libc::poll(&mut p, 1, left) <= 0 { return None }
                let ms = (t0.elapsed().as_micros() as f32 / 1000.0).round() as u32;
                let mut b = [0u8; 128];
                if libc::recv(self.s, b.as_mut_ptr() as _, b.len(), libc::MSG_DONTWAIT) >= 8 && b[0] == 0 && b[6..8] == seq { return Some((ms, ip, true)) }
                // Le risposte dei nodi a metà strada arrivano come errori, con il loro indirizzo.
                let (mut from, mut ctl) = (zeroed::<libc::sockaddr_in>(), [0u64; 32]);
                let mut io = libc::iovec { iov_base: b.as_mut_ptr() as _, iov_len: b.len() };
                let mut h: libc::msghdr = zeroed();
                (h.msg_name, h.msg_namelen, h.msg_iov, h.msg_iovlen) = (&mut from as *mut _ as _, size_of::<libc::sockaddr_in>() as u32, &mut io, 1);
                (h.msg_control, h.msg_controllen) = (ctl.as_mut_ptr() as _, size_of_val(&ctl) as _);
                if libc::recvmsg(self.s, &mut h, libc::MSG_ERRQUEUE | libc::MSG_DONTWAIT) < 8 || b[6..8] != seq { continue }
                let mut c = libc::CMSG_FIRSTHDR(&h);
                while !c.is_null() {
                    if (*c).cmsg_level == libc::IPPROTO_IP && (*c).cmsg_type == libc::IP_RECVERR {
                        let e = libc::CMSG_DATA(c) as *const libc::sock_extended_err;
                        let who = (libc::SO_EE_OFFENDER(e) as *const libc::sockaddr_in).read_unaligned().sin_addr.s_addr;
                        // 11 = il viaggio si è esaurito lì.
                        return ((*e).ee_type == 11).then_some((ms, who, false));
                    }
                    c = libc::CMSG_NXTHDR(&h, c);
                }
            }
        }
    }
}
impl Drop for Pinger { fn drop(&mut self) { unsafe { libc::close(self.s); } } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collegamenti() {
        let s = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode ref pointer drops\n  1: 0F02000A:0044 0202000A:0043 01 00000000:00000000 00:00000000 00000000   997        0 2901 2 0 0\n  2: 00000000:14E9 00000000:0000 07 00000000:00000000 00:00000000 00000000   0        0 77 2 0 0\n";
        assert_eq!(connected(s), vec![(2901, u32::from_ne_bytes([10, 0, 2, 2]))]);
        let mut out = vec![];
        assert!(!diag(&[16, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &mut out) && out.is_empty());
    }
    /// Un collegamento vero, con questo stesso programma ai due capi.
    #[test]
    fn pacchetti_veri() {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut a = std::net::TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let mut b = l.accept().unwrap().0;
        for _ in 0..20 { a.write_all(b"ciao").unwrap(); b.read_exact(&mut [0; 4]).unwrap() }
        assert!(tcp().iter().any(|t| t.1 == u32::from_ne_bytes([127, 0, 0, 1]) && t.2 >= 20), "{:?}", tcp());
        if let Some(p) = Pinger::new() { let r = p.ping(u32::from_ne_bytes([127, 0, 0, 1]), 64, 500).unwrap(); assert!(r.0 < 50 && r.2) }
    }
}
