//! Disegno 2D: Direct2D in modalità software su un bitmap in memoria.
//! Niente dispositivo 3D: la GPU resta tutta al gioco e la RAM usata è minima.
use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Direct2D::Common::*, Direct2D::*, DirectWrite::*, Dxgi::Common::*, Gdi::*};
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Font { Bold, Wide, FMed, FBold }
#[derive(Clone, Copy, PartialEq)]
pub enum Al { L, C, R }

static FONTS: [&[u8]; 4] = [
    include_bytes!("../assets/Archivo-Bold.ttf"),
    include_bytes!("../assets/ArchivoExpanded-ExtraBold.ttf"),
    include_bytes!("../assets/Figtree-Medium.ttf"),
    include_bytes!("../assets/Figtree-Bold.ttf"),
];

pub struct Res {
    d2: ID2D1Factory,
    dw: IDWriteFactory5,
    coll: IDWriteFontCollection1,
    tnum: IDWriteTypography,
    round: ID2D1StrokeStyle,
    formats: RefCell<HashMap<(Font, u32, &'static str), IDWriteTextFormat>>,
    /// Righe già impaginate: le cifre delle palette sono poche e tornano sempre.
    layouts: RefCell<HashMap<(String, Font, u32, &'static str), (IDWriteTextLayout, f32, f32)>>,
}

impl Res {
    pub fn new() -> Result<Rc<Res>> {
        unsafe {
            let d2: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let loader = dw.CreateInMemoryFontFileLoader()?;
            dw.RegisterFontFileLoader(&loader)?;
            let set = dw.CreateFontSetBuilder()?;
            for f in FONTS {
                let file = loader.CreateInMemoryFontFileReference(&dw, f.as_ptr() as _, f.len() as u32, None)?;
                set.AddFontFile(&file)?;
            }
            let coll = dw.CreateFontCollectionFromFontSet(&set.CreateFontSet()?)?;
            let tnum = dw.CreateTypography()?;
            tnum.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 })?;
            let round = d2.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, dashStyle: D2D1_DASH_STYLE_SOLID, dashOffset: 0.0,
            }, None)?;
            Ok(Rc::new(Res { d2, dw, coll, tnum, round, formats: Default::default(), layouts: Default::default() }))
        }
    }

    fn format(&self, f: Font, size: f32) -> Result<IDWriteTextFormat> {
        let lang = crate::lang::code();
        let key = (f, (size * 10.0) as u32, lang);
        if let Some(x) = self.formats.borrow().get(&key) { return Ok(x.clone()) }
        let (fam, wt, st) = match f {
            Font::Bold => (w!("Archivo"), DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STRETCH_NORMAL),
            Font::Wide => (w!("Archivo"), DWRITE_FONT_WEIGHT_EXTRA_BOLD, DWRITE_FONT_STRETCH_EXPANDED),
            Font::FMed => (w!("Figtree"), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_STRETCH_NORMAL),
            Font::FBold => (w!("Figtree"), DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STRETCH_NORMAL),
        };
        let x = unsafe { self.dw.CreateTextFormat(fam, &self.coll, wt, DWRITE_FONT_STYLE_NORMAL, st, size, &HSTRING::from(lang))? };
        unsafe { x.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)? };
        self.formats.borrow_mut().insert(key, x.clone());
        Ok(x)
    }

    /// Famiglie viste da DirectWrite, per il test dei font incorporati.
    #[cfg(test)]
    pub fn has_font(&self, fam: PCWSTR, wt: DWRITE_FONT_WEIGHT, st: DWRITE_FONT_STRETCH) -> bool {
        unsafe {
            let (mut i, mut ok) = (0u32, BOOL(0));
            if self.coll.FindFamilyName(fam, &mut i, &mut ok).is_err() || !ok.as_bool() { return false }
            let f = self.coll.GetFontFamily(i).unwrap().GetFirstMatchingFont(wt, st, DWRITE_FONT_STYLE_NORMAL).unwrap();
            f.GetWeight() == wt && f.GetStretch() == st
        }
    }
}

pub struct Gfx {
    res: Rc<Res>,
    rt: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    pub dc: HDC,
    bmp: HBITMAP,
    stock: HGDIOBJ,
    bits: *mut u8,
    pub w: i32,
    pub h: i32,
    /// Alone dietro al testo (colore, forza): tiene leggibili i numeri quando lo sfondo è trasparente.
    pub halo: Cell<(u32, f32)>,
    scale: f32,
    /// Riquadri con le palette in movimento nell'ultimo disegno (sinistra, alto, destra, basso): quelle vicine stanno insieme.
    moving: RefCell<Vec<[f32; 4]>>,
    /// Il riquadro che si sta rifacendo e il suo angolo in pixel.
    part: Cell<Option<[f32; 4]>>, from: Cell<(i32, i32)>,
    /// Durante l'animazione si salta tutto tranne le palette che cadono.
    mute: Cell<bool>,
    /// Luminosità: 1 piena, 0 nero.
    pub dim: Cell<f32>,
    /// Disegno in miniatura: origine e scala.
    view: Cell<(f32, f32, f32)>,
}

fn col(c: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: (c >> 16 & 255) as f32 / 255.0, g: (c >> 8 & 255) as f32 / 255.0, b: (c & 255) as f32 / 255.0, a }
}
fn rc(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F { D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h } }

impl Gfx {
    pub fn new(res: &Rc<Res>) -> Result<Gfx> {
        unsafe {
            let rt = res.d2.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0, dpiY: 96.0, usage: D2D1_RENDER_TARGET_USAGE_NONE, minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            })?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = rt.CreateSolidColorBrush(&col(0, 1.0), None)?;
            let dc = CreateCompatibleDC(None);
            Ok(Gfx { res: res.clone(), rt, brush, dc, bmp: HBITMAP::default(), stock: HGDIOBJ::default(), bits: std::ptr::null_mut(), w: 0, h: 0, halo: Cell::new((0, 0.0)), scale: 1.0, moving: Default::default(), part: Cell::new(None), from: Cell::new((0, 0)), mute: Cell::new(false), dim: Cell::new(1.0), view: Cell::new((0.0, 0.0, 1.0)) })
        }
    }

    /// Prepara il bitmap (dimensioni in pixel) e inizia a disegnare in unità logiche.
    pub fn begin(&mut self, w: i32, h: i32, scale: f32) -> Result<()> {
        let (w, h) = (w.max(1), h.max(1));
        unsafe {
            if (w, h) != (self.w, self.h) {
                let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
                let mut bits = std::ptr::null_mut();
                let b = CreateDIBSection(Some(self.dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
                let old = SelectObject(self.dc, b.into());
                if self.bmp.is_invalid() { self.stock = old } else { let _ = DeleteObject(self.bmp.into()); }
                (self.bmp, self.bits, self.w, self.h) = (b, bits as _, w, h);
            }
            self.scale = scale;
            self.still();
            self.start([0, 0, w, h])?;
            self.rt.Clear(Some(&col(0, 0.0)));
        }
        Ok(())
    }
    /// Windows ricopia tutto il rettangolo a ogni disegno: più è piccolo, meno costa.
    fn start(&self, [x, y, w, h]: [i32; 4]) -> Result<()> {
        unsafe {
            self.rt.BindDC(self.dc, &RECT { left: x, top: y, right: x + w, bottom: y + h })?;
            self.from.set((x, y));
            self.rt.BeginDraw();
            self.rt.SetTransform(&self.matrix(0.0, 1.0));
        }
        Ok(())
    }
    /// Dalle unità logiche ai pixel, schiacciando in verticale di `k` verso la linea `y`.
    fn matrix(&self, y: f32, k: f32) -> Matrix3x2 {
        let (s, (vx, vy, vk), (l, t)) = (self.scale, self.view.get(), self.from.get());
        Matrix3x2 { m11: s * vk, m12: 0.0, m21: 0.0, m22: s * vk * k, m31: s * vx - l as f32, m32: s * (vy + vk * y * (1.0 - k)) - t as f32 }
    }
    /// Un disegno intero in miniatura, `k` volte più piccolo, dentro il rettangolo dato.
    pub fn inset(&self, r: [f32; 4], k: f32, draw: impl FnOnce()) {
        self.clip(r, || {
            let dim = self.dim.get();
            self.view.set((r[0], r[1], k));
            unsafe { self.rt.SetTransform(&self.matrix(0.0, 1.0)); }
            draw();
            self.view.set((0.0, 0.0, 1.0));
            self.dim.set(dim);
            unsafe { self.rt.SetTransform(&self.matrix(0.0, 1.0)); }
        });
    }
    /// Rifà le sole palette in movimento sopra il disegno precedente: `draw` disegna tutto, il resto viene saltato.
    /// Restituisce i riquadri cambiati, in pixel.
    pub fn redo(&self, draw: impl Fn()) -> Vec<[i32; 4]> {
        if self.bits.is_null() { return vec![] }
        let (s, parts) = (self.scale, self.moving.borrow().clone());
        parts.into_iter().filter_map(|p| {
            let (l, t) = (((p[0] * s).floor() as i32 - 1).max(0), ((p[1] * s).floor() as i32 - 1).max(0));
            let r = [l, t, ((p[2] * s).ceil() as i32 + 1).min(self.w) - l, ((p[3] * s).ceil() as i32 + 1).min(self.h) - t];
            if r[2] <= 0 || r[3] <= 0 { return None }
            self.part.set(Some(p));
            self.mute.set(true);
            let ok = self.start(r).map(|_| draw()).and_then(|_| self.end()).is_ok();
            self.mute.set(false);
            self.part.set(None);
            ok.then_some(r)
        }).collect()
    }
    /// Lo stesso disegno, a occhio: un testo a metà fra due pixel può arrotondare dall'altra parte, una paletta rimasta indietro no.
    #[cfg(test)]
    pub fn like(&self, o: &Gfx) -> bool {
        let off = self.pixels().iter().zip(o.pixels()).map(|(a, b)| a.abs_diff(*b)).filter(|d| *d > 1).collect::<Vec<_>>();
        off.len() * 1000 <= self.pixels().len() && off.iter().all(|d| *d < 16)
    }
    /// Un altro riquadro in movimento: si unisce a un altro quando conviene. Rifarne uno in più costa quanto ricopiare circa 200.000 pixel.
    fn note(&self, mut r: [f32; 4]) {
        let (mut all, s) = (self.moving.borrow_mut(), self.scale);
        let area = |r: &[f32; 4]| (r[2] - r[0]) * (r[3] - r[1]) * s * s;
        let join = |a: &[f32; 4], b: &[f32; 4]| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
        // Unendosi può raggiungerne un altro: si continua finché serve. Mai più di otto.
        while let Some(i) = all.iter().position(|a| area(&join(a, &r)) <= area(a) + area(&r) + 2e5).or((all.len() >= 8).then_some(0)) { r = join(&all.swap_remove(i), &r) }
        all.push(r);
    }
    /// Una paletta che cambia: `under` è lo sfondo dietro (colore, opacità), da rifare prima di ogni fotogramma dell'animazione.
    pub fn live(&self, r: [f32; 4], under: (u32, f32), draw: impl FnOnce()) {
        let (x, y, k) = self.view.get();
        let at = [x + k * r[0], y + k * r[1], x + k * (r[0] + r[2]), y + k * (r[1] + r[3])];
        if !self.mute.get() { self.note(at); return draw() }
        // Sta in un altro riquadro: ci pensa il giro di quello.
        if self.part.get().is_some_and(|p| at[0] < p[0] || at[1] < p[1] || at[2] > p[2] || at[3] > p[3]) { return }
        self.mute.set(false);
        self.clip(r, || { unsafe { self.rt.Clear(Some(&col(0, 0.0))) } self.rect_a(r[0], r[1], r[2], r[3], under.0, under.1); draw() });
        self.mute.set(true);
    }
    /// Vero mentre si rifanno solo le palette in movimento: ciò che sta fermo si può non preparare nemmeno.
    pub fn redoing(&self) -> bool { self.mute.get() }
    /// Nell'ultimo disegno c'è qualche paletta che cambia; `still` le considera ferme.
    pub fn moves(&self) -> bool { !self.moving.borrow().is_empty() }
    pub fn still(&self) { self.moving.borrow_mut().clear() }
    pub fn end(&self) -> Result<()> { unsafe { self.rt.EndDraw(None, None)?; let _ = GdiFlush(); } Ok(()) }
    pub fn pixels(&self) -> &[u8] {
        if self.bits.is_null() { return &[] }
        unsafe { std::slice::from_raw_parts(self.bits, (self.w * self.h * 4) as usize) }
    }

    fn b(&self, c: u32, a: f32) -> &ID2D1SolidColorBrush {
        let (mut c, k) = (col(c, a), self.dim.get());
        (c.r, c.g, c.b) = (c.r * k, c.g * k, c.b * k);
        unsafe { self.brush.SetColor(&c) };
        &self.brush
    }

    /// Rettangolo a bordi netti: tessere vicine combaciano anche con lo zoom di Windows al 125%.
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: u32) { self.rect_a(x, y, w, h, c, 1.0) }
    pub fn rect_a(&self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        if self.mute.get() { return }
        unsafe {
            self.rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            self.rt.FillRectangle(&rc(x, y, w, h), self.b(c, a));
            self.rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }
    pub fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: f32) {
        if self.mute.get() { return }
        let r = r.min(w / 2.0).min(h / 2.0);
        unsafe { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc(x, y, w, h), radiusX: r, radiusY: r }, self.b(c, a)) }
    }
    /// Disegna solo dentro il rettangolo.
    pub fn clip(&self, [x, y, w, h]: [f32; 4], draw: impl FnOnce()) {
        unsafe { self.rt.PushAxisAlignedClip(&rc(x, y, w, h), D2D1_ANTIALIAS_MODE_ALIASED); }
        draw();
        unsafe { self.rt.PopAxisAlignedClip(); }
    }
    /// Disegna schiacciato in verticale di `k` verso la linea `y`: è una paletta che ruota sul perno.
    pub fn squash(&self, y: f32, k: f32, draw: impl FnOnce()) {
        unsafe { self.rt.SetTransform(&self.matrix(y, k)); }
        draw();
        unsafe { self.rt.SetTransform(&self.matrix(0.0, 1.0)); }
    }
    pub fn outline(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: f32, sw: f32) {
        if self.mute.get() { return }
        let r = r.min(w / 2.0).min(h / 2.0);
        unsafe { self.rt.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc(x, y, w, h), radiusX: r, radiusY: r }, self.b(c, a), sw, None) }
    }
    pub fn hline(&self, x: f32, y: f32, w: f32, c: u32, a: f32) { if !self.mute.get() { unsafe { self.rt.FillRectangle(&rc(x, y, w, 1.0), self.b(c, a)) } } }
    /// Trattini con le estremità tonde: tacche del disco e punti del Morse.
    pub fn dash(&self, a: (f32, f32), b: (f32, f32), c: u32, alpha: f32, sw: f32) {
        if self.mute.get() { return }
        unsafe { self.rt.DrawLine(Vector2 { x: a.0, y: a.1 }, Vector2 { x: b.0, y: b.1 }, self.b(c, alpha), sw, &self.res.round) }
    }

    /// Linea con eventuale area piena fino a `base`.
    pub fn curve(&self, pts: &[Vector2], base: f32, line: (u32, f32), fill: Option<(u32, f32)>) {
        if pts.len() < 2 || self.mute.get() { return }
        let make = |close: bool| -> Result<ID2D1PathGeometry> {
            unsafe {
                let g = self.res.d2.CreatePathGeometry()?;
                let s = g.Open()?;
                s.BeginFigure(pts[0], if close { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
                s.AddLines(&pts[1..]);
                if close { s.AddLines(&[Vector2 { x: pts[pts.len() - 1].x, y: base }, Vector2 { x: pts[0].x, y: base }]) }
                s.EndFigure(if close { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
                s.Close()?;
                Ok(g)
            }
        };
        unsafe {
            if let Some((c, a)) = fill { if let Ok(g) = make(true) { self.rt.FillGeometry(&g, self.b(c, a), None) } }
            if let Ok(g) = make(false) { self.rt.DrawGeometry(&g, self.b(line.0, 1.0), line.1, &self.res.round) }
        }
    }

    pub fn ring(&self, cx: f32, cy: f32, r: f32, sw: f32, frac: f32, c: u32, track: u32) {
        if self.mute.get() { return }
        let o = Vector2 { x: cx, y: cy };
        unsafe {
            self.rt.DrawEllipse(&D2D1_ELLIPSE { point: o, radiusX: r, radiusY: r }, self.b(track, 0.2), sw, None);
            let f = frac.clamp(0.0, 1.0);
            if f < 0.004 { return }
            if f > 0.996 { return self.rt.DrawEllipse(&D2D1_ELLIPSE { point: o, radiusX: r, radiusY: r }, self.b(c, 1.0), sw, None) }
            let a = f * std::f32::consts::TAU;
            let arc = || -> Result<ID2D1PathGeometry> {
                let g = self.res.d2.CreatePathGeometry()?;
                let s = g.Open()?;
                s.BeginFigure(Vector2 { x: cx, y: cy - r }, D2D1_FIGURE_BEGIN_HOLLOW);
                s.AddArc(&D2D1_ARC_SEGMENT {
                    point: Vector2 { x: cx + r * a.sin(), y: cy - r * a.cos() }, size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: if f > 0.5 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                });
                s.EndFigure(D2D1_FIGURE_END_OPEN);
                s.Close()?;
                Ok(g)
            };
            if let Ok(g) = arc() { self.rt.DrawGeometry(&g, self.b(c, 1.0), sw, &self.res.round) }
        }
    }

    fn layout(&self, s: &str, f: Font, size: f32) -> Result<(IDWriteTextLayout, f32, f32)> {
        let key = (s.to_string(), f, (size * 10.0) as u32, crate::lang::code());
        if let Some(x) = self.res.layouts.borrow().get(&key) { return Ok(x.clone()) }
        let x = self.lay(s, f, (size * 10.0).floor() / 10.0)?;
        let mut all = self.res.layouts.borrow_mut();
        // I testi che cambiano di continuo si accumulano: ogni tanto si riparte da zero.
        if all.len() > 700 { all.clear() }
        all.insert(key, x.clone());
        Ok(x)
    }
    fn lay(&self, s: &str, f: Font, size: f32) -> Result<(IDWriteTextLayout, f32, f32)> {
        let u: Vec<u16> = s.encode_utf16().collect();
        let all = DWRITE_TEXT_RANGE { startPosition: 0, length: u.len() as u32 };
        let sp = match f { Font::Wide => -0.04, Font::FBold if size > 20.0 => -0.03, _ => 0.0 } * size;
        unsafe {
            let l = self.res.dw.CreateTextLayout(&u, &self.res.format(f, size)?, 8000.0, 1000.0)?;
            // Cifre a larghezza fissa, così i numeri non ballano; non serve sulla media gigante.
            if size < 100.0 { l.SetTypography(&self.res.tnum, all)? }
            if sp != 0.0 { l.cast::<IDWriteTextLayout1>()?.SetCharacterSpacing(0.0, sp, 0.0, all)? }
            let mut m = DWRITE_TEXT_METRICS::default();
            l.GetMetrics(&mut m)?;
            let mut lm = [DWRITE_LINE_METRICS::default(); 1];
            let mut n = 0;
            l.GetLineMetrics(Some(&mut lm), &mut n)?;
            Ok((l, m.widthIncludingTrailingWhitespace - sp, lm[0].baseline))
        }
    }
    /// Un segno centrato in `cx`; se è più largo di `max` (M, W, %) si stringe in orizzontale, come sulle palette vere.
    pub fn glyph(&self, ch: char, cx: f32, y: f32, f: Font, size: f32, max: f32, c: u32) {
        let mut b = [0; 4];
        let s = ch.encode_utf8(&mut b);
        let k = max / self.width(s, f, size).max(1.0);
        if k >= 1.0 { self.text(s, cx, y, f, size, c, 1.0, Al::C); return }
        let mut m = Matrix3x2::default();
        unsafe {
            self.rt.GetTransform(&mut m);
            self.rt.SetTransform(&Matrix3x2 { m11: m.m11 * k, m31: m.m31 + m.m11 * cx * (1.0 - k), ..m });
            self.text(s, cx, y, f, size, c, 1.0, Al::C);
            self.rt.SetTransform(&m);
        }
    }
    pub fn width(&self, s: &str, f: Font, size: f32) -> f32 { self.layout(s, f, size).map(|x| x.1).unwrap_or(0.0) }
    /// Scrive una riga con la linea di base a `y`; restituisce la larghezza.
    pub fn text(&self, s: &str, x: f32, y: f32, f: Font, size: f32, c: u32, a: f32, al: Al) -> f32 {
        let Ok((l, w, base)) = self.layout(s, f, size) else { return 0.0 };
        if self.mute.get() { return w }
        let x = match al { Al::L => x, Al::C => x - w / 2.0, Al::R => x - w };
        let put = |dx: f32, dy: f32, c, a| unsafe { self.rt.DrawTextLayout(Vector2 { x: x + dx, y: y - base + dy }, &l, self.b(c, a), D2D1_DRAW_TEXT_OPTIONS_NONE) };
        let (hc, ha) = self.halo.get();
        if ha > 0.0 {
            let r = 1.2 + size * 0.02;
            for (dx, dy) in [(1.0, 0.0), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7), (-1.0, 0.0), (-0.7, -0.7), (0.0, -1.0), (0.7, -0.7)] { put(dx * r, dy * r, hc, ha) }
        }
        put(0.0, 0.0, c, a);
        w
    }
}

impl Drop for Gfx {
    fn drop(&mut self) {
        unsafe {
            if !self.bmp.is_invalid() { SelectObject(self.dc, self.stock); let _ = DeleteObject(self.bmp.into()); }
            let _ = DeleteDC(self.dc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn font_incorporati() {
        let r = Res::new().unwrap();
        assert!(r.has_font(w!("Archivo"), DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STRETCH_NORMAL));
        assert!(r.has_font(w!("Archivo"), DWRITE_FONT_WEIGHT_EXTRA_BOLD, DWRITE_FONT_STRETCH_EXPANDED));
        assert!(r.has_font(w!("Figtree"), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_STRETCH_NORMAL));
        assert!(r.has_font(w!("Figtree"), DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STRETCH_NORMAL));
    }
}
