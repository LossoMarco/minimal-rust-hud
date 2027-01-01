//! Icona accanto all'orologio, con il sistema che hanno quasi tutti gli ambienti: la nostra finestrella viene ospitata nella barra.
//! Dove manca (GNOME) si apre il pannello con la scorciatoia o riavviando il programma, e si esce da lì.
use super::{x::{self, X}, Point, Win};
use crate::{app, heed, icon, tray_menu, Note};
use std::cell::Cell;
use x11rb::{properties::WmSizeHints, protocol::{xproto::*, Event}, CURRENT_TIME};

thread_local!(static ICON: Cell<Win> = const { Cell::new(0) });
fn owner(x: &X) -> Option<Win> { let a = x.c.intern_atom(false, x.tray().as_bytes()).ok()?.reply().ok()?.atom; x.c.get_selection_owner(a).ok()?.reply().ok().map(|r| r.owner).filter(|w| *w != 0) }
/// Si presenta alla barra, se ce n'è una.
pub fn dock() {
    x::with(|x| {
        let Some(bar) = owner(x) else { return Ok(()) };
        if ICON.get() != 0 { x.c.destroy_window(ICON.get())?; }
        // La barra dice se vuole una finestra con trasparenza.
        let visual = x.longs(bar, x.c.intern_atom(false, b"_NET_SYSTEM_TRAY_VISUAL")?.reply()?.atom);
        let w = x.window([0, 0, 24, 24], false, visual.first().is_some_and(|v| x.is_clear(*v)), "Minimal Rust HUD")?;
        x.cards(w, x.a._XEMBED_INFO, &[0, 1]);
        // Senza una misura minima le barre fatte con GTK (XFCE, MATE, Cinnamon) ci danno un punto solo e l'icona non si vede.
        let mut hints = WmSizeHints::new();
        hints.min_size = Some((22, 22));
        hints.set_normal_hints(&x.c, w)?;
        x.point(w, x::ARROW);
        x.tell(bar, bar, x.a._NET_SYSTEM_TRAY_OPCODE, [CURRENT_TIME, 0, w, 0, 0]);
        ICON.set(w);
        Ok(())
    });
}
fn draw(w: Win) {
    let (wide, high) = super::size(w);
    let side = wide.min(high).clamp(8, 256);
    let Some(Ok(g)) = app(|a| icon(&a.res, side)) else { return };
    let at = Point { x: (wide - side) / 2, y: (high - side) / 2 };
    x::with(|x| {
        if x.c.get_geometry(w)?.reply()?.depth == 32 { x.put(w, &g, at, &[[0, 0, side, side]], true); return Ok(()) }
        // Senza trasparenza si lascia vedere lo sfondo della barra (1 = quello di chi ospita) e si disegnano solo le tessere.
        x.c.change_window_attributes(w, &ChangeWindowAttributesAux::new().background_pixmap(1u32))?.ignore_error();
        x.c.clear_area(false, w, 0, 0, 0, 0)?;
        x.put(w, &g, at, &x::full(&g), false);
        Ok(())
    });
}
/// `true` se il messaggio era per l'icona o per la barra.
pub fn event(e: &Event) -> bool {
    let w = ICON.get();
    match e {
        // È comparsa una barra nuova.
        Event::ClientMessage(m) if x::with(|x| Ok(m.type_ == x.a.MANAGER && m.window == x.root)) == Some(true) => { dock(); true }
        _ if w == 0 => false,
        Event::Expose(e) if e.window == w => { draw(w); true }
        Event::ConfigureNotify(c) if c.window == w => { draw(w); true }
        Event::ButtonPress(b) if b.event == w => { match b.detail { 1 => heed(Note::Open), 3 => tray_menu(), _ => {} } true }
        // La barra si è chiusa: senza di lei resterebbe una finestrella in mezzo allo schermo.
        Event::ReparentNotify(r) if r.window == w => { if x::with(|x| Ok(r.parent == x.root)) == Some(true) && x::with(|x| Ok(owner(x))).flatten().is_none() { x::with(|x| Ok(x.c.destroy_window(w)?.ignore_error())); ICON.set(0) } true }
        Event::DestroyNotify(d) if d.window == w => { ICON.set(0); true }
        _ => false,
    }
}
