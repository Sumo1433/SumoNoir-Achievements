// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! A small software canvas: antialiased shapes, gradients, soft shadows, images and text,
//! composited with straight "over". The result goes to a layered window as premultiplied BGRA.
#![allow(clippy::too_many_arguments)]
use crate::text;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgba(pub f32, pub f32, pub f32, pub f32);

impl Rgba {
    pub const fn hex(v: u32) -> Rgba {
        Rgba(
            ((v >> 16) & 255) as f32 / 255.0,
            ((v >> 8) & 255) as f32 / 255.0,
            (v & 255) as f32 / 255.0,
            1.0,
        )
    }
    pub const fn a(self, a: f32) -> Rgba {
        Rgba(self.0, self.1, self.2, a)
    }
    pub fn mix(self, o: Rgba, t: f32) -> Rgba {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Rgba(
            l(self.0, o.0),
            l(self.1, o.1),
            l(self.2, o.2),
            l(self.3, o.3),
        )
    }
}

#[derive(Clone, Copy)]
pub enum Paint {
    Solid(Rgba),
    /// From `0` at (x0, y0) to `1` at (x1, y1).
    Linear(Rgba, Rgba, f32, f32, f32, f32),
}

impl Paint {
    fn at(&self, x: f32, y: f32) -> Rgba {
        match *self {
            Paint::Solid(c) => c,
            Paint::Linear(a, b, x0, y0, x1, y1) => {
                let (dx, dy) = (x1 - x0, y1 - y0);
                let t = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy).max(1e-6))
                    .clamp(0.0, 1.0);
                a.mix(b, t)
            }
        }
    }
}

impl From<Rgba> for Paint {
    fn from(c: Rgba) -> Paint {
        Paint::Solid(c)
    }
}

pub struct Image {
    pub w: usize,
    pub h: usize,
    /// straight RGBA, 0 to 255
    pub px: Vec<[u8; 4]>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone)]
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// premultiplied RGBA, 0 to 1
    px: std::sync::Arc<Vec<[f32; 4]>>,
    patches: Vec<(usize, [f32; 4])>,
    opacity: f32,
    underlay: Option<std::sync::Arc<Vec<[f32; 4]>>>,
    entrance: Option<Entrance>,
    rows: Option<Rows>,
}

#[derive(Clone, Copy)]
struct Entrance {
    alpha: f32,
    dx: f32,
    dy: f32,
    scale: f32,
}
#[derive(Clone)]
struct Rows {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    step: f32,
    gap: f32,
    cols: usize,
    times: Vec<f32>,
}

/// `f(0..n)` worked out on a few threads: a moving list frame is a million pixels.
fn par_map<T: Send + Copy + Default>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let mut out = vec![T::default(); n];
    let threads = std::thread::available_parallelism()
        .map_or(1, |t| t.get())
        .clamp(1, 8);
    let chunk = n.div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        for (k, part) in out.chunks_mut(chunk).enumerate() {
            let f = &f;
            scope.spawn(move || {
                for (j, v) in part.iter_mut().enumerate() {
                    *v = f(k * chunk + j);
                }
            });
        }
    });
    out
}

/// Signed distance from (px, py) to a rounded rectangle; negative inside.
fn rrect_sd(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let qx = (px - (x + w / 2.0)).abs() - (w / 2.0 - r);
    let qy = (py - (y + h / 2.0)).abs() - (h / 2.0 - r);
    if qx <= 0.0 || qy <= 0.0 {
        qx.max(qy) - r
    } else {
        (qx * qx + qy * qy).sqrt() - r
    }
}

/// Quantize premultiplied floats four channels at a time. SSE2 is part of
/// x86-64, including low-end machines. Other targets use the scalar path.
#[inline]
fn pack_line(dst: &mut [u32], src: &[[f32; 4]], alpha: f32) {
    // Convert four neighbouring pixels together to amortize the packing operations.
    #[cfg(target_arch = "x86_64")]
    let (dst, src) = {
        use std::arch::x86_64::*;
        let n = dst.len().min(src.len()) / 4 * 4;
        for (d, pixels) in dst[..n].chunks_exact_mut(4).zip(src[..n].chunks_exact(4)) {
            // SAFETY: each input holds four f32s, the output holds four u32s.
            // Both loads and the store permit unaligned addresses.
            unsafe {
                let convert = |pixel: &[f32; 4]| {
                    let v = _mm_mul_ps(_mm_loadu_ps(pixel.as_ptr()), _mm_set1_ps(alpha));
                    let v = _mm_add_ps(_mm_mul_ps(v, _mm_set1_ps(255.0)), _mm_set1_ps(0.5));
                    _mm_cvttps_epi32(_mm_shuffle_ps::<0xc6>(v, v))
                };
                let a = _mm_packs_epi32(convert(&pixels[0]), convert(&pixels[1]));
                let b = _mm_packs_epi32(convert(&pixels[2]), convert(&pixels[3]));
                _mm_storeu_si128(d.as_mut_ptr().cast(), _mm_packus_epi16(a, b));
            }
        }
        (&mut dst[n..], &src[n..])
    };
    for (d, p) in dst.iter_mut().zip(src) {
        let q = |v: f32| (v * alpha * 255.0 + 0.5) as u32;
        *d = q(p[3]) << 24 | q(p[0]) << 16 | q(p[1]) << 8 | q(p[2]);
    }
}

impl Canvas {
    /// Remember the panel behind its content, sharing the buffer until drawing resumes.
    pub fn mark_underlay(&mut self) {
        self.underlay = Some(std::sync::Arc::clone(&self.px));
    }

    pub fn animate_rows(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        step: f32,
        gap: f32,
        cols: usize,
        times: Vec<f32>,
    ) {
        if times.iter().any(|t| *t < 0.999) {
            self.rows = Some(Rows {
                x,
                y,
                w,
                h,
                step,
                gap,
                cols,
                times,
            });
        }
    }

    pub fn background_strip(&self, x: usize, y: usize, w: usize, h: usize) -> Canvas {
        let mut out = Canvas::new(w, h);
        let src = self.underlay.as_ref().unwrap_or(&self.px);
        let dest = std::sync::Arc::make_mut(&mut out.px);
        for row in 0..h {
            dest[row * w..(row + 1) * w]
                .copy_from_slice(&src[(row + y) * self.w + x..(row + y) * self.w + x + w]);
        }
        out
    }

    pub fn patch_region(&mut self, src: &Canvas, x: usize, y: usize) {
        for sy in 0..src.h.min(self.h.saturating_sub(y)) {
            for sx in 0..src.w.min(self.w.saturating_sub(x)) {
                self.patches
                    .push(((y + sy) * self.w + x + sx, src.output_pixel(sx, sy)));
            }
        }
    }

    pub fn patch_over(&mut self, src: &Canvas, x: usize, y: usize) {
        let mut patches = src.patches.iter().peekable();
        for sy in 0..src.h.min(self.h.saturating_sub(y)) {
            for sx in 0..src.w.min(self.w.saturating_sub(x)) {
                let i = (y + sy) * self.w + x + sx;
                let j = sy * src.w + sx;
                while patches.peek().is_some_and(|p| p.0 < j) {
                    patches.next();
                }
                let a = if src.entrance.is_some() || src.rows.is_some() {
                    src.output_pixel(sx, sy)
                } else if patches.peek().is_some_and(|p| p.0 == j) {
                    patches.next().unwrap().1
                } else {
                    src.px[j]
                };
                let b = self.px[i];
                if a[3] > 0.0 {
                    self.patches.push((
                        i,
                        [
                            a[0] + b[0] * (1.0 - a[3]),
                            a[1] + b[1] * (1.0 - a[3]),
                            a[2] + b[2] * (1.0 - a[3]),
                            a[3] + b[3] * (1.0 - a[3]),
                        ],
                    ));
                }
            }
        }
    }

    /// The pixel at `i`, patch or not.
    fn patched(&self, i: usize) -> [f32; 4] {
        self.patches
            .binary_search_by_key(&i, |p| p.0)
            .map_or(self.px[i], |k| self.patches[k].1)
    }

    fn sample(&self, x: usize, y: usize) -> [f32; 4] {
        self.sample_by(x, y, |i| self.patched(i))
    }

    fn sample_by(&self, x: usize, y: usize, base: impl Fn(usize) -> [f32; 4]) -> [f32; 4] {
        let i = y * self.w + x;
        let mut p = base(i);
        if let (Some(rows), Some(bg)) = (&self.rows, &self.underlay) {
            let row = ((y as f32 - rows.y + 1.0) / rows.step).floor();
            let col = ((x as f32 - rows.x + 1.0) / (rows.w + rows.gap)).floor();
            if row >= 0.0
                && col >= 0.0
                && (col as usize) < rows.cols
                && x as f32 >= rows.x - 1.0
                && y as f32 >= rows.y - 1.0
            {
                let slot = row as usize * rows.cols + col as usize;
                if let Some(t) = rows.times.get(slot) {
                    let top = rows.y + row * rows.step;
                    if (y as f32) < top + rows.step {
                        let sy = y as f32 - ((1.0 - t) * 12.0).round();
                        let backdrop = bg[i];
                        p = backdrop;
                        if sy >= top - 1.0
                            && sy < top + rows.h + 1.0
                            && (x as f32) < rows.x + col * (rows.w + rows.gap) + rows.w + 1.0
                        {
                            let src = base(sy as usize * self.w + x);
                            p = std::array::from_fn(|k| src[k] * t + backdrop[k] * (1.0 - t));
                        }
                    }
                }
            }
        }
        p
    }

    fn output_pixel(&self, x: usize, y: usize) -> [f32; 4] {
        if let Some(e) = self.entrance {
            let fx = (x as f32 - e.dx - self.w as f32 * 0.5) / e.scale + self.w as f32 * 0.5;
            let fy = (y as f32 - e.dy - self.h as f32 * 0.5) / e.scale + self.h as f32 * 0.5;
            if fx < 0.0 || fy < 0.0 || fx >= self.w as f32 || fy >= self.h as f32 {
                return [0.0; 4];
            }
            self.sample(fx as usize, fy as usize).map(|v| v * e.alpha)
        } else {
            self.sample(x, y)
        }
    }

    /// Every pixel as `output_pixel` gives it, worked out in a few passes instead of a lookup
    /// in the patches for each (a list frame in motion went from 150 ms to a few).
    fn resolved(&self) -> Vec<[f32; 4]> {
        let mut flat = self.px.as_ref().clone();
        for (i, v) in &self.patches {
            flat[*i] = *v;
        }
        let sampled = match &self.rows {
            Some(_) => par_map(self.w * self.h, |i| {
                self.sample_by(i % self.w, i / self.w, |k| flat[k])
            }),
            None => flat,
        };
        let Some(e) = self.entrance else {
            return sampled;
        };
        par_map(self.w * self.h, |i| {
            let (x, y) = (i % self.w, i / self.w);
            let fx = (x as f32 - e.dx - self.w as f32 * 0.5) / e.scale + self.w as f32 * 0.5;
            let fy = (y as f32 - e.dy - self.h as f32 * 0.5) / e.scale + self.h as f32 * 0.5;
            if fx < 0.0 || fy < 0.0 || fx >= self.w as f32 || fy >= self.h as f32 {
                return [0.0; 4];
            }
            sampled[fy as usize * self.w + fx as usize].map(|v| v * e.alpha)
        })
    }

    pub fn finish_patches(&mut self) {
        self.patches.sort_unstable_by_key(|p| p.0);
    }
    /// Composite a rendered panel without round-tripping through an image file.
    pub fn place(&mut self, src: &Canvas, x: usize, y: usize) {
        for sy in 0..src.h.min(self.h.saturating_sub(y)) {
            for sx in 0..src.w.min(self.w.saturating_sub(x)) {
                let p = src.output_pixel(sx, sy);
                if p[3] > 0.0 {
                    self.over(
                        x + sx,
                        y + sy,
                        Rgba(p[0] / p[3], p[1] / p[3], p[2] / p[3], p[3]),
                        1.0,
                    );
                }
            }
        }
    }

    /// A restrained travelling reflection, clipped analytically to this surface.
    pub fn sheen(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, phase: f32, strength: f32) {
        let band = (w * 0.18).max(18.0);
        let centre = x - band + phase.rem_euclid(1.0) * (w + band * 2.0);
        if std::sync::Arc::strong_count(&self.px) > 1 {
            // Cached surfaces share their large immutable buffer. A glint changes only a
            // narrow strip, so store those pixels separately rather than copy 16 MB/frame.
            for py in y.max(0.0) as usize..((y + h).ceil().max(0.0) as usize).min(self.h) {
                for px in (centre - band).max(x).max(0.0) as usize
                    ..((centre + band).min(x + w).ceil().max(0.0) as usize).min(self.w)
                {
                    let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                    let t =
                        (1.0 - ((fx - centre + (fy - y - h * 0.5) * 0.3) / band).abs()).max(0.0);
                    let a =
                        t * t * strength * (0.5 - rrect_sd(fx, fy, x, y, w, h, r)).clamp(0.0, 1.0);
                    if a > 0.0 {
                        let i = py * self.w + px;
                        let p = self.px[i];
                        self.patches.push((
                            i,
                            [
                                a + p[0] * (1.0 - a),
                                a + p[1] * (1.0 - a),
                                a + p[2] * (1.0 - a),
                                a + p[3] * (1.0 - a),
                            ],
                        ));
                    }
                }
            }
            return;
        }
        self.fill(
            (centre - band).max(x),
            y,
            (centre + band).min(x + w),
            y + h,
            Rgba(1.0, 1.0, 1.0, strength).into(),
            |px, py| {
                let t = (1.0 - ((px - centre + (py - y - h * 0.5) * 0.3) / band).abs()).max(0.0);
                t * t * (0.5 - rrect_sd(px, py, x, y, w, h, r)).clamp(0.0, 1.0)
            },
        );
    }

    /// Centre-based opening scale and opacity; same dimensions preserve window placement.
    pub fn reveal(mut self, t: f32, dx: f32, dy: f32, scale: f32) -> Canvas {
        if t >= 0.999 && dx.abs() < 0.01 && dy.abs() < 0.01 && (scale - 1.0).abs() < 0.001 {
            return self;
        }
        self.entrance = Some(Entrance {
            alpha: t,
            dx,
            dy,
            scale,
        });
        self
    }

    pub fn new(w: usize, h: usize) -> Canvas {
        Canvas {
            w,
            h,
            px: std::sync::Arc::new(vec![[0.0; 4]; w * h]),
            patches: Vec::new(),
            opacity: 1.0,
            underlay: None,
            entrance: None,
            rows: None,
        }
    }

    pub fn opacity(&mut self, alpha: f32) {
        self.opacity = alpha.clamp(0.0, 1.0);
    }

    fn over(&mut self, x: usize, y: usize, c: Rgba, k: f32) {
        let a = (c.3 * k * self.opacity).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        Self::blend(
            &mut std::sync::Arc::make_mut(&mut self.px)[y * self.w + x],
            c,
            a,
        );
    }

    #[inline]
    fn blend(p: &mut [f32; 4], c: Rgba, a: f32) {
        p[0] = c.0 * a + p[0] * (1.0 - a);
        p[1] = c.1 * a + p[1] * (1.0 - a);
        p[2] = c.2 * a + p[2] * (1.0 - a);
        p[3] = a + p[3] * (1.0 - a);
    }

    /// Paints `paint` with coverage `cov(x, y)` (pixel centres) over the box (x0, y0)-(x1, y1).
    pub fn fill(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        paint: Paint,
        cov: impl Fn(f32, f32) -> f32,
    ) {
        let xs = x0.floor().max(0.0) as usize;
        let ys = y0.floor().max(0.0) as usize;
        let xe = (x1.ceil().max(0.0) as usize).min(self.w);
        let ye = (y1.ceil().max(0.0) as usize).min(self.h);
        // A single uniqueness check per primitive, not an atomic operation per pixel.
        let pixels = std::sync::Arc::make_mut(&mut self.px);
        for y in ys..ye {
            for x in xs..xe {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let k = cov(fx, fy).clamp(0.0, 1.0);
                if k > 0.0 {
                    let col = paint.at(fx, fy);
                    Self::blend(&mut pixels[y * self.w + x], col, col.3 * k * self.opacity);
                }
            }
        }
    }

    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, paint: impl Into<Paint>) {
        // Most of a panel is a stack of solid scanlines. Only its ends need
        // distance coverage when the gradient runs vertically.
        let paint = paint.into();
        let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let left = (x + r).ceil().max(0.0) as usize;
        let right = ((x + w - r).floor().max(0.0) as usize).min(self.w);
        let vertical = match paint {
            Paint::Solid(_) => true,
            Paint::Linear(_, _, x0, _, x1, _) => x0 == x1,
        };
        let coverage = |px, py| 0.5 - rrect_sd(px, py, x, y, w, h, r);
        if !vertical || right <= left {
            self.fill(x - 1.0, y - 1.0, x + w + 1.0, y + h + 1.0, paint, coverage);
            return;
        }
        self.fill(x - 1.0, y - 1.0, left as f32, y + h + 1.0, paint, coverage);
        self.fill(
            right as f32,
            y - 1.0,
            x + w + 1.0,
            y + h + 1.0,
            paint,
            coverage,
        );
        let pixels = std::sync::Arc::make_mut(&mut self.px);
        for row in y.floor().max(0.0) as usize..self.h.min((y + h).ceil().max(0.0) as usize) {
            let fy = row as f32 + 0.5;
            let col = paint.at(x, fy);
            let a = col.3 * self.opacity * (fy - y + 0.5).min(y + h - fy + 0.5).clamp(0.0, 1.0);
            let span = &mut pixels[row * self.w + left..row * self.w + right];
            if a == 1.0 {
                span.fill([col.0, col.1, col.2, 1.0]);
            } else {
                for p in span {
                    Self::blend(p, col, a);
                }
            }
        }
    }

    /// A border of width `t` inside the rounded rectangle.
    pub fn rrect_line(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        t: f32,
        paint: impl Into<Paint>,
    ) {
        let paint = paint.into();
        let coverage = |px, py| {
            let d = rrect_sd(px, py, x, y, w, h, r);
            (0.5 - d).min(0.5 + d + t)
        };
        let edge = (r.max(t) + 1.0).ceil();
        if edge * 2.0 >= h.min(w) {
            self.fill(x - 1.0, y - 1.0, x + w + 1.0, y + h + 1.0, paint, coverage);
            return;
        }
        let top = (y + edge).floor();
        let bottom = (y + h - edge).ceil();
        self.fill(x - 1.0, y - 1.0, x + w + 1.0, top, paint, coverage);
        self.fill(x - 1.0, bottom, x + w + 1.0, y + h + 1.0, paint, coverage);
        self.fill(x - 1.0, top, x + t + 1.0, bottom, paint, coverage);
        self.fill(x + w - t - 1.0, top, x + w + 1.0, bottom, paint, coverage);
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, paint: impl Into<Paint>) {
        self.fill(
            cx - r - 1.0,
            cy - r - 1.0,
            cx + r + 1.0,
            cy + r + 1.0,
            paint.into(),
            |px, py| r + 0.5 - ((px - cx).powi(2) + (py - cy).powi(2)).sqrt(),
        );
    }

    /// A ring of thickness `t`, from 12 o'clock clockwise over `frac` of the circle.
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, t: f32, frac: f32, paint: impl Into<Paint>) {
        let frac = frac.clamp(0.0, 1.0);
        if frac <= 0.0 {
            return;
        }
        let end = frac * std::f32::consts::TAU;
        let rm = r - t / 2.0;
        let cap = |a: f32| (cx + rm * a.sin(), cy - rm * a.cos());
        let (sx, sy) = cap(0.0);
        let (ex, ey) = cap(end);
        self.fill(
            cx - r - 1.0,
            cy - r - 1.0,
            cx + r + 1.0,
            cy + r + 1.0,
            paint.into(),
            |px, py| {
                let (dx, dy) = (px - cx, py - cy);
                let d = (dx * dx + dy * dy).sqrt();
                let band = (0.5 - (d - rm).abs() + t / 2.0).clamp(0.0, 1.0);
                if frac == 1.0 || band == 0.0 {
                    return band;
                }
                let mut ang = dx.atan2(-dy);
                if ang < 0.0 {
                    ang += std::f32::consts::TAU;
                }
                let inside = if frac >= 1.0 || ang <= end { band } else { 0.0 };
                // round caps
                let capk = |qx: f32, qy: f32| {
                    t / 2.0 + 0.5 - ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
                };
                inside.max(capk(sx, sy)).max(capk(ex, ey))
            },
        );
    }

    /// A thick line segment with round ends.
    pub fn line(&mut self, ax: f32, ay: f32, bx: f32, by: f32, t: f32, paint: impl Into<Paint>) {
        let h = t / 2.0;
        self.fill(
            ax.min(bx) - h - 1.0,
            ay.min(by) - h - 1.0,
            ax.max(bx) + h + 1.0,
            ay.max(by) + h + 1.0,
            paint.into(),
            |px, py| {
                let (dx, dy) = (bx - ax, by - ay);
                let k = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy).max(1e-6))
                    .clamp(0.0, 1.0);
                h + 0.5 - ((px - ax - k * dx).powi(2) + (py - ay - k * dy).powi(2)).sqrt()
            },
        );
    }

    /// A soft shadow of a rounded rectangle: its shape, blurred by `blur` pixels.
    pub fn shadow(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, blur: f32, c: Rgba) {
        // Analytic distance falloff avoids six full-size temporary blur buffers.
        let pad = (blur * 1.4).max(2.0);
        let coverage = |px, py| {
            let d = rrect_sd(px, py, x, y, w, h, r).max(0.0);
            (-0.5 * (d / (blur * 0.35).max(0.5)).powi(2)).exp()
        };
        let left = (x + r).ceil();
        let right = (x + w - r).floor();
        if left >= right || h < 2.0 * r {
            self.fill(
                x - pad,
                y - pad,
                x + w + pad,
                y + h + pad,
                c.into(),
                coverage,
            );
            return;
        }
        // Between the rounded ends the shadow depends only on y.
        self.fill(x - pad, y - pad, left, y + h + pad, c.into(), coverage);
        self.fill(right, y - pad, x + w + pad, y + h + pad, c.into(), coverage);
        let pixels = std::sync::Arc::make_mut(&mut self.px);
        let start = (left.max(0.0) as usize).min(self.w);
        let end = (right.max(0.0) as usize).min(self.w);
        for row in (y - pad).max(0.0) as usize..self.h.min((y + h + pad).ceil().max(0.0) as usize) {
            let a = c.3 * self.opacity * coverage(left, row as f32 + 0.5);
            for p in &mut pixels[row * self.w + start..row * self.w + end] {
                Self::blend(p, c, a);
            }
        }
    }

    /// Keeps only what lies inside the rounded rectangle (x, y, w, h): for shapes that unfold.
    pub fn clip_rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let pixels = std::sync::Arc::make_mut(&mut self.px);
        for py in 0..self.h {
            for px in 0..self.w {
                let k = (0.5 - rrect_sd(px as f32 + 0.5, py as f32 + 0.5, x, y, w, h, r))
                    .clamp(0.0, 1.0);
                if k < 1.0 {
                    pixels[py * self.w + px].iter_mut().for_each(|v| *v *= k);
                }
            }
        }
    }

    /// `img` scaled into a `size` square with corner radius `r` (area-averaged). `dim` turns
    /// it grey and dark, for what is still locked.
    pub fn image(&mut self, img: &Image, x: f32, y: f32, size: f32, r: f32, dim: bool) {
        let n = size.round().max(1.0) as usize;
        let (x0, y0) = (x.round(), y.round());
        // cover: crop the longer side
        let side = img.w.min(img.h);
        let (ox, oy) = ((img.w - side) / 2, (img.h - side) / 2);
        let pixels = std::sync::Arc::make_mut(&mut self.px);
        for ty in 0..n {
            for tx in 0..n {
                let sx0 = ox + tx * side / n;
                let sx1 = (ox + (tx + 1) * side / n).max(sx0 + 1);
                let sy0 = oy + ty * side / n;
                let sy1 = (oy + (ty + 1) * side / n).max(sy0 + 1);
                let mut acc = [0f32; 4];
                for sy in sy0..sy1 {
                    for sx in sx0..sx1 {
                        let p = img.px[sy * img.w + sx];
                        let a = p[3] as f32 / 255.0;
                        for c in 0..3 {
                            acc[c] += p[c] as f32 / 255.0 * a;
                        }
                        acc[3] += a;
                    }
                }
                if acc[3] <= 0.0 {
                    continue;
                }
                let cnt = ((sx1 - sx0) * (sy1 - sy0)) as f32;
                let mut col = Rgba(
                    acc[0] / acc[3],
                    acc[1] / acc[3],
                    acc[2] / acc[3],
                    acc[3] / cnt,
                );
                if dim {
                    let l = (0.3 * col.0 + 0.59 * col.1 + 0.11 * col.2) * 0.65;
                    col = Rgba(
                        l * 0.93 + col.0 * 0.09,
                        l * 0.97 + col.1 * 0.09,
                        l * 1.10 + col.2 * 0.09,
                        col.3,
                    );
                }
                let (px, py) = (x0 + tx as f32 + 0.5, y0 + ty as f32 + 0.5);
                let k = (0.5 - rrect_sd(px, py, x0, y0, n as f32, n as f32, r)).clamp(0.0, 1.0);
                if k > 0.0
                    && px >= 0.0
                    && py >= 0.0
                    && (px as usize) < self.w
                    && (py as usize) < self.h
                {
                    Self::blend(
                        &mut pixels[py as usize * self.w + px as usize],
                        col,
                        col.3 * k * self.opacity,
                    );
                }
            }
        }
    }

    /// One line of text in the box (x, y, w, h), vertically centred, cut with an ellipsis.
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        s: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        px: f32,
        weight: u16,
        c: Rgba,
        align: Align,
    ) -> f32 {
        if s.is_empty() || w <= 0.0 {
            return 0.0;
        }
        let s = text::fit(s, px, weight, w);
        let m = text::render(&s, px, weight);
        let tw = m.w as f32;
        let lx = match align {
            Align::Left => x,
            Align::Center => x + (w - tw) / 2.0,
            Align::Right => x + w - tw,
        };
        let ly = y + (h - m.h as f32) / 2.0;
        let (lx, ly) = (lx.round() as i64 - 1, ly.round() as i64);
        let pixels = std::sync::Arc::make_mut(&mut self.px);
        for j in 0..m.h {
            for i in 0..m.w {
                let a = m.a[j * m.w + i];
                let (cx, cy) = (lx + i as i64, ly + j as i64);
                if a > 0 && cx >= 0 && cy >= 0 && (cx as usize) < self.w && (cy as usize) < self.h {
                    Self::blend(
                        &mut pixels[cy as usize * self.w + cx as usize],
                        c,
                        c.3 * self.opacity * (a as f32 / 255.0),
                    );
                }
            }
        }
        tw
    }

    /// Translate, fade and pack for Windows in one pass.
    /// Both columns have the same stagger. Resolve each source scanline just once,
    /// including its sparse patches, without copying several 16 MB surfaces.
    fn moving_bgra(&self, dy: usize, alpha: f32) -> Vec<u32> {
        let mut out = vec![0; self.w * self.h];
        let mut line = vec![[0.0; 4]; self.w];
        let mut mixed = line.clone();
        let mut cursor = 0;
        for y in 0..self.h.saturating_sub(dy) {
            let start = y * self.w;
            let src = &self.px[start..start + self.w];
            let dst = &mut out[start + dy * self.w..start + (dy + 1) * self.w];
            let patched = self
                .patches
                .get(cursor)
                .is_some_and(|p| p.0 < start + self.w);
            if !patched
                && self.rows.as_ref().is_none_or(|r| {
                    (y as f32) < r.y - 1.0
                        || y as f32 >= r.y - 1.0 + r.step * r.times.len().div_ceil(r.cols) as f32
                })
            {
                pack_line(dst, src, alpha);
                continue;
            }
            let mut sample = |row: usize, buf: &mut [[f32; 4]]| {
                let i = row * self.w;
                buf.copy_from_slice(&self.px[i..i + self.w]);
                if cursor > 0 && self.patches[cursor - 1].0 >= i {
                    cursor = self.patches.partition_point(|p| p.0 < i);
                }
                while let Some(&(k, p)) = self.patches.get(cursor) {
                    if k >= i + self.w {
                        break;
                    }
                    if k >= i {
                        buf[k - i] = p;
                    }
                    cursor += 1;
                }
            };
            if patched {
                sample(y, &mut mixed);
            } else {
                mixed.copy_from_slice(src);
            }
            let Some(rows) = &self.rows else {
                pack_line(dst, &mixed, alpha);
                continue;
            };
            let bg = self.underlay.as_ref().unwrap_or(&self.px);
            let row = ((y as f32 - rows.y + 1.0) / rows.step).floor();
            if row >= 0.0 && (row as usize) * rows.cols < rows.times.len() {
                let top = rows.y + row * rows.step;
                let back = &bg[..];
                for col in 0..rows.cols {
                    let Some(&t) = rows.times.get(row as usize * rows.cols + col) else {
                        break;
                    };
                    let x = rows.x + col as f32 * (rows.w + rows.gap);
                    let left = (x - 1.0).ceil() as usize;
                    let end = self.w.min((x + rows.w + rows.gap - 1.0).ceil() as usize);
                    let right = end.min((x + rows.w + 1.0).ceil() as usize);
                    let sy = y as f32 - ((1.0 - t) * 12.0).round();
                    let mut rest = left;
                    if sy >= top - 1.0 && sy < top + rows.h + 1.0 {
                        if t == 1.0 {
                            if right < end {
                                mixed[right..end]
                                    .copy_from_slice(&back[start + right..start + end]);
                            }
                            continue;
                        }
                        if col == 0 || rows.times[row as usize * rows.cols + col - 1] != t {
                            sample(sy as usize, &mut line);
                        }
                        for i in left..right {
                            let p = std::array::from_fn(|k| {
                                line[i][k] * t + back[start + i][k] * (1.0 - t)
                            });
                            mixed[i] = p;
                        }
                        rest = right;
                    }
                    if rest < end {
                        mixed[rest..end].copy_from_slice(&back[start + rest..start + end]);
                    }
                }
            }
            pack_line(dst, &mixed, alpha);
        }
        out
    }

    /// Premultiplied BGRA, as `UpdateLayeredWindow` takes it.
    pub fn bgra(&self) -> Vec<u32> {
        if self.rows.is_some() || self.entrance.is_some() {
            let e = self.entrance.unwrap_or(Entrance {
                alpha: 1.0,
                dx: 0.0,
                dy: 0.0,
                scale: 1.0,
            });
            if (self.rows.is_none() || self.underlay.is_some())
                && e.scale == 1.0
                && e.dx == 0.0
                && e.dy >= 0.0
                && e.dy.fract() == 0.0
            {
                return self.moving_bgra(e.dy as usize, e.alpha);
            }
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
            let r = self.resolved();
            return par_map(r.len(), |i| {
                q(r[i][3]) << 24 | q(r[i][0]) << 16 | q(r[i][1]) << 8 | q(r[i][2])
            });
        }
        let mut out = vec![0; self.px.len()];
        pack_line(&mut out, &self.px, 1.0);
        for &(i, pixel) in &self.patches {
            pack_line(&mut out[i..i + 1], std::slice::from_ref(&pixel), 1.0);
        }
        out
    }

    /// Straight RGBA bytes, for saving a preview.
    pub fn rgba(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.w * self.h * 4);
        if self.entrance.is_some() || self.rows.is_some() {
            for p in self.resolved() {
                let un = |v: f32| {
                    if p[3] > 0.0 {
                        (v / p[3]).clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                };
                out.extend_from_slice(&[
                    (un(p[0]) * 255.0) as u8,
                    (un(p[1]) * 255.0) as u8,
                    (un(p[2]) * 255.0) as u8,
                    (p[3] * 255.0) as u8,
                ]);
            }
            return out;
        }
        let mut patches = self.patches.iter().peekable();
        for (i, base) in self.px.iter().enumerate() {
            let p = if patches.peek().is_some_and(|p| p.0 == i) {
                &patches.next().unwrap().1
            } else {
                base
            };
            let a = p[3];
            let un = |v: f32| {
                if a > 0.0 {
                    (v / a).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            };
            out.extend_from_slice(&[
                (un(p[0]) * 255.0) as u8,
                (un(p[1]) * 255.0) as u8,
                (un(p[2]) * 255.0) as u8,
                (a * 255.0) as u8,
            ]);
        }
        out
    }

    pub fn alpha_at(&self, x: usize, y: usize) -> f32 {
        self.output_pixel(x, y)[3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolved_matches_each_pixel() {
        use crate::config::{Config, Theme};
        use crate::i18n::Lang;
        use crate::ui::{Filter, ListState, Motion};
        let lang = Lang::En;
        let pack = crate::pack::load(None, lang);
        let p = crate::progress::Progress::from_text("1 100 1796100000\n14 36 0\n");
        let state = |filter, motion| ListState {
            filter,
            page: 0,
            cursor: 0,
            reveal_hidden: false,
            key: "F11".into(),
            device: Default::default(),
            settings: crate::settings::view(&Config::default(), lang, 2, "", false),
            hundred: Default::default(),
            motion,
        };
        for theme in [Theme::Own, Theme::Xbox, Theme::PlayStation] {
            let _ = crate::skin::list(
                theme,
                lang,
                &pack,
                &p,
                &|_| None,
                &state(
                    Filter::All,
                    Motion {
                        clock: 5.0,
                        ..Default::default()
                    },
                ),
                0.5,
            );
            // a tab switch under way, and the list coming in
            let switching = Motion {
                clock: 5.05,
                changed_at: 5.0,
                from_filter: Some(Filter::All),
                ..Default::default()
            };
            let opening = Motion {
                clock: 0.1,
                ..Default::default()
            };
            for motion in [switching, opening] {
                let c = crate::skin::list(
                    theme,
                    lang,
                    &pack,
                    &p,
                    &|_| None,
                    &state(Filter::Locked, motion),
                    0.5,
                );
                assert!(c.rows.is_some() || c.entrance.is_some());
                let r = c.resolved();
                let packed = c.bgra();
                for (i, px) in r.iter().enumerate() {
                    let q = |v: f32| (v * 255.0 + 0.5) as u32;
                    assert_eq!(
                        packed[i],
                        q(px[3]) << 24 | q(px[0]) << 16 | q(px[1]) << 8 | q(px[2]),
                        "{theme:?} packed pixel {i}"
                    );
                    assert_eq!(*px, c.output_pixel(i % c.w, i / c.w), "{theme:?} pixel {i}");
                }
            }
        }
    }

    #[test]
    fn shapes_cover_what_they_should() {
        let mut c = Canvas::new(40, 40);
        c.rrect(10.0, 10.0, 20.0, 20.0, 4.0, Rgba::hex(0xffffff));
        assert_eq!(c.alpha_at(20, 20), 1.0);
        assert_eq!(c.alpha_at(2, 2), 0.0);
        assert!(c.alpha_at(10, 10) < 0.6, "corners are rounded");
        let mut s = Canvas::new(60, 60);
        s.shadow(20.0, 20.0, 20.0, 20.0, 4.0, 8.0, Rgba(0.0, 0.0, 0.0, 1.0));
        assert!(s.alpha_at(30, 30) > 0.8 && s.alpha_at(16, 30) > 0.05 && s.alpha_at(1, 1) < 0.01);
    }

    #[test]
    fn premultiplied_output() {
        let mut c = Canvas::new(2, 1);
        c.rrect(-5.0, -5.0, 20.0, 20.0, 0.0, Rgba::hex(0xff0000).a(0.5));
        let p = c.bgra()[0];
        assert_eq!(p >> 24, 128);
        assert_eq!((p >> 16) & 255, 128);
        assert_eq!(&c.rgba()[..4], &[255, 0, 0, 127]);
    }

    #[test]
    fn cached_reflection_does_not_change_the_source() {
        let mut original = Canvas::new(100, 12);
        original.rrect(0.0, 0.0, 100.0, 12.0, 0.0, Rgba::hex(0x182034));
        let before = original.bgra();
        let mut frame = original.clone();
        frame.sheen(0.0, 0.0, 100.0, 12.0, 0.0, 0.5, 0.2);
        assert_eq!(original.bgra(), before);
        assert_ne!(frame.bgra(), before);
        assert_eq!(frame.rgba().len(), 100 * 12 * 4);
    }

    #[test]
    fn arc_covers_its_fraction() {
        let mut c = Canvas::new(41, 41);
        c.arc(20.5, 20.5, 20.0, 4.0, 0.25, Rgba::hex(0xffffff));
        assert!(c.alpha_at(38, 20) > 0.9, "3 o'clock is inside a quarter");
        assert!(c.alpha_at(2, 20) < 0.1, "9 o'clock is not");
    }
}

// A single cached backdrop per overlay thread. Only rebuild on a theme or size change.
thread_local! {
    // At most one spare framebuffer. Never reuse pixels held by another frame.
    static SPARE: std::cell::RefCell<Option<Vec<[f32;4]>>> = const { std::cell::RefCell::new(None) };
    static SCENE: std::cell::RefCell<Option<(crate::config::Theme, Canvas)>> = const { std::cell::RefCell::new(None) };
}

impl Canvas {
    pub(crate) fn recycle(self) {
        SPARE.with(|slot| slot.replace(std::sync::Arc::try_unwrap(self.px).ok()));
    }

    pub fn scene(theme: crate::config::Theme, s: f32) -> Self {
        use crate::config::Theme;
        let (w, h) = (
            (1440.0 * s).round().max(1.0) as usize,
            (810.0 * s).round().max(1.0) as usize,
        );
        let mut scene = SCENE.with(|cache| {
            let mut cache = cache.borrow_mut();
            if let Some((key, c)) = &*cache {
                if *key == theme && (c.w, c.h) == (w, h) {
                    return c.clone();
                }
            }
            let mut c = Canvas::new(w, h);
            let pixels = std::sync::Arc::make_mut(&mut c.px);
            for (j, row) in pixels.chunks_mut(w).enumerate() {
                let y = j as f32 / s;
                let v = (y - 405.0) / 405.0;
                for (i, p) in row.iter_mut().enumerate() {
                    let x = i as f32 / s;
                    let u = (x - 720.0) / 720.0;
                    let edge = (u * u + v * v) * 0.5;
                    let base = match theme {
                        Theme::Own => {
                            let t = ((x - 850.0) / 610.0).powi(2);
                            let k = (1.0 - t).max(0.0).sqrt();
                            let sky = Rgba::hex(0x9136ec)
                                .mix(Rgba::hex(0xff398e), (y / 94.0).min(1.0))
                                .mix(Rgba::hex(0xff9939), ((y - 78.0) / 62.0).clamp(0.0, 1.0));
                            let water = Rgba::hex(0x44105e).mix(
                                Rgba::hex(0x004f63),
                                (u * 0.7 + v * 0.5 + 0.15).clamp(0.0, 1.0),
                            );
                            water.mix(sky, k * k * ((180.0 - y) / 58.0).clamp(0.0, 1.0))
                        }
                        Theme::Xbox => {
                            Rgba::hex(0x222222).mix(Rgba::hex(0x121312), (y / 820.0).min(1.0))
                        }
                        Theme::PlayStation => {
                            let beam = (1.0 - (v + 0.7 * u + 0.7).abs() * 0.64).max(0.0);
                            Rgba::hex(0x0a0f18).mix(Rgba::hex(0x405269), beam * beam)
                        }
                    };
                    let alpha = 0.91 + 0.085 * edge;
                    let k = (1.0 - 0.65 * edge) * alpha;
                    *p = [base.0 * k, base.1 * k, base.2 * k, alpha];
                }
            }
            if theme == Theme::Own {
                c.coast(s);
            }
            *cache = Some((theme, c.clone()));
            c
        });
        // All moving content lies below the header and to the left of its
        // time label. The unmodified scene is also its transition backdrop.
        scene.mark_underlay();
        if let Some(mut pixels) = SPARE.take().filter(|v| v.len() == w * h) {
            pixels.copy_from_slice(&scene.px);
            scene.px = std::sync::Arc::new(pixels);
        }
        scene
    }

    fn coast(&mut self, s: f32) {
        let ink = Rgba::hex(0x180f30);
        let sun = Paint::Linear(
            Rgba::hex(0xfff6ae),
            Rgba::hex(0xff784a),
            0.0,
            20.0 * s,
            0.0,
            133.0 * s,
        );
        self.fill(767.0 * s, 14.0 * s, 895.0 * s, 142.0 * s, sun, |x, y| {
            let dy = y / s - 78.0;
            let d = 62.0 - ((x / s - 831.0).powi(2) + dy * dy).sqrt();
            if dy > 0.0 && dy % 10.0 < dy * 0.085 {
                0.0
            } else {
                0.5 + d * s
            }
        });
        // Art deco stepped roofs, antennas and lit windows.
        for layer in 0..2 {
            let mut x = 555;
            let mut i = layer * 45;
            while x < 1115 {
                let w = 14 + i * 13 % 24;
                let top = 129 - (i * 29 % 51) + layer * 23;
                let k = if layer == 0 { ink.a(0.54) } else { ink };
                let (a, b, d) = (x as f32 * s, top as f32 * s, w as f32 * s);
                self.rrect(a, b, d, (164 - top) as f32 * s, 0.0, k);
                self.rrect(a + d * 0.2, b - 6.0 * s, d * 0.6, 6.0 * s, 0.0, k);
                if i % 3 == 0 {
                    self.line(a + d * 0.5, b - 19.0 * s, a + d * 0.5, b - 6.0 * s, s, k);
                }
                for j in 0..3 {
                    if (i + j) % 3 != 0 {
                        self.rrect(
                            a + 3.0 * s,
                            b + (j * 5 + 4) as f32 * s,
                            d * 0.36,
                            s,
                            0.0,
                            Rgba::hex(0xffac70).a(0.68),
                        );
                    }
                }
                x += w + 2;
                i += 1;
            }
        }

        for (x, y, h, lean) in [
            (641.0, 48.0, 114.0, 1.0),
            (712.0, 82.0, 82.0, -1.0),
            (1006.0, 48.0, 116.0, -1.0),
            (945.0, 82.0, 80.0, 1.0),
        ] {
            self.palm(x * s, y * s, h * s, lean, ink);
        }
        self.rrect(
            0.0,
            101.0 * s,
            1440.0 * s,
            67.0 * s,
            0.0,
            Paint::Linear(ink.a(0.0), ink.a(0.94), 0.0, 101.0 * s, 0.0, 149.0 * s),
        );
        self.rrect(
            0.0,
            168.0 * s,
            1440.0 * s,
            80.0 * s,
            0.0,
            Paint::Linear(ink.a(0.94), ink.a(0.0), 0.0, 168.0 * s, 0.0, 248.0 * s),
        );
    }

    fn palm(&mut self, x: f32, y: f32, h: f32, lean: f32, ink: Rgba) {
        let mut point = (x, y);
        for i in 1..=14 {
            let t = i as f32 / 14.0;
            let next = (x + lean * h * (0.38 * t - 0.17 * t * t), y + h * t);
            self.line(
                point.0,
                point.1,
                next.0,
                next.1,
                h * (0.032 + 0.045 * t),
                ink,
            );
            point = next;
        }
        for side in [-1.0, 1.0] {
            for (n, (len, rise)) in [(0.39, 0.66), (0.62, 0.38), (0.53, 0.06), (0.32, -0.16)]
                .into_iter()
                .enumerate()
            {
                let mut prev = (x, y);
                for j in 1..=24 {
                    let t = j as f32 / 24.0;
                    let a = x + side * h * len * t;
                    let b = y + h * t * (0.45 * t - rise + side * 0.075);
                    self.line(prev.0, prev.1, a, b, h * 0.023 * (1.1 - t), ink);
                    let leaf = h
                        * 0.14
                        * (std::f32::consts::PI * t).sin()
                        * (0.68 + ((j + n) % 3) as f32 * 0.15);
                    self.line(a, b, a + side * leaf * 0.47, b + leaf, h * 0.014, ink);
                    prev = (a, b);
                }
            }
        }
    }

    /// Two balanced lines for translations, including CJK without word boundaries.
    pub fn caption(
        &mut self,
        value: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        px: f32,
        weight: u16,
        col: Rgba,
        align: Align,
    ) {
        if value.is_empty() {
            return;
        }
        let mut lines = [value, ""];
        if text::width(value, px, weight) > w {
            let mid = value.chars().count() / 2;
            if let Some((_, (i, _))) = value
                .char_indices()
                .enumerate()
                .filter(|(_, (i, ch))| *i > 0 && (ch.is_whitespace() || !value.contains(' ')))
                .min_by_key(|(n, _)| n.abs_diff(mid))
            {
                lines = [value[..i].trim(), value[i..].trim()];
            }
        }
        let n = if lines[1].is_empty() { 1 } else { 2 };
        let mut fs = px.min(h / n as f32 * 0.86);
        for line in &lines[..n] {
            while text::width(line, fs, weight) > w && fs > 2.0 {
                fs -= 0.5;
            }
        }
        let step = (fs * 1.14).min(h / n as f32);
        for (i, line) in lines[..n].iter().enumerate() {
            self.text(
                line,
                x,
                y + (h - n as f32 * step) * 0.5 + i as f32 * step,
                w,
                step,
                fs,
                weight,
                col,
                align,
            );
        }
    }

    /// Slanted lettering with a coloured halo and a bright face.
    pub fn neon(&mut self, label: &str, x: f32, y: f32, w: f32, h: f32, s: f32) {
        let mut size = h * 0.87;
        while text::width(label, size, 700) > w - h * 0.18 && size > 3.0 {
            size -= 0.5;
        }
        let mask = text::render(label, size, 700);
        let y = y + (h - mask.h as f32) * 0.5;
        let pink = Rgba::hex(0xff2699);
        // Two separable box passes keep the glow soft even on small glyphs.
        let pad = (8.0 * s).ceil() as usize;
        let width = mask.w + 2 * pad;
        let height = mask.h + 2 * pad;
        let mut glow = vec![0.0; width * height];
        let mut tmp = glow.clone();
        for j in 0..mask.h {
            for i in 0..mask.w {
                glow[(j + pad) * width + pad + i] = mask.a[j * mask.w + i] as f32 / 255.0;
            }
        }
        let radius = (pad / 2).max(1);
        let span = (2 * radius + 1) as f32;
        for _ in 0..2 {
            for j in 0..height {
                let mut sum = 0.0;
                for i in 0..width + radius {
                    if i < width {
                        sum += glow[j * width + i];
                    }
                    if i > 2 * radius {
                        sum -= glow[j * width + i - 2 * radius - 1];
                    }
                    if i >= radius {
                        tmp[j * width + i - radius] = sum / span;
                    }
                }
            }
            for i in 0..width {
                let mut sum = 0.0;
                for j in 0..height + radius {
                    if j < height {
                        sum += tmp[j * width + i];
                    }
                    if j > 2 * radius {
                        sum -= tmp[(j - 2 * radius - 1) * width + i];
                    }
                    if j >= radius {
                        glow[(j - radius) * width + i] = sum / span;
                    }
                }
            }
        }
        for j in 0..height {
            let left = (x + (height - j) as f32 * 0.16).round() as i32 - pad as i32;
            let py = y.round() as i32 + j as i32 - pad as i32;
            if py < 0 || py >= self.h as i32 {
                continue;
            }
            for i in 0..width {
                let px = left + i as i32;
                if px >= 0 && px < self.w as i32 {
                    self.over(px as usize, py as usize, pink, glow[j * width + i] * 1.5);
                }
            }
        }
        for (dx, dy, color) in [(0.0, 2.5, pink), (0.0, 0.0, Rgba::hex(0xfff6ef))] {
            for j in 0..mask.h {
                let left = (x + dx * s + (mask.h - j) as f32 * 0.16).round() as i32;
                let py = (y + dy * s).round() as i32 + j as i32;
                if py < 0 || py >= self.h as i32 {
                    continue;
                }
                for i in 0..mask.w {
                    let a = mask.a[j * mask.w + i];
                    let px = left + i as i32;
                    if a != 0 && px >= 0 && px < self.w as i32 {
                        self.over(px as usize, py as usize, color, a as f32 / 255.0);
                    }
                }
            }
        }
    }
}
