//! Appunti: in X11 chi copia un'immagine la tiene e la consegna a chi la incolla.
use super::{x, Result, Win};
use crate::gfx::Gfx;
use std::cell::RefCell;
use x11rb::{protocol::{xproto::*, Event}, wrapper::ConnectionExt as _, CURRENT_TIME};

thread_local!(static PNG: RefCell<Vec<u8>> = const { RefCell::new(vec![]) });

pub fn copy(w: Win, g: &Gfx) -> Result<()> {
    PNG.with(|p| *p.borrow_mut() = png(g.w as u32, g.h as u32, g.pixels()));
    x::with(|x| { x.c.set_selection_owner(w, x.a.CLIPBOARD, CURRENT_TIME)?; Ok(x.c.get_selection_owner(x.a.CLIPBOARD)?.reply()?.owner == w) }).filter(|ok| *ok).map(|_| ()).ok_or_else(|| "appunti occupati".into())
}
/// Risponde a chi incolla; `true` se il messaggio riguardava gli appunti.
pub fn event(e: &Event) -> bool {
    match e {
        Event::SelectionRequest(r) => {
            x::with(|x| {
                let p = if r.property == 0 { r.target } else { r.property };
                let ok = PNG.with(|d| -> Result<bool> {
                    let d = d.borrow();
                    Ok(if r.target == x.a.TARGETS { x.c.change_property32(PropMode::REPLACE, r.requestor, p, AtomEnum::ATOM, &[x.a.TARGETS, x.a.png])?; true }
                    else if r.target == x.a.png && !d.is_empty() && d.len() + 64 < x11rb::connection::RequestConnection::maximum_request_bytes(&x.c) { x.c.change_property8(PropMode::REPLACE, r.requestor, p, x.a.png, &d)?; true }
                    else { false })
                })?;
                x.c.send_event(false, r.requestor, EventMask::NO_EVENT, SelectionNotifyEvent { response_type: SELECTION_NOTIFY_EVENT, sequence: 0, time: r.time, requestor: r.requestor, selection: r.selection, target: r.target, property: if ok { p } else { 0 } })?;
                Ok(())
            });
            true
        }
        Event::SelectionClear(c) => { if x::with(|x| Ok(c.selection == x.a.CLIPBOARD)) == Some(true) { PNG.with(|p| *p.borrow_mut() = vec![]) } true }
        _ => false,
    }
}

/// Un PNG da punti blu-verde-rosso. Le righe uguali e i tratti di un solo colore occupano poco: basta riconoscere le ripetizioni.
fn png(w: u32, h: u32, px: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w as usize * 3 + 1) * h as usize);
    for row in px.chunks_exact(w as usize * 4) { raw.push(0); for p in row.chunks_exact(4) { raw.extend([p[2], p[1], p[0]]) } }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        out.extend((data.len() as u32).to_be_bytes());
        let from = out.len();
        out.extend(kind); out.extend(data);
        let c = crc(&out[from..]);
        out.extend(c.to_be_bytes());
    };
    let mut head = [w.to_be_bytes(), h.to_be_bytes()].concat();
    head.extend([8, 2, 0, 0, 0]);
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &pack(&raw, w as usize * 3 + 1));
    chunk(b"IEND", &[]);
    out
}
fn crc(b: &[u8]) -> u32 { !b.iter().fold(!0u32, |c, b| (0..8).fold(c ^ *b as u32, |c, _| if c & 1 != 0 { c >> 1 ^ 0xedb88320 } else { c >> 1 })) }
/// Compressione "deflate" con i codici fissi; cerca ripetizioni solo un punto prima e una riga sopra.
fn pack(raw: &[u8], row: usize) -> Vec<u8> {
    let (mut out, mut acc, mut n) = (vec![0x78, 0x01], 0u64, 0u32);
    let mut put = |v: u32, k: u32, out: &mut Vec<u8>| { acc |= (v as u64) << n; n += k; while n >= 8 { out.push(acc as u8); acc >>= 8; n -= 8 } };
    // I codici si scrivono dal bit più alto, tutto il resto dal più basso.
    let code = |s: u32| -> (u32, u32) { let (c, k) = match s { 0..=143 => (0x30 + s, 8), 144..=255 => (0x190 + s - 144, 9), 256..=279 => (s - 256, 7), _ => (0xC0 + s - 280, 8) }; (c.reverse_bits() >> (32 - k), k) };
    // Distanza come codice, bit in più e loro valore.
    let dist = |d: u32| -> (u32, u32, u32) { if d < 5 { return (d - 1, 0, 0) } let b = 31 - (d - 1).leading_zeros(); let hi = (d - 1) >> (b - 1) & 1; (b * 2 + hi, b - 1, (d - 1) & ((1 << (b - 1)) - 1)) };
    put(1, 1, &mut out); put(1, 2, &mut out);
    let mut i = 0;
    while i < raw.len() {
        let run = |d: usize| if d > i { 0 } else { raw[i..].iter().zip(&raw[i - d..]).take(258).take_while(|(a, b)| a == b).count() };
        let (len, d) = [(run(3), 3), (if row <= 32_768 { run(row) } else { 0 }, row)].into_iter().max_by_key(|x| x.0).unwrap_or((0, 0));
        if len < 4 { let (c, k) = code(raw[i] as u32); put(c, k, &mut out); i += 1; continue }
        let l = len as u32;
        let (s, extra, v) = if l == 258 { (285, 0, 0) } else if l < 11 { (254 + l, 0, 0) } else { let b = 31 - (l - 3).leading_zeros(); (257 + (b - 1) * 4 + ((l - 3) >> (b - 2) & 3), b - 2, (l - 3) & ((1 << (b - 2)) - 1)) };
        let (c, k) = code(s);
        put(c, k, &mut out); put(v, extra, &mut out);
        let (s, extra, v) = dist(d as u32);
        put(s.reverse_bits() >> 27, 5, &mut out); put(v, extra, &mut out);
        i += len;
    }
    let (c, k) = code(256);
    put(c, k, &mut out); put(0, 7, &mut out);
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), x| { let a = (a + *x as u32) % 65_521; (a, (b + a) % 65_521) });
    out.extend((b << 16 | a).to_be_bytes());
    out
}
