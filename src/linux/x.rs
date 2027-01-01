//! Collegamento con il server grafico X11: finestre, immagini, tasti. Con Wayland risponde XWayland, che parla la stessa lingua.
use super::{Point, Rect, Win};
use crate::gfx::Gfx;
use std::{cell::{Cell, OnceCell, RefCell}, collections::VecDeque, error::Error};
use x11rb::{connection::{Connection, RequestConnection}, protocol::{dpms::ConnectionExt as _, randr::ConnectionExt as _, res::ConnectionExt as _, screensaver::ConnectionExt as _, shape::{self, ConnectionExt as _}, xproto::*, Event}, rust_connection::RustConnection, wrapper::ConnectionExt as _, COPY_DEPTH_FROM_PARENT};

x11rb::atom_manager! {
    pub Atoms: AtomsCookie {
        UTF8_STRING, WM_PROTOCOLS, WM_DELETE_WINDOW, WM_STATE, CLIPBOARD, TARGETS, _HUD_PRIMA: b"_MINIMAL_RUST_HUD", png: b"image/png",
        _NET_ACTIVE_WINDOW, _NET_WM_NAME, _NET_WM_PID, _NET_WM_ICON, _NET_WM_STATE, _NET_WM_STATE_HIDDEN, _NET_WM_STATE_ABOVE, _NET_WM_STATE_FULLSCREEN, _NET_WM_STATE_SKIP_TASKBAR, _NET_WM_USER_TIME,
        _NET_WM_WINDOW_TYPE, _NET_WM_WINDOW_TYPE_NOTIFICATION, _NET_WM_WINDOW_TYPE_NORMAL, _NET_WM_BYPASS_COMPOSITOR, GAMESCOPE_EXTERNAL_OVERLAY,
        _NET_SYSTEM_TRAY_OPCODE, MANAGER, _XEMBED, _XEMBED_INFO,
    }
}

/// Uno schermo collegato.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mon { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

pub struct X {
    pub c: RustConnection, pub root: Win, pub a: Atoms, screen: usize,
    /// Aspetto con trasparenza (numero e tavola dei colori) e penne per disegnare con e senza.
    clear: Option<(u32, u32)>, pens: (Gcontext, Cell<Gcontext>),
    mons: RefCell<Vec<Mon>>, pub dpi: f32,
    /// C'è chi mescola le finestre trasparenti? Senza, il vuoto attorno alla HUD sarebbe nero.
    blend: Cell<bool>, when: Cell<Option<std::time::Instant>>,
    /// Dove sta la HUD e quanto è grande.
    place: Cell<[i32; 4]>,
    pub keys: RefCell<super::keys::Keys>,
    cursors: [Cursor; 4],
    pub queue: RefCell<VecDeque<Event>>,
}
pub const ARROW: usize = 0;
pub const HAND: usize = 1;
const MOVE: usize = 2;
pub const NONE: usize = 3;

thread_local!(static X11: OnceCell<Option<X>> = const { OnceCell::new() });
/// Il collegamento, aperto la prima volta che serve; `None` se non c'è nessun server.
pub fn with<R>(f: impl FnOnce(&X) -> Result<R, Box<dyn Error>>) -> Option<R> {
    X11.with(|x| x.get_or_init(|| X::new().inspect_err(|e| eprintln!("hud: X11: {e}")).ok()).as_ref().and_then(|x| f(x).ok()))
}

impl X {
    fn new() -> Result<X, Box<dyn Error>> {
        let (c, screen) = RustConnection::connect(None)?;
        let s = &c.setup().roots[screen];
        let (root, depth) = (s.root, s.root_depth);
        let clear = s.allowed_depths.iter().find(|d| d.depth == 32).and_then(|d| d.visuals.iter().find(|v| v.class == VisualClass::TRUE_COLOR && v.red_mask == 0xff0000)).map(|v| v.visual_id);
        let a = Atoms::new(&c)?.reply()?;
        let clear = match clear { Some(v) => { let m = c.generate_id()?; c.create_colormap(ColormapAlloc::NONE, m, root, v)?.check()?; Some((v, m)) } None => None };
        let pen = c.generate_id()?;
        c.create_gc(pen, root, &CreateGCAux::new().graphics_exposures(0))?;
        c.change_window_attributes(root, &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY))?;
        // Non tutti i server hanno tutto: a ciò che manca si rinuncia quando serve.
        let _ = c.randr_query_version(1, 5).map(|r| r.reply());
        let _ = c.randr_select_input(root, x11rb::protocol::randr::NotifyMask::SCREEN_CHANGE | x11rb::protocol::randr::NotifyMask::CRTC_CHANGE);
        let _ = (c.shape_query_version(), c.screensaver_query_version(1, 1), c.dpms_get_version(1, 1), c.res_query_version(1, 2));
        let db = x11rb::resource_manager::new_from_default(&c)?;
        let dpi = db.get_value::<f32>("Xft.dpi", "").ok().flatten().map_or(1.0, |d| (d / 96.0).clamp(0.5, 4.0));
        let cursors = {
            let h = x11rb::cursor::Handle::new(&c, screen, &db)?.reply()?;
            let one = |n: &str| h.load_cursor(&c, n);
            let (p, e) = (c.generate_id()?, c.generate_id()?);
            c.create_pixmap(1, p, root, 1, 1)?;
            c.create_cursor(e, p, p, 0, 0, 0, 0, 0, 0, 0, 0)?;
            [one("left_ptr")?, one("hand2")?, one("fleur")?, e]
        };
        let x = X { a, root, screen, clear, pens: (pen, Cell::new(0)), mons: Default::default(), dpi, blend: Cell::new(false), when: Cell::new(None), place: Cell::new([0, 0, 1, 1]), keys: Default::default(), cursors, queue: Default::default(), c };
        let _ = depth;
        x.keys.borrow_mut().load(&x.c)?;
        x.look()?;
        Ok(x)
    }
    /// Legge quali schermi ci sono; il primo è il principale.
    pub fn look(&self) -> Result<(), Box<dyn Error>> {
        let all = self.c.randr_get_monitors(self.root, true).ok().and_then(|r| r.reply().ok()).map(|r| r.monitors).unwrap_or_default();
        let mut v: Vec<(bool, Mon)> = all.iter().filter(|m| m.width > 0).map(|m| (!m.primary, Mon { x: m.x as i32, y: m.y as i32, w: m.width as i32, h: m.height as i32 })).collect();
        v.sort_by_key(|m| (m.0, m.1.x, m.1.y));
        if v.is_empty() { let g = self.c.get_geometry(self.root)?.reply()?; v.push((false, Mon { x: 0, y: 0, w: g.width as i32, h: g.height as i32 })) }
        *self.mons.borrow_mut() = v.into_iter().map(|m| m.1).collect();
        Ok(())
    }
    pub fn mons(&self) -> Vec<Mon> { self.mons.borrow().clone() }
    pub fn at(&self, p: Point) -> Option<Mon> { self.mons.borrow().iter().find(|m| p.x >= m.x && p.y >= m.y && p.x < m.x + m.w && p.y < m.y + m.h).copied() }

    pub fn text(&self, w: Win, p: Atom) -> Option<String> {
        let r = self.c.get_property(false, w, p, AtomEnum::ANY, 0, 1024).ok()?.reply().ok()?;
        (r.format == 8 && !r.value.is_empty()).then(|| String::from_utf8_lossy(&r.value).into_owned())
    }
    pub fn longs(&self, w: Win, p: Atom) -> Vec<u32> { self.c.get_property(false, w, p, AtomEnum::ANY, 0, 64).ok().and_then(|c| c.reply().ok()).and_then(|r| r.value32().map(|v| v.collect())).unwrap_or_default() }
    pub fn front(&self) -> Win {
        let w = self.longs(self.root, self.a._NET_ACTIVE_WINDOW).first().copied().unwrap_or(0);
        if w != 0 { return w }
        // Senza un gestore delle finestre si guarda chi ha la tastiera.
        if !self.longs(self.root, self.a._NET_ACTIVE_WINDOW).is_empty() { return 0 }
        let mut w = self.c.get_input_focus().ok().and_then(|c| c.reply().ok()).map_or(0, |r| r.focus);
        if w <= 1 || w == self.root { return 0 }
        while let Some(t) = self.c.query_tree(w).ok().and_then(|c| c.reply().ok()) { if t.parent == self.root || t.parent == 0 { break } w = t.parent }
        w
    }
    /// Processo di una finestra: lo dice il server, che conosce quello vero anche quando il gioco gira in un contenitore.
    pub fn pid(&self, w: Win) -> u32 {
        use x11rb::protocol::res::{ClientIdMask, ClientIdSpec};
        let ask = || Some(self.c.res_query_client_ids(&[ClientIdSpec { client: w, mask: ClientIdMask::LOCAL_CLIENT_PID }]).ok()?.reply().ok()?.ids.first()?.value.first().copied()?);
        ask().filter(|p| *p > 1).or_else(|| self.longs(w, self.a._NET_WM_PID).first().copied()).unwrap_or(0)
    }
    pub fn bounds(&self, w: Win) -> Option<Rect> {
        let g = self.c.get_geometry(w).ok()?.reply().ok()?;
        let p = self.c.translate_coordinates(w, self.root, 0, 0).ok()?.reply().ok()?;
        let (x, y) = (p.dst_x as i32, p.dst_y as i32);
        Some(Rect { left: x, top: y, right: x + g.width as i32, bottom: y + g.height as i32 })
    }
    pub fn cursor(&self) -> Point { self.c.query_pointer(self.root).ok().and_then(|c| c.reply().ok()).map_or(Point::default(), |p| Point { x: p.root_x as i32, y: p.root_y as i32 }) }
    pub fn size(&self, w: Win) -> (i32, i32) { self.c.get_geometry(w).ok().and_then(|c| c.reply().ok()).map_or((1, 1), |g| (g.width as i32, g.height as i32)) }
    pub fn shown(&self, w: Win) -> bool { self.c.get_window_attributes(w).ok().and_then(|c| c.reply().ok()).is_some_and(|a| a.map_state != MapState::UNMAPPED) }
    pub fn hidden(&self, w: Win) -> bool { self.longs(w, self.a._NET_WM_STATE).contains(&self.a._NET_WM_STATE_HIDDEN) }

    /// Una finestra. `over`: sta sopra a tutto e il gestore delle finestre non la tocca. `clear`: con trasparenza.
    pub fn window(&self, [x, y, w, h]: [i32; 4], over: bool, clear: bool, name: &str) -> Result<Win, Box<dyn Error>> {
        let id = self.c.generate_id()?;
        let mask = EventMask::EXPOSURE | EventMask::STRUCTURE_NOTIFY | EventMask::PROPERTY_CHANGE | EventMask::FOCUS_CHANGE | EventMask::KEY_PRESS | EventMask::KEY_RELEASE | EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION | EventMask::LEAVE_WINDOW;
        let mut v = CreateWindowAux::new().background_pixel(0).border_pixel(0).bit_gravity(Gravity::NORTH_WEST).override_redirect(over as u32).event_mask(mask);
        let (depth, visual) = match self.clear { Some((visual, map)) if clear => { v = v.colormap(map); (32, visual) } _ => (COPY_DEPTH_FROM_PARENT, 0) };
        self.c.create_window(depth, id, self.root, x as i16, y as i16, w.max(1) as u16, h.max(1) as u16, 0, WindowClass::INPUT_OUTPUT, visual, &v)?.check()?;
        if clear && depth == 32 && self.pens.1.get() == 0 { let g = self.c.generate_id()?; self.c.create_gc(g, id, &CreateGCAux::new().graphics_exposures(0))?; self.pens.1.set(g) }
        self.c.change_property8(PropMode::REPLACE, id, AtomEnum::WM_NAME, AtomEnum::STRING, name.as_bytes())?;
        self.c.change_property8(PropMode::REPLACE, id, self.a._NET_WM_NAME, self.a.UTF8_STRING, name.as_bytes())?;
        self.c.change_property8(PropMode::REPLACE, id, AtomEnum::WM_CLASS, AtomEnum::STRING, b"hud\0minimal-rust-hud\0")?;
        self.c.change_property32(PropMode::REPLACE, id, self.a._NET_WM_PID, AtomEnum::CARDINAL, &[std::process::id()])?;
        self.c.change_property32(PropMode::REPLACE, id, self.a.WM_PROTOCOLS, AtomEnum::ATOM, &[self.a.WM_DELETE_WINDOW])?;
        Ok(id)
    }
    pub fn atoms(&self, w: Win, p: Atom, v: &[Atom]) { let _ = self.c.change_property32(PropMode::REPLACE, w, p, AtomEnum::ATOM, v); }
    pub fn cards(&self, w: Win, p: Atom, v: &[u32]) { let _ = self.c.change_property32(PropMode::REPLACE, w, p, AtomEnum::CARDINAL, v); }
    pub fn icon(&self, w: Win, g: &Gfx) {
        let mut v = vec![g.w as u32, g.h as u32];
        v.extend(g.pixels().chunks_exact(4).map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]])));
        self.cards(w, self.a._NET_WM_ICON, &v);
    }
    pub fn point(&self, w: Win, cursor: usize) { let _ = self.c.change_window_attributes(w, &ChangeWindowAttributesAux::new().cursor(self.cursors[cursor])); }
    /// Aspetta che il server abbia letto tutto: se ci si scollega prima, butta via gli ultimi messaggi.
    pub fn sync(&self) { let _ = self.c.get_input_focus().map(|r| r.reply()); }
    /// Messaggio al gestore delle finestre, o a un'altra copia del programma.
    pub fn tell(&self, to: Win, about: Win, kind: Atom, data: [u32; 5]) {
        let m = if to == self.root { EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY } else { EventMask::NO_EVENT };
        let _ = self.c.send_event(false, to, m, ClientMessageEvent::new(32, about, kind, data));
    }

    /// Manda al server i rettangoli del disegno, spostati di `at`.
    pub fn put(&self, w: Win, g: &Gfx, at: Point, parts: &[[i32; 4]], clear: bool) {
        let clear = clear && self.clear.is_some();
        let (px, stride) = (g.pixels(), g.w as usize * 4);
        let (pen, depth) = if clear { (self.pens.1.get(), 32) } else { (self.pens.0, self.c.setup().roots[self.screen].root_depth) };
        for &[x, y, pw, ph] in parts {
            if pw <= 0 || ph <= 0 || px.is_empty() { continue }
            // Un messaggio ha una misura massima: le immagini grandi vanno a strisce.
            let most = ((self.c.maximum_request_bytes() - 64) / (pw as usize * 4)).clamp(1, 1 << 15);
            for top in (y..y + ph).step_by(most) {
                let n = (y + ph - top).min(most as i32);
                let row = |r: i32| { let i = r as usize * stride + x as usize * 4; &px[i..i + pw as usize * 4] };
                let data: std::borrow::Cow<[u8]> = if x == 0 && pw == g.w { px[top as usize * stride..(top + n) as usize * stride].into() } else { (top..top + n).flat_map(row).copied().collect::<Vec<_>>().into() };
                let _ = self.c.put_image(ImageFormat::Z_PIXMAP, w, pen, pw as u16, n as u16, (at.x + x) as i16, (at.y + top) as i16, 0, depth, &data);
            }
        }
    }
    /// Porta sullo schermo la HUD, tutta o solo la parte cambiata.
    pub fn present(&self, w: Win, g: &Gfx, at: Point, part: Option<[i32; 4]>) {
        let all = [0, 0, g.w, g.h];
        if part.is_none() {
            let place = [at.x, at.y, g.w, g.h];
            if self.place.replace(place) != place { let _ = self.c.configure_window(w, &ConfigureWindowAux::new().x(at.x).y(at.y).width(g.w as u32).height(g.h as u32)); }
            self.cut(w, g);
        }
        self.put(w, g, Point::default(), &[part.unwrap_or(all)], true);
    }
    pub fn tray(&self) -> String { format!("_NET_SYSTEM_TRAY_S{}", self.screen) }
    pub fn is_clear(&self, visual: u32) -> bool { self.clear.is_some_and(|c| c.0 == visual) }
    /// Se nessuno mescola le trasparenze si ritaglia la finestra attorno a ciò che si vede.
    fn cut(&self, w: Win, g: &Gfx) {
        if self.when.get().is_none_or(|t| t.elapsed().as_secs() > 10) {
            self.when.set(Some(std::time::Instant::now()));
            let on = self.clear.is_some() && self.c.intern_atom(false, format!("_NET_WM_CM_S{}", self.screen).as_bytes()).ok().and_then(|c| c.reply().ok()).and_then(|a| self.c.get_selection_owner(a.atom).ok()?.reply().ok()).is_some_and(|r| r.owner != 0);
            if on && !self.blend.get() { let _ = self.c.shape_mask(shape::SO::SET, shape::SK::BOUNDING, w, 0, 0, x11rb::NONE); }
            self.blend.set(on);
        }
        if self.blend.get() { return }
        let r: Vec<_> = full(g).into_iter().map(|[x, y, w, h]| Rectangle { x: x as i16, y: y as i16, width: w as u16, height: h as u16 }).collect();
        let _ = self.c.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::YX_BANDED, w, 0, 0, &r);
    }
    /// La finestra si fa afferrare dal mouse, oppure i clic la attraversano.
    pub fn grab(&self, w: Win, on: bool) {
        let _ = if on { self.c.shape_mask(shape::SO::SET, shape::SK::INPUT, w, 0, 0, x11rb::NONE) } else { self.c.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, w, 0, 0, &[]) };
        self.point(w, MOVE);
    }
}
/// Le parti piene di un disegno, riga per riga.
pub fn full(g: &Gfx) -> Vec<[i32; 4]> {
    let mut r = vec![];
    for (y, row) in g.pixels().chunks_exact(g.w as usize * 4).enumerate() {
        let mut from = None;
        for x in 0..=g.w {
            let on = x < g.w && row[x as usize * 4 + 3] >= 128;
            match (on, from) { (true, None) => from = Some(x), (false, Some(f)) => { r.push([f, y as i32, x - f, 1]); from = None } _ => {} }
        }
    }
    r
}
