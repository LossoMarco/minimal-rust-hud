//! Un ping con le funzioni di Windows: non servono permessi.
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::IpHelper::*;

/// I pacchetti li segnala già ETW.
pub fn look() {}

pub struct Pinger(HANDLE);
impl Pinger {
    pub fn new() -> Option<Pinger> { unsafe { IcmpCreateFile() }.ok().map(Pinger) }
    /// Ritardo in ms, chi ha risposto e se è il server stesso: con `ttl` basso risponde un nodo a metà strada.
    pub fn ping(&self, ip: u32, ttl: u8, wait: u32) -> Option<(u32, u32, bool)> {
        let (opt, data, mut b) = (IP_OPTION_INFORMATION { Ttl: ttl, ..Default::default() }, [0u8; 32], [0u64; 32]);
        unsafe {
            if IcmpSendEcho(self.0, ip, data.as_ptr() as _, 32, Some(&opt), b.as_mut_ptr() as _, size_of_val(&b) as u32, wait) == 0 { return None }
            let r = (b.as_ptr() as *const ICMP_ECHO_REPLY).read();
            // 0 = risposta del server, 11013 = il nodo dove si esauriva il viaggio.
            match r.Status { 0 => Some((r.RoundTripTime, r.Address, true)), 11013 => Some((r.RoundTripTime, r.Address, false)), _ => None }
        }
    }
}
