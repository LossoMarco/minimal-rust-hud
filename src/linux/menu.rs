//! Un elenco sotto il mouse, disegnato con i colori del pannello.
use super::{x::{self, ARROW}, Point, Win, S};
use crate::{app, config::*, gfx::{Al, Font, Gfx}, ui};
use std::cell::RefCell;
use x11rb::{connection::Connection, protocol::{xproto::*, Event}, CURRENT_TIME};

const ROW: f32 = 34.0;
const PAD: f32 = 6.0;
struct Menu { w: Win, items: Vec<String>, on: Option<usize>, hot: Option<usize>, then: fn(usize), g: Gfx, scale: f32 }
thread_local!(static OPEN: RefCell<Option<Menu>> = const { RefCell::new(None) });

/// Mostra l'elenco, con il segno sulla voce in uso; `then` riceve quella scelta.
pub fn menu(_: Win, items: &[&str], on: Option<usize>, then: fn(usize)) {
    close();
    let Some(Ok(mut g)) = app(|a| Gfx::new(&a.res)) else { return };
    let (at, scale) = (x::with(|x| Ok(x.cursor())).unwrap_or_default(), super::dpi(0));
    let wide = items.iter().map(|s| g.width(s, Font::FMed, 15.0)).fold(0.0, f32::max) + 64.0;
    let (w, h) = ((wide * scale) as i32, ((items.len() as f32 * ROW + PAD * 2.0) * scale) as i32);
    let _ = g.begin(w, h, scale);
    let s = super::screen_at(at).unwrap_or_else(super::primary);
    let w = x::with(|x| {
        let (l, t) = (at.x.min(s.x + s.w - w).max(s.x), at.y.min(s.y + s.h - h).max(s.y));
        let id = x.window([l, t, w, h], true, false, "HUD")?;
        x.point(id, ARROW);
        x.c.map_window(id)?;
        // Mouse e tastiera vanno all'elenco finché non si sceglie o si preme altrove.
        x.c.grab_pointer(true, id, EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION, GrabMode::ASYNC, GrabMode::ASYNC, x11rb::NONE, x11rb::NONE, CURRENT_TIME)?;
        x.c.grab_keyboard(true, id, CURRENT_TIME, GrabMode::ASYNC, GrabMode::ASYNC)?;
        Ok(id)
    });
    let Some(w) = w else { return };
    OPEN.with(|m| *m.borrow_mut() = Some(Menu { w, items: items.iter().map(|s| s.to_string()).collect(), on, hot: None, then, g, scale }));
    draw();
}
pub fn window() -> Option<Win> { OPEN.with(|m| m.borrow().as_ref().map(|m| m.w)) }
fn close() { if let Some(m) = OPEN.with(|m| m.borrow_mut().take()) { x::with(|x| { x.c.ungrab_pointer(CURRENT_TIME)?; x.c.ungrab_keyboard(CURRENT_TIME)?; x.c.destroy_window(m.w)?; Ok(x.c.flush()?) }); } }
fn draw() {
    let Some(p) = app(|a| *a.cfg.palette()) else { return };
    OPEN.with(|m| if let Some(m) = &mut *m.borrow_mut() {
        let (w, h) = (m.g.w, m.g.h);
        if m.g.begin(w, h, m.scale).is_err() { return }
        let (g, lw, lh, ink) = (&m.g, w as f32 / m.scale, h as f32 / m.scale, ui::ink(p[BG]));
        g.rect(0.0, 0.0, lw, lh, p[BG]);
        g.outline(0.5, 0.5, lw - 1.0, lh - 1.0, 0.0, ink, 0.3, 1.0);
        for (i, s) in m.items.iter().enumerate() {
            let y = PAD + i as f32 * ROW;
            let hot = m.hot == Some(i);
            if hot { g.rect(4.0, y, lw - 8.0, ROW, p[FPS]) }
            let c = if hot { ui::ink(p[FPS]) } else { ink };
            if m.on == Some(i) { g.rrect(14.0, y + ROW / 2.0 - 4.0, 8.0, 8.0, 4.0, c, 1.0) }
            g.text(s, 34.0, y + 22.5, Font::FMed, 15.0, c, 1.0, Al::L);
        }
        let _ = g.end();
        super::blit(m.w, g, Point::default(), &[[0, 0, w, h]]);
    });
}
/// `true` se il messaggio era per l'elenco aperto.
pub fn event(e: &Event) -> bool {
    let Some((w, n, scale, size, hot, on)) = OPEN.with(|m| m.borrow().as_ref().map(|m| (m.w, m.items.len(), m.scale, (m.g.w, m.g.h), m.hot, m.on))) else { return false };
    let at = |x: i16, y: i16| (x >= 0 && (x as i32) < size.0 && y >= 0 && (y as i32) < size.1).then(|| ((y as f32 / scale - PAD) / ROW).floor()).filter(|i| *i >= 0.0 && (*i as usize) < n).map(|i| i as usize);
    let pick = |i: Option<usize>| { let then = OPEN.with(|m| m.borrow().as_ref().map(|m| m.then)); close(); if let (Some(i), Some(f)) = (i, then) { f(i) } };
    let heat = |i: Option<usize>| if i != hot { OPEN.with(|m| if let Some(m) = &mut *m.borrow_mut() { m.hot = i }); draw() };
    match e {
        Event::MotionNotify(m) if m.event == w => heat(at(m.event_x, m.event_y)),
        // Il clic che ha aperto l'elenco può finire sopra una voce: vale solo premere di nuovo.
        Event::ButtonPress(b) if b.event == w => if b.detail == 1 { pick(at(b.event_x, b.event_y)) } else if b.detail != 4 && b.detail != 5 { close() },
        Event::KeyPress(k) => match x::with(|x| Ok(x.keys.borrow().vk(k.detail))).flatten() {
            Some(0x26) => heat(Some(hot.or(on).map_or(n - 1, |i| (i + n - 1) % n))),
            Some(0x28) => heat(Some(hot.or(on).map_or(0, |i| (i + 1) % n))),
            Some(0x0D | 0x20) => pick(hot),
            Some(ESC) => close(),
            _ => {}
        },
        Event::Expose(x) if x.window == w => draw(),
        Event::KeyRelease(_) | Event::ButtonRelease(_) => {}
        _ => return false,
    }
    S.with(|s| s.at.set(None));
    true
}
