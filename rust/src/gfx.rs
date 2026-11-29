//! Dessin GDI+ minimal : GDI+ n'est chargé que tant qu'une fenêtre est ouverte (mémoire).

use std::cell::Cell;
use std::ptr::{null, null_mut};
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Couleurs du thème clair ou sombre (0xAARRGGBB).
pub struct Theme {
    pub back: u32,
    pub nav: u32,
    pub card: u32,
    pub hover: u32,
    pub border: u32,
    pub text: u32,
    pub sub: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub green: u32,
    pub dim: u32,
}

pub fn theme(light: bool) -> Theme {
    if light {
        Theme {
            back: 0xFFF4F5F8, nav: 0xFFEBEDF2, card: 0xFFFFFFFF, hover: 0xFFEEF2F9, border: 0x12000000, text: 0xFF171A21,
            sub: 0xFF5B6270, accent: 0xFF2563EB, on_accent: 0xFFFFFFFF, green: 0xFF12874A, dim: 0xFF858B96,
        }
    } else {
        Theme {
            back: 0xFF16181D, nav: 0xFF111317, card: 0xFF20232A, hover: 0xFF2A2E37, border: 0x14FFFFFF, text: 0xFFF5F7FA,
            sub: 0xFFA3AAB8, accent: 0xFF5B9DFF, on_accent: 0xFFFFFFFF, green: 0xFF3DDC84, dim: 0xFF737A87,
        }
    }
}

/// Mélange `top` à `amount` sur 255 dans `base`.
fn blend(base: u32, top: u32, amount: u32) -> u32 {
    let mix = |shift: u32| ((((base >> shift) & 0xFF) * (255 - amount) + ((top >> shift) & 0xFF) * amount) / 255) << shift;
    0xFF00_0000 | mix(16) | mix(8) | mix(0)
}

/// Vrai si un texte sombre se lit mieux sur ce fond.
pub fn is_light(color: u32) -> bool {
    let part = |shift: u32| (color >> shift) & 0xFF;
    part(16) * 299 + part(8) * 587 + part(0) * 114 > 150_000
}

/// Thème clair ou sombre, avec éventuellement un fond imposé (celui de la barre des tâches).
pub fn theme_on(light: bool, back: Option<u32>) -> Theme {
    let Some(back) = back else { return theme(light) };
    let light = is_light(back);
    let mut t = theme(light);
    let toward = if light { 0xFFFFFF } else { 0xFFFFFF };
    t.back = back;
    t.card = blend(back, toward, if light { 140 } else { 22 });
    t.hover = blend(back, toward, if light { 200 } else { 40 });
    if !light {
        t.sub = 0xFFD6D6D6;
        t.dim = 0xFFA0A0A0;
    }
    t
}

/// Manière de composer le panneau avec ce qu'il recouvre.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Solid,
    /// Aucun fond : texte posé sur l'écran.
    Clear,
}

pub fn theme_for(style: Style, light: bool, back: Option<u32>) -> Theme {
    let mut t = theme_on(light, back);
    if style == Style::Clear {
        // presque invisible mais pas nul : le panneau reçoit encore les clics
        t.back = 0x01000000;
        t.card = 0x01000000;
        t.hover = 0x40000000;
        t.border = 0x00000000;
        t.sub = 0xFFE4E4E4;
        t.dim = 0xFFB4B4B4;
    }
    t
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}

thread_local!(static USERS: Cell<(u32, usize)> = const { Cell::new((0, 0)) });

/// À appeler quand une fenêtre s'ouvre ; `release` quand elle se ferme.
pub fn acquire() {
    USERS.with(|u| {
        let (mut count, mut token) = u.get();
        if count == 0 {
            let mut input: GdiplusStartupInput = unsafe { std::mem::zeroed() };
            input.GdiplusVersion = 1;
            unsafe { GdiplusStartup(&mut token, &input, null_mut()) };
        }
        count += 1;
        u.set((count, token));
    });
}

pub fn release() {
    USERS.with(|u| {
        let (count, token) = u.get();
        if count == 1 {
            unsafe { GdiplusShutdown(token) };
        }
        u.set((count.saturating_sub(1), token));
    });
}

pub struct Canvas {
    g: *mut GpGraphics,
    /// Largeur à refléter pour les langues écrites de droite à gauche.
    mirror: Option<f32>,
    /// Ombre sous le texte, pour rester lisible sans fond.
    shadow: std::cell::Cell<bool>,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

impl Canvas {
    unsafe fn new(g: *mut GpGraphics, scale: f32) -> Canvas {
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetTextRenderingHint(g, TextRenderingHintClearTypeGridFit);
        GdipScaleWorldTransform(g, scale, scale, MatrixOrderPrepend);
        Canvas { g, mirror: None, shadow: std::cell::Cell::new(false) }
    }

    /// Les mises en page sont écrites de gauche à droite : ceci les retourne dans une fenêtre de cette largeur.
    /// Décale l'origine (aperçus).
    pub fn shift(&self, x: f32, y: f32) {
        unsafe { GdipTranslateWorldTransform(self.g, x, y, MatrixOrderPrepend) };
    }

    /// Sur un fond transparent, ClearType rend mal : lissage ordinaire, avec une ombre si demandé.
    pub fn over_transparency(&self, shadow: bool) {
        unsafe { GdipSetTextRenderingHint(self.g, TextRenderingHintAntiAliasGridFit) };
        self.shadow.set(shadow);
    }

    pub fn mirrored(&mut self, width: f32) {
        self.mirror = crate::i18n::is_rtl().then_some(width);
    }

    fn flip(&self, r: Rect) -> Rect {
        self.mirror.map_or(r, |width| rect(width - r.x - r.w, r.y, r.w, r.h))
    }

    fn flip_x(&self, x: f32) -> f32 {
        self.mirror.map_or(x, |width| width - x)
    }

    unsafe fn path(&self, r: Rect, radius: f32) -> *mut GpPath {
        let mut path = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        let d = (radius * 2.0).min(r.w).min(r.h).max(0.1);
        GdipAddPathArc(path, r.x, r.y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, r.x + r.w - d, r.y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, r.x + r.w - d, r.y + r.h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, r.x, r.y + r.h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
        path
    }

    pub fn fill(&self, r: Rect, radius: f32, color: u32) {
        let r = self.flip(r);
        unsafe {
            let mut brush = null_mut();
            GdipCreateSolidFill(color, &mut brush);
            let path = self.path(r, radius);
            GdipFillPath(self.g, brush.cast(), path);
            GdipDeletePath(path);
            GdipDeleteBrush(brush.cast());
        }
    }

    fn with_pen(&self, color: u32, width: f32, draw: impl FnOnce(*mut GpPen)) {
        unsafe {
            let mut pen = null_mut();
            GdipCreatePen1(color, width, UnitPixel, &mut pen);
            draw(pen);
            GdipDeletePen(pen);
        }
    }

    pub fn stroke(&self, r: Rect, radius: f32, color: u32, width: f32) {
        let r = self.flip(r);
        self.with_pen(color, width, |pen| unsafe {
            let path = self.path(r, radius);
            GdipDrawPath(self.g, pen, path);
            GdipDeletePath(path);
        });
    }

    pub fn line(&self, from: (f32, f32), to: (f32, f32), color: u32, width: f32) {
        self.with_pen(color, width, |pen| unsafe {
            GdipDrawLine(self.g, pen, self.flip_x(from.0), from.1, self.flip_x(to.0), to.1);
        });
    }

    pub fn arc(&self, r: Rect, start: f32, sweep: f32, color: u32, width: f32) {
        let r = self.flip(r);
        self.with_pen(color, width, |pen| unsafe {
            GdipDrawArc(self.g, pen, r.x, r.y, r.w, r.h, start, sweep);
        });
    }

    /// Arc épais à bouts ronds (jauge).
    pub fn gauge(&self, r: Rect, start: f32, sweep: f32, color: u32, width: f32) {
        let r = self.flip(r);
        self.with_pen(color, width, |pen| unsafe {
            GdipSetPenLineCap197819(pen, LineCapRound, LineCapRound, DashCapRound);
            GdipDrawArc(self.g, pen, r.x, r.y, r.w, r.h, start, sweep);
        });
    }

    /// Surface pleine sous une courbe, jusqu'à la ligne `base`.
    pub fn area(&self, points: &[(f32, f32)], base: f32, color: u32) {
        let (Some(first), Some(last)) = (points.first(), points.last()) else { return };
        let outline: Vec<PointF> = std::iter::once((first.0, base))
            .chain(points.iter().copied())
            .chain([(last.0, base)])
            .map(|(x, y)| PointF { X: self.flip_x(x), Y: y })
            .collect();
        unsafe {
            let mut brush = null_mut();
            GdipCreateSolidFill(color, &mut brush);
            GdipFillPolygon(self.g, brush.cast(), outline.as_ptr(), outline.len() as i32, FillModeAlternate);
            GdipDeleteBrush(brush.cast());
        }
    }

    fn text_with(&self, family: &str, r: Rect, text: &str, size: f32, color: u32, align: Align) {
        let r = self.flip(r);
        // un texte arabe ou hébreu se lit de droite à gauche ; un nombre ou un nom latin change seulement de côté
        let rtl_text = self.mirror.is_some() && text.chars().any(|c| ('\u{0590}'..='\u{08FF}').contains(&c));
        let align = match align {
            Align::Left if self.mirror.is_some() && !rtl_text => Align::Right,
            Align::Right if self.mirror.is_some() && !rtl_text => Align::Left,
            other => other,
        };
        unsafe {
            let name = wide(family);
            let mut font_family = null_mut();
            if GdipCreateFontFamilyFromName(name.as_ptr(), null_mut(), &mut font_family) != 0 {
                let fallback = wide("Segoe UI");
                GdipCreateFontFamilyFromName(fallback.as_ptr(), null_mut(), &mut font_family);
            }
            let mut font = null_mut();
            GdipCreateFont(font_family, size, 0, UnitPixel, &mut font);
            let mut format = null_mut();
            let direction = if rtl_text { StringFormatFlagsDirectionRightToLeft } else { 0 };
            GdipCreateStringFormat(StringFormatFlagsNoWrap | direction, 0, &mut format);
            let alignment = match align {
                Align::Left => StringAlignmentNear,
                Align::Center => StringAlignmentCenter,
                Align::Right => StringAlignmentFar,
            };
            GdipSetStringFormatAlign(format, alignment);
            GdipSetStringFormatLineAlign(format, StringAlignmentCenter);
            GdipSetStringFormatTrimming(format, StringTrimmingEllipsisCharacter);
            let text = wide(text);
            let draw = |dx: f32, color: u32| {
                let mut brush = null_mut();
                GdipCreateSolidFill(color, &mut brush);
                let layout = RectF { X: r.x + dx, Y: r.y + dx, Width: r.w, Height: r.h };
                GdipDrawString(self.g, text.as_ptr(), -1, font, &layout, format, brush.cast());
                GdipDeleteBrush(brush.cast());
            };
            if self.shadow.get() {
                draw(1.0, 0xD0000000);
            }
            draw(0.0, color);
            GdipDeleteStringFormat(format);
            GdipDeleteFont(font);
            GdipDeleteFontFamily(font_family);
        }
    }

    pub fn text(&self, r: Rect, text: &str, size: f32, color: u32, align: Align) {
        self.text_with(crate::i18n::font(), r, text, size, color, align);
    }

    pub fn strong(&self, r: Rect, text: &str, size: f32, color: u32, align: Align) {
        let family = if crate::i18n::font() == "Segoe UI" { "Segoe UI Semibold" } else { crate::i18n::font() };
        self.text_with(family, r, text, size, color, align);
    }

    /// Icône de la police système de Windows 11.
    pub fn symbol(&self, r: Rect, symbol: char, size: f32, color: u32) {
        self.text_with("Segoe Fluent Icons", r, &symbol.to_string(), size, color, Align::Center);
    }
}

/// Dessine dans la fenêtre pendant WM_PAINT, via une image en mémoire (pas de scintillement).
pub fn paint(window: HWND, scale: f32, draw: impl FnOnce(&mut Canvas)) {
    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let screen = BeginPaint(window, &mut ps);
        let mut client = std::mem::zeroed();
        windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(window, &mut client);
        let memory = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, client.right.max(1), client.bottom.max(1));
        let old = SelectObject(memory, bitmap);
        let mut g = null_mut();
        if GdipCreateFromHDC(memory, &mut g) == 0 {
            draw(&mut Canvas::new(g, scale));
            GdipDeleteGraphics(g);
        }
        BitBlt(screen, 0, 0, client.right, client.bottom, memory, 0, 0, SRCCOPY);
        SelectObject(memory, old);
        DeleteObject(bitmap);
        DeleteDC(memory);
        EndPaint(window, &ps);
    }
}

/// Rejoue un dessin sur une image (sans rien afficher), pour connaître les zones cliquables.
pub fn on_image(bitmap: *mut GpBitmap, draw: impl FnOnce(&mut Canvas)) {
    unsafe {
        let mut g = null_mut();
        if GdipGetImageGraphicsContext(bitmap.cast(), &mut g) == 0 {
            draw(&mut Canvas::new(g, 1.0));
            GdipDeleteGraphics(g);
        }
    }
}

/// Dessine dans un fichier PNG (aperçus de vérification).
pub fn render_png(path: &str, width: f32, height: f32, scale: f32, draw: impl FnOnce(&mut Canvas)) -> bool {
    const PNG: GUID = GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
    const ARGB32: i32 = 0x26200A;
    acquire();
    let ok = unsafe {
        let mut bitmap = null_mut();
        GdipCreateBitmapFromScan0((width * scale) as i32, (height * scale) as i32, 0, ARGB32, null(), &mut bitmap);
        let mut g = null_mut();
        GdipGetImageGraphicsContext(bitmap.cast(), &mut g);
        draw(&mut Canvas::new(g, scale));
        GdipDeleteGraphics(g);
        let file = wide(path);
        let status = GdipSaveImageToFile(bitmap.cast(), file.as_ptr(), &PNG, null());
        GdipDisposeImage(bitmap.cast());
        status == 0
    };
    release();
    ok
}

/// Image 32 bits avec transparence (alpha prémultiplié), dessinée puis confiée à `use_it`.
unsafe fn with_argb(width: i32, height: i32, scale: f32, draw: impl FnOnce(&mut Canvas), use_it: impl FnOnce(HDC)) {
    const PARGB32: i32 = 0x000E200B;
    let (width, height) = (width.max(1), height.max(1));
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let mut bits: *mut core::ffi::c_void = null_mut();
    let section = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if section.is_null() || bits.is_null() {
        return;
    }
    let memory = CreateCompatibleDC(null_mut());
    let old = SelectObject(memory, section);
    let mut image = null_mut();
    if GdipCreateBitmapFromScan0(width, height, width * 4, PARGB32, bits as *const u8, &mut image) == 0 {
        let mut g = null_mut();
        if GdipGetImageGraphicsContext(image.cast(), &mut g) == 0 {
            draw(&mut Canvas::new(g, scale));
            GdipDeleteGraphics(g);
        }
        GdipDisposeImage(image.cast());
        GdiFlush();
        use_it(memory);
    }
    SelectObject(memory, old);
    DeleteDC(memory);
    DeleteObject(section);
}

/// Fenêtre « en couches » : chaque point garde sa transparence.
pub fn present_layered(window: HWND, scale: f32, draw: impl FnOnce(&mut Canvas)) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, UpdateLayeredWindow, ULW_ALPHA};
    unsafe {
        let mut client = std::mem::zeroed();
        GetClientRect(window, &mut client);
        let size = windows_sys::Win32::Foundation::SIZE { cx: client.right, cy: client.bottom };
        with_argb(size.cx, size.cy, scale, draw, |memory| {
            let origin = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
            // 0 : mélange « source au-dessus » ; 1 : alpha par point
            let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
            UpdateLayeredWindow(window, null_mut(), null(), &size, memory, &origin, 0, &blend, ULW_ALPHA);
        });
    }
}

