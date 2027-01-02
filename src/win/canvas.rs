//! La tela di Windows: Direct2D in modalità software su un bitmap in memoria.
//! Niente dispositivo 3D: la GPU resta tutta al gioco e la RAM usata è minima.
use crate::gfx::{Font, Map, Res, FONTS};
use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Direct2D::Common::*, Direct2D::*, DirectWrite::*, Dxgi::Common::*, Gdi::*};
use windows_numerics::{Matrix3x2, Vector2};

pub struct Fonts {
    d2: ID2D1Factory,
    dw: IDWriteFactory5,
    coll: IDWriteFontCollection1,
    tnum: IDWriteTypography,
    round: ID2D1StrokeStyle,
    formats: RefCell<HashMap<(Font, u32, &'static str), IDWriteTextFormat>>,
}
/// Una riga già impaginata, con l'altezza della sua linea di base.
#[derive(Clone)]
pub struct Line(IDWriteTextLayout, f32);

impl Fonts {
    pub fn new() -> Result<Fonts> {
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
            Ok(Fonts { d2, dw, coll, tnum, round, formats: Default::default() })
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

    /// Impagina una riga; restituisce anche la larghezza.
    pub fn line(&self, s: &str, f: Font, size: f32) -> Result<(Line, f32)> {
        let u: Vec<u16> = s.encode_utf16().collect();
        let all = DWRITE_TEXT_RANGE { startPosition: 0, length: u.len() as u32 };
        let sp = f.spacing(size);
        unsafe {
            let l = self.dw.CreateTextLayout(&u, &self.format(f, size)?, 8000.0, 1000.0)?;
            // Cifre a larghezza fissa, così i numeri non ballano; non serve sulla media gigante.
            if size < 100.0 { l.SetTypography(&self.tnum, all)? }
            if sp != 0.0 { l.cast::<IDWriteTextLayout1>()?.SetCharacterSpacing(0.0, sp, 0.0, all)? }
            let mut m = DWRITE_TEXT_METRICS::default();
            l.GetMetrics(&mut m)?;
            let mut lm = [DWRITE_LINE_METRICS::default(); 1];
            let mut n = 0;
            l.GetLineMetrics(Some(&mut lm), &mut n)?;
            Ok((Line(l, lm[0].baseline), m.widthIncludingTrailingWhitespace - sp))
        }
    }
}

pub struct Canvas { res: Rc<Res>, rt: ID2D1DCRenderTarget, brush: ID2D1SolidColorBrush, pub dc: HDC, bmp: HBITMAP, stock: HGDIOBJ, bits: *mut u8, w: i32, h: i32, from: Cell<(i32, i32)> }

fn rc(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F { D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h } }
fn round(x: f32, y: f32, w: f32, h: f32, r: f32) -> D2D1_ROUNDED_RECT { D2D1_ROUNDED_RECT { rect: rc(x, y, w, h), radiusX: r, radiusY: r } }

impl Canvas {
    pub fn new(res: &Rc<Res>) -> Result<Canvas> {
        unsafe {
            let rt = res.fonts.d2.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0, dpiY: 96.0, usage: D2D1_RENDER_TARGET_USAGE_NONE, minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            })?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = rt.CreateSolidColorBrush(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, None)?;
            Ok(Canvas { res: res.clone(), rt, brush, dc: CreateCompatibleDC(None), bmp: HBITMAP::default(), stock: HGDIOBJ::default(), bits: std::ptr::null_mut(), w: 0, h: 0, from: Cell::new((0, 0)) })
        }
    }
    pub fn resize(&mut self, w: i32, h: i32) -> Result<()> {
        if (w, h) == (self.w, self.h) { return Ok(()) }
        unsafe {
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let b = CreateDIBSection(Some(self.dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let old = SelectObject(self.dc, b.into());
            if self.bmp.is_invalid() { self.stock = old } else { let _ = DeleteObject(self.bmp.into()); }
            (self.bmp, self.bits, self.w, self.h) = (b, bits as _, w, h);
        }
        Ok(())
    }
    /// Si disegna solo in questo rettangolo. Windows lo ricopia tutto a ogni disegno: più è piccolo, meno costa.
    pub fn start(&self, [x, y, w, h]: [i32; 4]) -> Result<()> {
        unsafe {
            self.rt.BindDC(self.dc, &RECT { left: x, top: y, right: x + w, bottom: y + h })?;
            self.from.set((x, y));
            self.rt.BeginDraw();
        }
        Ok(())
    }
    pub fn end(&self) -> Result<()> { unsafe { self.rt.EndDraw(None, None)?; let _ = GdiFlush(); } Ok(()) }
    pub fn pixels(&self) -> &[u8] {
        if self.bits.is_null() { return &[] }
        unsafe { std::slice::from_raw_parts(self.bits, (self.w * self.h * 4) as usize) }
    }
    pub fn map(&self, m: Map) {
        let (l, t) = self.from.get();
        unsafe { self.rt.SetTransform(&Matrix3x2 { m11: m.sx, m12: 0.0, m21: 0.0, m22: m.sy, m31: m.dx - l as f32, m32: m.dy - t as f32 }) }
    }
    pub fn push(&self, [x, y, w, h]: [f32; 4]) { unsafe { self.rt.PushAxisAlignedClip(&rc(x, y, w, h), D2D1_ANTIALIAS_MODE_ALIASED); } }
    pub fn pop(&self) { unsafe { self.rt.PopAxisAlignedClip(); } }
    pub fn clear(&self) { unsafe { self.rt.Clear(Some(&D2D1_COLOR_F::default())) } }

    fn b(&self, [r, g, b, a]: [f32; 4]) -> &ID2D1SolidColorBrush {
        unsafe { self.brush.SetColor(&D2D1_COLOR_F { r, g, b, a }) };
        &self.brush
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) {
        unsafe {
            self.rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            self.bar(x, y, w, h, c);
            self.rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }
    pub fn bar(&self, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) { unsafe { self.rt.FillRectangle(&rc(x, y, w, h), self.b(c)) } }
    pub fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: [f32; 4]) { unsafe { self.rt.FillRoundedRectangle(&round(x, y, w, h, r), self.b(c)) } }
    pub fn outline(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: [f32; 4], sw: f32) { unsafe { self.rt.DrawRoundedRectangle(&round(x, y, w, h, r), self.b(c), sw, None) } }
    pub fn dash(&self, a: Vector2, b: Vector2, c: [f32; 4], sw: f32) { unsafe { self.rt.DrawLine(a, b, self.b(c), sw, &self.res.fonts.round) } }
    fn path(&self, pts: &[Vector2], close: bool) -> Result<ID2D1PathGeometry> {
        unsafe {
            let g = self.res.fonts.d2.CreatePathGeometry()?;
            let s = g.Open()?;
            s.BeginFigure(pts[0], if close { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            s.AddLines(&pts[1..]);
            s.EndFigure(if close { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            s.Close()?;
            Ok(g)
        }
    }
    pub fn area(&self, pts: &[Vector2], c: [f32; 4]) { if let Ok(g) = self.path(pts, true) { unsafe { self.rt.FillGeometry(&g, self.b(c), None) } } }
    pub fn lines(&self, pts: &[Vector2], c: [f32; 4], sw: f32) { if let Ok(g) = self.path(pts, false) { unsafe { self.rt.DrawGeometry(&g, self.b(c), sw, &self.res.fonts.round) } } }
    pub fn circle(&self, o: Vector2, r: f32, c: [f32; 4], sw: f32) { unsafe { self.rt.DrawEllipse(&D2D1_ELLIPSE { point: o, radiusX: r, radiusY: r }, self.b(c), sw, None) } }
    pub fn arc(&self, o: Vector2, r: f32, a: f32, c: [f32; 4], sw: f32) {
        let arc = || -> Result<ID2D1PathGeometry> {
            unsafe {
                let g = self.res.fonts.d2.CreatePathGeometry()?;
                let s = g.Open()?;
                s.BeginFigure(Vector2 { x: o.x, y: o.y - r }, D2D1_FIGURE_BEGIN_HOLLOW);
                s.AddArc(&D2D1_ARC_SEGMENT {
                    point: Vector2 { x: o.x + r * a.sin(), y: o.y - r * a.cos() }, size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: if a > std::f32::consts::PI { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                });
                s.EndFigure(D2D1_FIGURE_END_OPEN);
                s.Close()?;
                Ok(g)
            }
        };
        if let Ok(g) = arc() { unsafe { self.rt.DrawGeometry(&g, self.b(c), sw, &self.res.fonts.round) } }
    }
    /// Copia un quadrato di punti con l'angolo in alto a sinistra a `x`, `y`, in pixel. Dopo, la mappa va rimessa.
    pub fn pic(&self, px: &[u8], side: i32, x: i32, y: i32) {
        let (n, (l, t)) = (side as u32, self.from.get());
        let like = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
        unsafe {
            let Ok(b) = self.rt.CreateBitmap(D2D_SIZE_U { width: n, height: n }, Some(px.as_ptr() as _), n * 4, &like) else { return };
            self.rt.SetTransform(&Matrix3x2::identity());
            self.rt.DrawBitmap(&b, Some(&rc((x - l) as f32, (y - t) as f32, side as f32, side as f32)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None);
        }
    }
    /// Una riga con la linea di base a `y`.
    pub fn text(&self, l: &Line, x: f32, y: f32, c: [f32; 4]) { unsafe { self.rt.DrawTextLayout(Vector2 { x, y: y - l.1 }, &l.0, self.b(c), D2D1_DRAW_TEXT_OPTIONS_NONE) } }
}

impl Drop for Canvas {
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
        let r = Fonts::new().unwrap();
        for (fam, wt, st) in [(w!("Archivo"), DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STRETCH_NORMAL), (w!("Archivo"), DWRITE_FONT_WEIGHT_EXTRA_BOLD, DWRITE_FONT_STRETCH_EXPANDED),
            (w!("Figtree"), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_STRETCH_NORMAL), (w!("Figtree"), DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STRETCH_NORMAL)] {
            unsafe {
                let (mut i, mut ok) = (0u32, BOOL(0));
                r.coll.FindFamilyName(fam, &mut i, &mut ok).unwrap();
                let f = r.coll.GetFontFamily(i).unwrap().GetFirstMatchingFont(wt, st, DWRITE_FONT_STYLE_NORMAL).unwrap();
                assert!(ok.as_bool() && f.GetWeight() == wt && f.GetStretch() == st);
            }
        }
    }
}
