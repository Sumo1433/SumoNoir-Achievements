// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Text as a coverage mask. On Windows, GDI draws it with the theme’s font (font linking
//! covers Chinese); elsewhere (tests and previews) fontdue does, with a font from the system.

/// A line of text: `w` x `h` coverage values, 0 to 255.
pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub a: Vec<u8>,
}

#[cfg(windows)]
mod imp {
    use super::Mask;
    use crate::win::*;
    use std::{cell::RefCell, collections::HashMap, ffi::c_void, rc::Rc};

    const DT_CALCRECT: u32 = 0x400;
    const DT_SINGLELINE: u32 = 0x20;
    const DT_NOPREFIX: u32 = 0x800;

    struct Dc {
        dc: HANDLE,
        font: HANDLE,
        old: HANDLE,
    }
    impl Dc {
        // Measuring, ellipsizing and rendering a label all use the same font.
        // The bitmap is always deselected before returning a mask.
        fn cached(px: f32, weight: u16) -> Rc<Self> {
            thread_local! {
                static FONTS:RefCell<HashMap<(i32,u16,bool),Rc<Dc>>>=RefCell::new(HashMap::new());
            }
            FONTS.with(|fonts| {
                let mut fonts = fonts.borrow_mut();
                let key = ((px * 2.0).round() as i32, weight, super::OWN_FONT.get());
                if fonts.len() >= 48 && !fonts.contains_key(&key) {
                    fonts.clear();
                }
                Rc::clone(
                    fonts
                        .entry(key)
                        .or_insert_with(|| Rc::new(Dc::new(px, weight))),
                )
            })
        }
        fn new(px: f32, weight: u16) -> Dc {
            unsafe {
                let dc = CreateCompatibleDC(std::ptr::null_mut());
                let face = wide(if super::OWN_FONT.get() {
                    "Segoe UI"
                } else {
                    "Arial"
                });
                // ANTIALIASED_QUALITY: grey coverage that keeps its shape on any background
                let font = CreateFontW(
                    -((px * 2.0).round() as i32),
                    0,
                    0,
                    0,
                    weight as i32,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    4,
                    0,
                    face.as_ptr(),
                );
                let old = SelectObject(dc, font);
                Dc { dc, font, old }
            }
        }
        fn size(&self, s: &[u16]) -> (i32, i32) {
            let mut r = RECT::default();
            unsafe {
                DrawTextW(
                    self.dc,
                    s.as_ptr(),
                    s.len() as i32,
                    &mut r,
                    DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
                )
            };
            (r.right - r.left, r.bottom - r.top)
        }
    }
    impl Drop for Dc {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.dc, self.old);
                DeleteObject(self.font);
                DeleteDC(self.dc);
            }
        }
    }

    pub fn width(s: &str, px: f32, weight: u16) -> f32 {
        let w: Vec<u16> = s.encode_utf16().collect();
        Dc::cached(px, weight).size(&w).0 as f32 * 0.5
    }

    pub fn render(s: &str, px: f32, weight: u16) -> Mask {
        let t: Vec<u16> = s.encode_utf16().collect();
        let d = Dc::cached(px, weight);
        let (w, h) = d.size(&t);
        // At small sizes GDI can return binary glyphs even with antialiasing.
        // Draw once at twice the resolution, then cache the reduced coverage.
        let (w, h) = ((w.max(1) + 5) & !1, (h.max(1) + 1) & !1);
        unsafe {
            let bi = BITMAPINFOHEADER {
                size: 40,
                width: w,
                height: -h,
                planes: 1,
                bit_count: 32,
                compression: 0,
                size_image: 0,
                xppm: 0,
                yppm: 0,
                clr_used: 0,
                clr_important: 0,
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(d.dc, &bi, 0, &mut bits, std::ptr::null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                return Mask {
                    w: 1,
                    h: 1,
                    a: vec![0],
                };
            }
            let old = SelectObject(d.dc, bmp);
            std::ptr::write_bytes(bits as *mut u32, 0, (w * h) as usize);
            SetBkMode(d.dc, 1);
            SetTextColor(d.dc, 0x00ff_ffff);
            let mut r = RECT {
                left: 2,
                top: 0,
                right: w,
                bottom: h,
            };
            DrawTextW(
                d.dc,
                t.as_ptr(),
                t.len() as i32,
                &mut r,
                DT_SINGLELINE | DT_NOPREFIX,
            );
            GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
            let stride = w as usize;
            let mut a = Vec::with_capacity(px.len() / 4);
            for pair in px.chunks_exact(stride * 2) {
                let green = |i: usize| (pair[i] >> 8) & 255;
                for x in (0..stride).step_by(2) {
                    a.push(
                        ((green(x) + green(x + 1) + green(x + stride) + green(x + stride + 1) + 2)
                            / 4) as u8,
                    );
                }
            }
            SelectObject(d.dc, old);
            DeleteObject(bmp);
            Mask {
                w: w as usize / 2,
                h: h as usize / 2,
                a,
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Mask;
    use std::sync::OnceLock;

    const REGULAR: [&str; 3] = [
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ];
    const BOLD: [&str; 3] = [
        "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ];

    fn load(env: &str, list: &[&str]) -> Option<fontdue::Font> {
        let paths = std::env::var(env)
            .ok()
            .into_iter()
            .chain(list.iter().map(|s| s.to_string()));
        for p in paths {
            if let Ok(b) = std::fs::read(&p) {
                if let Ok(f) = fontdue::Font::from_bytes(b, fontdue::FontSettings::default()) {
                    return Some(f);
                }
            }
        }
        None
    }

    fn font(bold: bool) -> Option<&'static fontdue::Font> {
        static R: OnceLock<Option<fontdue::Font>> = OnceLock::new();
        static B: OnceLock<Option<fontdue::Font>> = OnceLock::new();
        if bold {
            B.get_or_init(|| load("ACH_FONT_BOLD", &BOLD).or_else(|| load("ACH_FONT", &REGULAR)))
                .as_ref()
        } else {
            R.get_or_init(|| load("ACH_FONT", &REGULAR)).as_ref()
        }
    }

    pub fn width(s: &str, px: f32, weight: u16) -> f32 {
        let Some(f) = font(weight >= 600) else {
            return s.chars().count() as f32 * px * 0.55;
        };
        s.chars().map(|c| f.metrics(c, px).advance_width).sum()
    }

    pub fn render(s: &str, px: f32, weight: u16) -> Mask {
        let Some(f) = font(weight >= 600) else {
            return Mask {
                w: 1,
                h: 1,
                a: vec![0],
            };
        };
        let lm = f.horizontal_line_metrics(px).unwrap();
        let h = (lm.ascent - lm.descent).ceil().max(1.0) as usize;
        let w = width(s, px, weight).ceil() as usize + 2;
        let mut a = vec![0u8; w * h];
        let mut x = 1.0f32;
        for c in s.chars() {
            let (m, bmp) = f.rasterize(c, px);
            let gx = (x + m.xmin as f32).round() as i32;
            let gy = (lm.ascent - m.height as f32 - m.ymin as f32).round() as i32;
            for yy in 0..m.height {
                for xx in 0..m.width {
                    let (tx, ty) = (gx + xx as i32, gy + yy as i32);
                    if tx >= 0 && ty >= 0 && (tx as usize) < w && (ty as usize) < h {
                        let i = ty as usize * w + tx as usize;
                        a[i] = a[i].max(bmp[yy * m.width + xx]);
                    }
                }
            }
            x += m.advance_width;
        }
        Mask { w, h, a }
    }
}

use std::{cell::RefCell, collections::HashMap, sync::Arc};

// All measurements and masks in a drawing pass use the same face, including
// shared controls. Restore the previous face before drawing another theme.
thread_local! {
    static OWN_FONT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) struct FontGuard(bool);

pub(crate) fn own_font() -> FontGuard {
    FontGuard(OWN_FONT.replace(true))
}

impl Drop for FontGuard {
    fn drop(&mut self) {
        OWN_FONT.set(self.0);
    }
}

type TextKey = (String, u32, u16, bool);
// GDI masks are immutable. Keep a bounded, per-render-thread cache, including measurements:
// animation must not create hundreds of DCs and bitmaps on every frame.
thread_local! {
    static MASKS: RefCell<HashMap<TextKey, Arc<Mask>>> = RefCell::new(HashMap::new());
    static WIDTHS: RefCell<HashMap<TextKey, f32>> = RefCell::new(HashMap::new());
}

pub fn width(s: &str, px: f32, weight: u16) -> f32 {
    // An empty UTF-16 vector has no readable address to pass to DrawTextW.
    if s.is_empty() {
        return 0.0;
    }
    WIDTHS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let key = (s.to_string(), px.to_bits(), weight, OWN_FONT.get());
        if let Some(w) = cache.get(&key) {
            return *w;
        }
        let w = imp::width(s, px, weight);
        if cache.len() >= 4096 {
            cache.clear();
        }
        cache.insert(key, w);
        w
    })
}

pub fn render(s: &str, px: f32, weight: u16) -> Arc<Mask> {
    if s.is_empty() {
        return Arc::new(Mask {
            w: 0,
            h: 0,
            a: vec![],
        });
    }
    MASKS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let key = (s.to_string(), px.to_bits(), weight, OWN_FONT.get());
        if let Some(mask) = cache.get(&key) {
            return Arc::clone(mask);
        }
        let mask = Arc::new(imp::render(s, px, weight));
        if cache.len() >= 2048 {
            cache.clear();
        }
        cache.insert(key, Arc::clone(&mask));
        mask
    })
}

/// `s` cut to fit `max` pixels, with an ellipsis when cut.
pub fn fit(s: &str, px: f32, weight: u16, max: f32) -> String {
    if width(s, px, weight) <= max {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let t: String = chars[..mid]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_string()
            + "…";
        if width(&t, px, weight) <= max {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    chars[..lo]
        .iter()
        .collect::<String>()
        .trim_end()
        .to_string()
        + "…"
}

#[test]
fn missing_caption_is_empty() {
    assert_eq!(width("", 18.0, 400), 0.0);
    assert!(render("", 18.0, 400).a.is_empty());
}
