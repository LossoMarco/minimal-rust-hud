//! Tasti: le impostazioni usano i codici di Windows, X11 i suoi. Qui si passa dagli uni agli altri.
use super::x::X;
use crate::config::{Key, ALT, CTRL, SHIFT};
use std::error::Error;
use x11rb::{connection::Connection, protocol::xproto::*, rust_connection::RustConnection};

/// Codice di Windows, simbolo di X11, nome mostrato.
const NAMED: [(u32, u32, &str); 33] = [
    (0x08, 0xff08, "Backspace"), (0x09, 0xff09, "Tab"), (0x0D, 0xff0d, "Enter"), (0x13, 0xff13, "Pause"), (0x1B, 0xff1b, "Esc"), (0x20, 0x20, "Space"), (0x21, 0xff55, "PgUp"), (0x22, 0xff56, "PgDn"), (0x23, 0xff57, "End"), (0x24, 0xff50, "Home"),
    (0x25, 0xff51, "←"), (0x26, 0xff52, "↑"), (0x27, 0xff53, "→"), (0x28, 0xff54, "↓"), (0x2C, 0xff61, "Print"), (0x2D, 0xff63, "Ins"), (0x2E, 0xffff, "Del"), (0x60, 0xffb0, "Num 0"), (0x61, 0xffb1, "Num 1"), (0x62, 0xffb2, "Num 2"), (0x63, 0xffb3, "Num 3"),
    (0x64, 0xffb4, "Num 4"), (0x65, 0xffb5, "Num 5"), (0x66, 0xffb6, "Num 6"), (0x67, 0xffb7, "Num 7"), (0x68, 0xffb8, "Num 8"), (0x69, 0xffb9, "Num 9"), (0x6A, 0xffaa, "Num *"), (0x6B, 0xffab, "Num +"), (0x6D, 0xffad, "Num -"), (0x6F, 0xffaf, "Num /"),
    (0xBC, 0x2c, ","), (0xBE, 0x2e, "."),
];
pub fn name(vk: u32) -> Option<String> { NAMED.iter().find(|k| k.0 == vk).map(|k| k.2.to_string()) }
fn from_sym(s: u32) -> Option<u32> {
    match s {
        0x30..=0x39 | 0x41..=0x5A => Some(s),
        0x61..=0x7A => Some(s - 0x20),
        0xffbe..=0xffd5 => Some(s - 0xffbe + 0x70),
        0xff8d => Some(0x0D),
        // Maiusc+Tab ha un simbolo suo.
        0xfe20 => Some(0x09),
        _ => NAMED.iter().find(|k| k.1 == s).map(|k| k.0),
    }
}

/// Tabella dei simboli di ogni tasto.
#[derive(Default)]
pub struct Keys { first: u8, per: usize, syms: Vec<u32>, pub mods: u32, grabbed: Vec<(usize, u8, u16)>, last: (u8, u32) }
impl Keys {
    pub fn load(&mut self, c: &RustConnection) -> Result<(), Box<dyn Error>> {
        let (lo, hi) = (c.setup().min_keycode, c.setup().max_keycode);
        let r = c.get_keyboard_mapping(lo, hi - lo + 1)?.reply()?;
        (self.first, self.per, self.syms) = (lo, r.keysyms_per_keycode as usize, r.keysyms);
        Ok(())
    }
    /// Codice di Windows di un tasto. Con alfabeti non latini vale la lettera latina dello stesso tasto.
    pub fn vk(&self, code: u8) -> Option<u32> { self.syms.chunks_exact(self.per.max(1)).nth(code.checked_sub(self.first)? as usize)?.iter().find_map(|s| from_sym(*s)) }
    /// Volume, pausa, brano precedente e successivo.
    pub fn media(&self, code: u8) -> bool { code.checked_sub(self.first).and_then(|i| self.syms.chunks_exact(self.per.max(1)).nth(i as usize)).is_some_and(|r| r.iter().any(|s| (0x1008_ff11..=0x1008_ff17).contains(s) || *s == 0x1008_ff31)) }
    fn code(&self, vk: u32) -> Option<u8> {
        let rows = || self.syms.chunks_exact(self.per.max(1)).enumerate();
        // Prima chi ha il tasto senza combinazioni, poi chiunque lo abbia.
        rows().find(|(_, r)| r.first().is_some_and(|s| from_sym(*s) == Some(vk))).or_else(|| rows().find(|(_, r)| r.iter().any(|s| from_sym(*s) == Some(vk)))).map(|(i, _)| self.first + i as u8)
    }
    /// Alt, Ctrl e Maiusc di un evento.
    pub fn held(s: KeyButMask) -> u32 { (if s.contains(KeyButMask::MOD1) { ALT } else { 0 }) | (if s.contains(KeyButMask::CONTROL) { CTRL } else { 0 }) | (if s.contains(KeyButMask::SHIFT) { SHIFT } else { 0 }) }
    /// Tasto lasciato: se riparte nello stesso istante è la ripetizione automatica.
    pub fn up(&mut self, e: &KeyReleaseEvent) { self.last = (e.detail, e.time) }
    pub fn repeated(&self, e: &KeyPressEvent) -> bool { self.last == (e.detail, e.time) }
    /// Quale comando corrisponde a un tasto premuto ovunque.
    pub fn hotkey(&self, e: &KeyPressEvent) -> Option<usize> {
        let m = u16::from(e.state) & u16::from(ModMask::M1 | ModMask::CONTROL | ModMask::SHIFT);
        self.grabbed.iter().find(|g| g.1 == e.detail && g.2 == m).map(|g| g.0)
    }
}
/// Bloc Maiusc e Bloc Num contano come modificatori: la scorciatoia si chiede in tutti i modi.
fn locks() -> [ModMask; 4] { [ModMask::default(), ModMask::LOCK, ModMask::M2, ModMask::LOCK | ModMask::M2] }
pub fn bind(x: &X, i: usize, (m, vk): Key) -> Result<bool, Box<dyn Error>> {
    let Some(code) = x.keys.borrow().code(vk) else { return Ok(false) };
    let mut mods = ModMask::default();
    for (b, k) in [(ALT, ModMask::M1), (CTRL, ModMask::CONTROL), (SHIFT, ModMask::SHIFT)] { if m & b != 0 { mods |= k } }
    let mut ok = true;
    for l in locks() { ok &= x.c.grab_key(true, x.root, mods | l, code, GrabMode::ASYNC, GrabMode::ASYNC)?.check().is_ok() }
    x.keys.borrow_mut().grabbed.push((i, code, mods.into()));
    if !ok { unbind(x, i) }
    Ok(ok)
}
pub fn unbind(x: &X, i: usize) {
    let mut k = x.keys.borrow_mut();
    for (_, code, m) in k.grabbed.iter().filter(|g| g.0 == i) { for l in locks() { let _ = x.c.ungrab_key(*code, x.root, ModMask::from(*m) | l); } }
    k.grabbed.retain(|g| g.0 != i);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simboli() {
        for (vk, sym, _) in NAMED { assert_eq!(from_sym(sym), Some(vk)) }
        assert_eq!((from_sym(0x74), from_sym(0xffc9), from_sym(0x6c1), name(0x2D).as_deref()), (Some(0x54), Some(0x7B), None, Some("Ins")));
        // Tastiera russa: la prima colonna è cirillica, la lettera latina sta nelle altre.
        let k = Keys { first: 8, per: 4, syms: vec![0x6c1, 0x6e1, 0x66, 0x46, 0x31, 0x21, 0x31, 0x21], ..Default::default() };
        assert_eq!((k.vk(8), k.vk(9), k.vk(7), k.code(0x46), k.code(0x31), k.code(0x54)), (Some(0x46), Some(0x31), None, Some(8), Some(9), None));
    }
}
