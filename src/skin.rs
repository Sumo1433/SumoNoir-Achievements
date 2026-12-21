// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! What every theme shares: its colours, the button glyphs and hints in the footer, and the
//! settings page. Each theme draws its own toast, header, tabs and achievement cards.
use crate::config::Theme;
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::Lang;
use crate::input::{self, Device};
use crate::pack::Pack;
use crate::progress::Progress;
use crate::ui::ListState;

/// A theme's colours.
#[derive(Clone, Copy)]
pub struct Palette {
    /// Keys, glyphs and the settings rows.
    pub chip: Rgba,
    pub line: Rgba,
    pub text: Rgba,
    pub sub: Rgba,
    pub dim: Rgba,
    pub accent: Rgba,
    /// Text on `accent`.
    pub on_accent: Rgba,
    /// A row that is picked.
    pub pick: Rgba,
    /// Corner radius of keys and rows, in units of the scale.
    pub round: f32,
}

/// Unlock details shared by samples and actual notifications.
#[derive(Clone, Copy)]
pub struct Unlock {
    pub id: u32,
    pub hidden: bool,
}

impl From<u32> for Unlock {
    fn from(id: u32) -> Self {
        Self { id, hidden: false }
    }
}

thread_local! {
    static TOAST_PENDING: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
}

/// The time is measured in multiples of the theme's entrance duration.
#[allow(clippy::too_many_arguments)]
pub fn toast(
    theme: Theme,
    lang: Lang,
    unlock: impl Into<Unlock>,
    name: &str,
    icon: Option<&Image>,
    got: usize,
    total: usize,
    s: f32,
    open: f32,
) -> Canvas {
    let w = crate::i18n::words(lang);
    let Unlock { id, hidden } = unlock.into();
    let rare = crate::ps::tier(id) == crate::ps::Tier::Gold;
    let sec = open * toast_in(theme);
    TOAST_PENDING.set(sec < toast_in(theme).max(BURST_END));
    let (mut c, cx, cy, r, tint) = match theme {
        Theme::Own => (
            crate::ui::toast(w, name, icon, got, total, s),
            66.0,
            66.0,
            36.0,
            crate::ui::palette().accent,
        ),
        Theme::Xbox => {
            let c = crate::xbox::toast(w, id, name, icon, s, open);
            let x = crate::xbox::medal_x(c.w as f32, s, open) / s;
            (c, x, 48.0, 33.0, Rgba::hex(0x80ed83))
        }
        Theme::PlayStation => (
            crate::ps::toast(w, id, name, icon, s),
            54.0,
            54.0,
            30.0,
            Rgba::hex(0xc5e0ff),
        ),
    };
    let (cx, cy, r) = (cx * s, cy * s, r * s);
    let flash = (1.0 - ((sec - 0.135) / 0.135).abs()).max(0.0);
    if flash > 0.0 {
        if theme == Theme::Own {
            sparkle(&mut c, cx + r, cy - r, 7.0 * s * flash, tint);
        } else if theme == Theme::PlayStation {
            let sz = r * 2.0;
            c.rrect(cx - r, cy - r, sz, sz, 6.0 * s, tint.a(flash * 0.19));
            c.rrect_line(
                cx - r,
                cy - r,
                sz,
                sz,
                6.0 * s,
                1.7 * s,
                tint.a(flash * 0.85),
            );
            sparkle(
                &mut c,
                cx + 1.6 * r,
                cy - r * 0.75,
                flash * 6.0 * s,
                Rgba::hex(0xfff2c8),
            );
        } else {
            let radius = r * (0.92 + sec * 1.1);
            c.arc(cx, cy, radius, 2.0 * s, 1.0, tint.a(flash * 0.85));
            c.circle(cx, cy, r * 0.96, tint.a(flash * 0.21));
        }
    }
    if rare {
        let k = (1.0 - ((sec - 0.25) / 0.22).abs()).max(0.0);
        for (dx, dy, size) in [(0.75, -0.68, 8.0), (-0.77, 0.55, 5.0), (0.4, -1.0, 3.0)] {
            sparkle(
                &mut c,
                cx + r * dx,
                cy + r * dy,
                size * s * k,
                Rgba::hex(0xffedac),
            );
        }
    }
    burst(&mut c, theme, id, rare, cx, cy, r, sec, s);
    // The large diamond already identifies the rare Xbox badge until art replaces it.
    let badge = hidden || (rare && (theme != Theme::Xbox || (icon.is_some() && open > 0.64)));
    if badge && (theme != Theme::Xbox || open > 0.25) {
        let (x, y) = (cx + r * 0.72, cy + r * 0.68);
        let dark = Rgba::hex(0x181926);
        let colour = if hidden {
            Rgba::hex(0xc5b9ff)
        } else {
            Rgba::hex(0xffdb87)
        };
        c.circle(x, y, 12.0 * s, dark);
        c.circle(x, y, 10.0 * s, colour);
        if hidden {
            lock(&mut c, x, y, 15.0 * s, dark, colour, true);
        } else {
            diamond(&mut c, x, y, 6.0 * s, dark);
        }
    }
    let phase = ((sec - 0.1) / 0.4).clamp(0.0, 1.0);
    if phase > 0.0 && phase < 1.0 {
        let (x, y, bw, bh, rad, strength) = match theme {
            Theme::Own => (18.0, 18.0, 540.0, 96.0, 48.0, 0.10),
            Theme::Xbox => (cx / s - 33.0, 15.0, 66.0, 66.0, 33.0, 0.21),
            Theme::PlayStation => (24.0, 24.0, 60.0, 60.0, 5.0, 0.22),
        };
        c.sheen(x * s, y * s, bw * s, bh * s, rad * s, phase, strength);
    }
    let t = ease(open);
    match theme {
        Theme::Xbox => c,
        Theme::Own => c.reveal(t, 0.0, ((1.0 - t) * 10.0 * s).round(), 1.0),
        Theme::PlayStation => c.reveal(t, ((1.0 - t) * 12.0 * s).round(), 0.0, 1.0),
    }
}

/// How long the unlock glow lasts, in seconds from the toast's start.
const BURST_END: f32 = 1.15;

/// The unlock glow: a soft bloom behind the icon, then a few motes of light that rise from
/// its edge and fade, slowly, as on the console. No stars, no burst. The same achievement
/// always gets the same motes (a hash of its id, no random state per frame).
#[allow(clippy::too_many_arguments)]
fn burst(c: &mut Canvas, theme: Theme, id: u32, rare: bool, cx: f32, cy: f32, r: f32, sec: f32, s: f32) {
    let start = 0.1;
    if sec <= start || sec >= BURST_END {
        return;
    }
    let (glow, mote) = match theme {
        Theme::PlayStation => (Rgba::hex(0x9cc8ff), Rgba::hex(0xf2f7ff)),
        Theme::Xbox => (Rgba::hex(0x6fe36f), Rgba::hex(0xd8ffd8)),
        Theme::Own => (Rgba::hex(0xff7fd0), Rgba::hex(0xfff0fa)),
    };
    // bloom: rises fast, falls slowly
    let k = (sec - start) / (BURST_END - start);
    let bloom = (k * 6.0).min(1.0) * (1.0 - k).powi(2);
    if bloom > 0.01 {
        c.shadow(cx - r, cy - r, 2.0 * r, 2.0 * r, r * 0.3, 16.0 * s, glow.a(0.35 * bloom));
    }
    let n = if rare { 12 } else { 8 };
    for i in 0..n {
        let h = (id.wrapping_mul(0x9e37_79b9) ^ (i as u32).wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35);
        let f = |b: u32| ((h >> b) & 0xff) as f32 / 255.0;
        let t = (sec - start - f(0) * 0.25) / (0.7 + f(8) * 0.25);
        if !(0.0..1.0).contains(&t) {
            continue;
        }
        // from a point on the icon's edge, upward with a little sway
        let a = (i as f32 + f(16) * 0.6) / n as f32 * std::f32::consts::TAU;
        let x = cx + a.cos() * r * 0.95 + (t * 5.0 + f(24) * 6.0).sin() * 2.0 * s;
        let y = cy + a.sin() * r * 0.95 - ease(t) * (14.0 + f(12) * 12.0) * s;
        let alpha = (t * 5.0).min(1.0) * (1.0 - t).powi(2);
        let size = (1.2 + f(4) * 1.2) * s;
        c.shadow(x - size * 2.0, y - size * 2.0, size * 4.0, size * 4.0, size * 2.0, 3.0 * s, glow.a(0.45 * alpha));
        c.circle(x, y, size, mote.a(0.9 * alpha));
    }
}

fn sparkle(c: &mut Canvas, x: f32, y: f32, r: f32, col: Rgba) {
    if r < 0.5 {
        return;
    }
    c.fill(
        x - r - 1.0,
        y - r - 1.0,
        x + r + 1.0,
        y + r + 1.0,
        col.into(),
        |px, py| {
            let (u, v) = ((px - x).abs(), (py - y).abs());
            r + 0.5 - u - v - 3.0 * u * v / r
        },
    );
}

pub fn diamond(c: &mut Canvas, x: f32, y: f32, r: f32, col: Rgba) {
    c.fill(
        x - r - 1.0,
        y - r - 1.0,
        x + r + 1.0,
        y + r + 1.0,
        col.into(),
        |px, py| 0.5 + (r - (px - x).abs() - (py - y).abs()) * std::f32::consts::FRAC_1_SQRT_2,
    );
}

pub fn lock(c: &mut Canvas, x: f32, y: f32, size: f32, col: Rgba, bg: Rgba, open: bool) {
    let u = size / 24.0;
    let offset = if open { 4.0 * u } else { 0.0 };
    c.rrect_line(
        x - 7.0 * u + offset,
        y - 11.0 * u,
        14.0 * u,
        17.0 * u,
        7.0 * u,
        2.5 * u,
        col,
    );
    if open {
        c.rrect(x + 6.0 * u, y - 4.0 * u, 6.0 * u, 9.0 * u, 0.0, bg);
    }
    c.rrect(x - 9.0 * u, y - 2.0 * u, 18.0 * u, 13.0 * u, 3.0 * u, col);
    c.circle(x, y + 3.0 * u, 2.0 * u, bg);
    c.line(x, y + 3.0 * u, x, y + 7.0 * u, 2.0 * u, bg);
}

/// The list (or the settings page) in `theme`.
pub fn list<'a>(
    theme: Theme,
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Canvas {
    let mut view = ListState {
        filter: st.filter,
        page: st.page,
        cursor: st.cursor,
        reveal_hidden: st.reveal_hidden,
        key: st.key.clone(),
        device: st.device,
        settings: st.settings.clone(),
        hundred: st.hundred.clone(),
        motion: st.motion,
    };
    let selection = if st.filter == crate::ui::Filter::Settings {
        st.settings.sel
    } else {
        st.cursor
    };
    DRAWN.with(|last| {
        let mut last = last.borrow_mut();
        let current = (st.filter, st.page, selection);
        if let Some(old) = last.as_mut().filter(|old| st.motion.clock >= old.clock) {
            if current != (old.filter, old.page, old.sel) {
                old.from = (old.filter, old.page, old.sel);
            }
            if st.motion.from_filter == Some(st.filter) {
                view.motion.from_filter = Some(old.from.0);
                view.motion.from_page = old.from.1;
                view.motion.from_sel = old.from.2;
            }
            (old.filter, old.page, old.sel) = current;
            old.clock = st.motion.clock;
        } else {
            *last = Some(Drawn {
                filter: st.filter,
                page: st.page,
                sel: selection,
                clock: st.motion.clock,
                from: current,
            });
        }
    });
    let st = &view;
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    st.cursor.hash(&mut hasher);
    theme.tag().hash(&mut hasher);
    lang.tag().hash(&mut hasher);
    s.to_bits().hash(&mut hasher);
    pack.ids.hash(&mut hasher);
    pack.names.hash(&mut hasher);
    pack.label.hash(&mut hasher);
    pack.hidden.hash(&mut hasher);
    pack.dir.hash(&mut hasher);
    for (id, e) in &p.items {
        id.hash(&mut hasher);
        e.pct.hash(&mut hasher);
        e.unlocked_at.hash(&mut hasher);
    }
    for id in pack.all_ids(p.items.keys().copied()) {
        icons(id)
            .map(|i| (i.px.as_ptr() as usize, i.w, i.h))
            .hash(&mut hasher);
    }
    format!(
        "{:?}|{}|{}|{}|{:?}|{:?}|{:?}",
        st.filter, st.page, st.reveal_hidden, st.key, st.device, st.settings, st.hundred
    )
    .hash(&mut hasher);
    let key = hasher.finish();
    let settled = !st.motion.moving();
    LIST_PENDING.set(!settled);
    let stable = ListState {
        filter: st.filter,
        page: st.page,
        cursor: st.cursor,
        reveal_hidden: st.reveal_hidden,
        key: st.key.clone(),
        device: st.device,
        settings: st.settings.clone(),
        hundred: st.hundred.clone(),
        motion: crate::ui::Motion {
            clock: f32::MAX,
            ..Default::default()
        },
    };
    let draw_state = &stable;
    let draw = || match theme {
        Theme::Own => crate::ui::list(lang, pack, p, icons, draw_state, s),
        Theme::Xbox => crate::xbox::list(lang, pack, p, icons, draw_state, s),
        Theme::PlayStation => crate::ps::list(lang, pack, p, icons, draw_state, s),
    };
    let mut c = LIST_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((k, c)) = &*cache {
            if *k == key {
                return c.clone();
            }
        }
        if let Some((_, previous)) = cache.take() {
            previous.recycle();
        }
        let c = draw();
        *cache = Some((key, c.clone()));
        c
    });
    let pal = match theme {
        Theme::Own => crate::ui::palette(),
        Theme::Xbox => crate::xbox::palette(),
        Theme::PlayStation => crate::ps::palette(),
    };
    let layout = Layout::for_theme(theme);
    let own = theme == Theme::Own;
    let (left, width) = if own { (42.0, 1050.0) } else { (60.0, 1320.0) };
    let age = (st.motion.clock - st.motion.changed_at).max(0.0);
    let tab_changed = st.motion.from_filter.is_some_and(|prev| prev != st.filter);
    if !settled {
        if tab_changed && age < 0.28 {
            let _font = own.then(crate::text::own_font);
            let mut strip = c.background_strip(
                0,
                (layout.tabs * s) as usize,
                if own { c.w } else { ((985.0 * s).ceil() as usize).min(c.w) },
                (38.0 * s).ceil() as usize,
            );
            let all = pack.all_ids(p.items.keys().copied());
            tabs(
                &mut strip,
                &pal,
                lang,
                all.len(),
                p.unlocked_among(&all),
                st,
                left * s,
                0.0,
                width * s,
                theme_style(theme),
                s * layout.scale,
            );
            c.patch_region(&strip, 0, (layout.tabs * s) as usize);
        }
        if own {
            use crate::ui::Filter;
            if !matches!(st.filter, Filter::Settings | Filter::Hundred) {
                // Animate a whole row together, including the history strip.
                let times = (0..crate::ui::PER_COLUMN)
                    .map(|row| ease((age - row as f32 * 0.017) / 0.26))
                    .collect();
                c.animate_rows(left * s, layout.body * s, width * s, 76.0 * s,
                    84.0 * s, 0.0, 1, times);
            } else if tab_changed || st.motion.clock < 0.30 {
                c.animate_rows(left * s, layout.body * s, width * s, 670.0 * s,
                    680.0 * s, 0.0, 1, vec![ease(age / 0.26)]);
            }
        } else if tab_changed || st.motion.from_page != st.page || st.motion.clock < 0.30 {
            c.animate_rows(
                32.0 * s,
                layout.body * s,
                1376.0 * s,
                (752.0 - layout.body) * s,
                (754.0 - layout.body) * s,
                0.0,
                1,
                vec![ease(age / 0.26)],
            );
        } else if st.filter != crate::ui::Filter::Settings
            && st.filter != crate::ui::Filter::Hundred
            && age < 0.2
        {
            let (x, y, w, h) = match theme {
                Theme::Own => unreachable!(),
                Theme::Xbox => (48.0, 340.0, 340.0, 406.0),
                Theme::PlayStation => (960.0, 170.0, 432.0, 576.0),
            };
            c.animate_rows(
                x * s,
                y * s,
                w * s,
                h * s,
                (h + 2.0) * s,
                0.0,
                1,
                vec![ease(age / 0.2)],
            );
        }
        if st.filter == crate::ui::Filter::Hundred && age < 0.38 {
            progress_patch(
                &mut c,
                &pal,
                left * s,
                (layout.settings_y + 96.0 * layout.scale) * s,
                width * s,
                layout.bar * layout.scale * s,
                st.hundred.percent.unwrap_or(0.0) / 100.0 * ease(age / 0.38),
            );
        }
        c = finish_list(c, st);
    }
    if st.filter == crate::ui::Filter::Settings {
        let t = if tab_changed { 1.0 } else { ease(age / 0.22) };
        let sel =
            st.motion.from_sel as f32 + (st.settings.sel as f32 - st.motion.from_sel as f32) * t;
        let highlight = selection_surface(layout.settings_w * s, s * layout.scale, &pal);
        c.patch_over(
            &highlight,
            ((if own { 1134.0 } else { 1440.0 } - layout.settings_w) * 0.5 * s) as usize,
            ((layout.settings_y + sel * setting_step(&pal) * layout.scale) * s) as usize,
        );
    }
    c.finish_patches();
    c
}

thread_local! {
    // Flush one final settled frame even if a slow PC skips the end of a transition.
    static LIST_PENDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static LIST_CACHE: std::cell::RefCell<Option<(u64,Canvas)>> = const { std::cell::RefCell::new(None) };
    static DRAWN: std::cell::RefCell<Option<Drawn>> = const { std::cell::RefCell::new(None) };
}

struct Drawn {
    filter: crate::ui::Filter,
    page: usize,
    sel: usize,
    clock: f32,
    from: (crate::ui::Filter, usize, usize),
}

fn selection_surface(width: f32, s: f32, pal: &Palette) -> Canvas {
    let key = (
        width.to_bits(),
        s.to_bits(),
        pal.accent.0.to_bits(),
        pal.accent.1.to_bits(),
        pal.accent.2.to_bits(),
    );
    SELECTION.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((k, c)) = &*cache {
            if *k == key {
                return c.clone();
            }
        }
        let height = (setting_step(pal) - 3.0) * s;
        let mut highlight =
            Canvas::new(width.ceil() as usize, (height).ceil() as usize);
        highlight.rrect(
            0.0,
            0.0,
            width,
            height,
            pal.round * s,
            Paint::Linear(pal.pick, pal.pick.a(0.025), 0.0, 0.0, width, 0.0),
        );
        let strong = pal.accent == crate::xbox::palette().accent;
        highlight.rrect_line(
            0.0,
            0.0,
            width,
            height,
            pal.round * s,
            if strong { 2.0 * s } else { 1.4 * s },
            Paint::Linear(
                pal.accent.a(0.88),
                pal.accent.a(if strong { 0.85 } else { 0.32 }),
                0.0,
                0.0,
                0.0,
                height,
            ),
        );
        if !strong {
            highlight.rrect(s, 10.0 * s, 3.0 * s, 20.0 * s, 1.5 * s, pal.accent);
        }

        *cache = Some((key, highlight.clone()));
        highlight
    })
}

type SelectionKey = (u32, u32, u32, u32, u32);
thread_local! {
    static SELECTION:std::cell::RefCell<Option<(SelectionKey,Canvas)>>=const {std::cell::RefCell::new(None)};
}

#[allow(clippy::too_many_arguments)]
fn progress_patch(c: &mut Canvas, pal: &Palette, x: f32, y: f32, w: f32, h: f32, frac: f32) {
    let mut strip =
        c.background_strip(x as usize, y as usize, w.ceil() as usize, h.ceil() as usize);
    strip.rrect(0.0, 0.0, w, h, h / 2.0, pal.chip);
    if frac > 0.0 {
        strip.rrect(
            0.0,
            0.0,
            (w * frac).max(h),
            h,
            h / 2.0,
            Paint::Linear(
                pal.accent.mix(pal.on_accent, 0.15),
                pal.accent,
                0.0,
                0.0,
                w,
                0.0,
            ),
        );
    }
    c.patch_region(&strip, x as usize, y as usize);
}

/// A key on the keyboard.
pub fn keycap(c: &mut Canvas, pal: &Palette, x: f32, y: f32, label: &str, s: f32) -> f32 {
    let px = (13.0 * s).max(9.0);
    let tw = crate::text::width(label, px, 700) + 14.0 * s;
    c.rrect(
        x,
        y + 2.0 * s,
        tw,
        24.0 * s,
        pal.round * s,
        Rgba::hex(0x060711).a(0.6),
    );
    c.rrect(
        x,
        y,
        tw,
        24.0 * s,
        pal.round * s,
        Paint::Linear(
            pal.chip.mix(pal.text, 0.12),
            pal.chip,
            x,
            y,
            x,
            y + 24.0 * s,
        ),
    );
    c.rrect_line(x, y, tw, 24.0 * s, pal.round * s, 1.0 * s, pal.line);
    c.text(label, x, y, tw, 24.0 * s, px, 700, pal.text, Align::Center);
    tw
}

/// A shoulder button (LB, L1), drawn as the pill it is on the pad.
fn shoulder(c: &mut Canvas, pal: &Palette, x: f32, y: f32, label: &str, s: f32) -> f32 {
    let px = (12.0 * s).max(9.0);
    let tw = crate::text::width(label, px, 700) + 16.0 * s;
    c.rrect(x, y + 2.0 * s, tw, 20.0 * s, 10.0 * s, pal.chip);
    c.rrect_line(x, y + 2.0 * s, tw, 20.0 * s, 10.0 * s, 1.0 * s, pal.line);
    c.text(
        label,
        x,
        y + 2.0 * s,
        tw,
        20.0 * s,
        px,
        700,
        pal.text,
        Align::Center,
    );
    tw
}

/// The d-pad with the arms in `lit` (`input::UP`...) bright.
fn dpad(c: &mut Canvas, pal: &Palette, x: f32, y: f32, lit: u16, s: f32) -> f32 {
    let (sz, arm) = (24.0 * s, 8.0 * s);
    let (cx, cy) = (x + sz / 2.0, y + sz / 2.0);
    c.rrect(cx - arm / 2.0, y, arm, sz, 2.0 * s, pal.chip);
    c.rrect(x, cy - arm / 2.0, sz, arm, 2.0 * s, pal.chip);
    let reach = sz / 2.0 - arm / 2.0;
    for (bit, dx, dy) in [
        (input::UP, 0.0, -1.0),
        (input::DOWN, 0.0, 1.0),
        (input::LEFT, -1.0, 0.0),
        (input::RIGHT, 1.0, 0.0),
    ] {
        if lit & bit != 0 {
            let (ax, ay) = (cx + dx * reach, cy + dy * reach);
            c.rrect(
                ax - arm / 2.0 + 1.0 * s,
                ay - arm / 2.0 + 1.0 * s,
                arm - 2.0 * s,
                arm - 2.0 * s,
                1.5 * s,
                pal.text,
            );
        }
    }
    sz
}

/// A face button: a letter on Xbox pads, a shape on PlayStation ones (cross, circle).
fn face(c: &mut Canvas, pal: &Palette, x: f32, y: f32, button: u16, device: Device, s: f32) -> f32 {
    let r = 12.0 * s;
    let (cx, cy) = (x + r, y + r);
    c.circle(cx, cy, r, pal.chip);
    c.arc(cx, cy, r, s.max(0.9), 1.0, pal.sub.a(0.65));
    if device == Device::PlayStation {
        let k = r * 0.42;
        match button {
            input::A => {
                c.line(cx - k, cy - k, cx + k, cy + k, 2.0 * s, pal.text);
                c.line(cx - k, cy + k, cx + k, cy - k, 2.0 * s, pal.text);
            }
            _ => {
                c.arc(cx, cy, k * 1.18, (2.0 * s).max(1.1), 1.0, pal.text);
            }
        }
    } else {
        let l = if button == input::A { "A" } else { "B" };
        c.text(
            l,
            x,
            y,
            r * 2.0,
            r * 2.0,
            13.0 * s,
            700,
            pal.text,
            Align::Center,
        );
    }
    r * 2.0
}

/// One thing to press in a hint.
#[derive(Clone, Copy)]
enum Press<'a> {
    Key(&'a str),
    Shoulders,
    Dpad(u16),
    Face(u16),
}

/// The footer's hints: what to press, then what it does; returns where they end.
pub fn footer(
    c: &mut Canvas,
    pal: &Palette,
    x: f32,
    y: f32,
    st: &ListState,
    lang: Lang,
    s: f32,
) -> f32 {
    let w = crate::i18n::words(lang);
    let sw = crate::i18n::settings_words(lang);
    let pad = st.device != Device::Keys;
    let (l, r) = if st.device == Device::PlayStation {
        ("L1", "R1")
    } else {
        ("LB", "RB")
    };
    let close: Vec<Press> = if pad {
        vec![Press::Face(input::B)]
    } else {
        vec![Press::Key(&st.key)]
    };
    let tabs: Vec<Press> = if pad {
        vec![Press::Shoulders]
    } else {
        vec![Press::Key("Tab")]
    };
    let hints: Vec<(Vec<Press>, &str)> = if st.filter == crate::ui::Filter::Settings {
        vec![
            (
                if pad {
                    vec![Press::Dpad(input::UP | input::DOWN)]
                } else {
                    vec![Press::Key("\u{2191}"), Press::Key("\u{2193}")]
                },
                sw.hint_choose,
            ),
            (
                if pad {
                    vec![Press::Dpad(input::LEFT | input::RIGHT)]
                } else {
                    vec![Press::Key("\u{2190}"), Press::Key("\u{2192}")]
                },
                sw.hint_change,
            ),
            (
                if pad {
                    vec![Press::Face(input::A)]
                } else {
                    vec![Press::Key("Enter")]
                },
                sw.hint_do,
            ),
            (tabs, w.hint_filter),
            (close, w.hint_close),
        ]
    } else if st.filter == crate::ui::Filter::Hundred {
        vec![(tabs, w.hint_filter), (close, w.hint_close)]
    } else if pal.accent == crate::ui::palette().accent {
        let pages = if pad {
            vec![Press::Dpad(input::LEFT | input::RIGHT)]
        } else {
            vec![Press::Key("PgUp"), Press::Key("PgDn")]
        };
        vec![(pages, w.hint_pages), (tabs, w.hint_filter), (close, w.hint_close)]
    } else {
        let arrows = if pad {
            vec![Press::Dpad(
                input::LEFT | input::RIGHT | input::UP | input::DOWN,
            )]
        } else {
            vec![
                Press::Key("←"),
                Press::Key("↑"),
                Press::Key("↓"),
                Press::Key("→"),
            ]
        };
        let mut group = vec![(arrows, sw.hint_choose)];
        if !pad {
            group.push((vec![Press::Key("PgUp"), Press::Key("PgDn")], w.hint_pages));
        }
        group.extend([(tabs, w.hint_filter), (close, w.hint_close)]);
        group
    };
    let mut kx = x;
    for (presses, what) in hints {
        for p in presses {
            kx += match p {
                Press::Key(k) => key_chord(c, pal, kx, y, k, s),
                Press::Shoulders => {
                    let a = shoulder(c, pal, kx, y, l, s) + 4.0 * s;
                    a + shoulder(c, pal, kx + a, y, r, s)
                }
                Press::Dpad(lit) => dpad(c, pal, kx, y, lit, s),
                Press::Face(b) => face(c, pal, kx, y, b, st.device, s),
            } + 5.0 * s;
        }
        kx += 3.0 * s;
        let tw = crate::text::width(what, 14.0 * s, 400);
        c.text(
            what,
            kx,
            y - 3.0 * s,
            tw + 4.0 * s,
            30.0 * s,
            14.0 * s,
            400,
            pal.sub,
            Align::Left,
        );
        kx += tw + 24.0 * s;
    }
    kx
}

// Leave the bottom 58 units free for confirmation and key capture messages.
fn setting_step(pal: &Palette) -> f32 {
    if pal.accent == crate::ui::palette().accent { 47.0 } else { 39.0 }
}

/// One line of the settings page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub label: String,
    pub value: String,
    /// Done with A / Enter rather than changed with left and right.
    pub action: bool,
}

/// The settings page as the player sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsView {
    pub rows: Vec<Row>,
    pub sel: usize,
    /// A line under the rows: a question to confirm, or what just happened.
    pub note: String,
}

/// The settings rows in the area (x, y, w, h).
#[allow(clippy::too_many_arguments)]
pub fn settings_body(
    c: &mut Canvas,
    pal: &Palette,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    v: &SettingsView,
    s: f32,
) {
    settings_draw(c, pal, x, y, w, h, v, v.sel as f32, 10.0, s);
}

#[allow(clippy::too_many_arguments)]
pub fn settings_motion(
    c: &mut Canvas,
    pal: &Palette,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    st: &ListState,
    s: f32,
) {
    let t = ease((st.motion.clock - st.motion.changed_at) / 0.22);
    let from = st
        .motion
        .from_sel
        .min(st.settings.rows.len().saturating_sub(1)) as f32;
    settings_draw(
        c,
        pal,
        x,
        y,
        w,
        h,
        &st.settings,
        from + (st.settings.sel as f32 - from) * t,
        st.motion.clock,
        s,
    );
}

#[allow(clippy::too_many_arguments)]
fn settings_draw(
    c: &mut Canvas,
    pal: &Palette,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    v: &SettingsView,
    sel: f32,
    clock: f32,
    s: f32,
) {
    let rh = (setting_step(pal) - 3.0) * s;
    let gap = 3.0 * s;
    let col = w * 0.52;
    let sy = y + sel * (rh + gap);
    // Cached frames defer the moving highlight until after the content surface is drawn.
    if clock != f32::MAX {
        c.rrect(
            x,
            sy,
            w,
            rh,
            pal.round * s,
            Paint::Linear(pal.pick, pal.pick.a(0.025), x, sy, x + w, sy),
        );
        c.rrect_line(
            x,
            sy,
            w,
            rh,
            pal.round * s,
            1.0 * s,
            Paint::Linear(pal.accent.a(0.65), pal.accent.a(0.12), x, sy, x, sy + rh),
        );
        c.rrect(
            x + 1.0 * s,
            sy + 12.0 * s,
            3.0 * s,
            rh - 24.0 * s,
            1.5 * s,
            pal.accent,
        );
    }
    for (i, row) in v.rows.iter().enumerate() {
        let ry = y + i as f32 * (rh + gap);
        if ry + rh > y + h - 40.0 * s {
            break;
        }
        let on = i == v.sel;
        c.line(
            x + 18.0 * s,
            ry + rh + 2.0 * s,
            x + w - 18.0 * s,
            ry + rh + 2.0 * s,
            0.5 * s,
            pal.line.a(0.05),
        );
        c.text(
            &row.label,
            x + 18.0 * s,
            ry,
            col,
            rh,
            16.5 * s,
            if on { 700 } else { 500 },
            if on { pal.text } else { pal.sub },
            Align::Left,
        );
        let vx = x + col;
        let vw = w - col - 18.0 * s;
        if row.action {
            let tw = crate::text::width(&row.value, 15.0 * s, 700) + 28.0 * s;
            let bx = vx + vw - tw;
            if on {
                c.rrect(
                    bx,
                    ry + 8.0 * s,
                    tw,
                    rh - 16.0 * s,
                    pal.round * s,
                    pal.accent,
                );
            } else {
                c.rrect_line(
                    bx,
                    ry + 8.0 * s,
                    tw,
                    rh - 16.0 * s,
                    pal.round * s,
                    1.2 * s,
                    pal.line,
                );
            }
            c.text(
                &row.value,
                bx,
                ry,
                tw,
                rh,
                15.0 * s,
                700,
                if on { pal.on_accent } else { pal.sub },
                Align::Center,
            );
        } else if i == 8 {
            let tw = row
                .value
                .split('+')
                .filter(|k| !k.is_empty())
                .map(|k| crate::text::width(k, 13.0 * s, 700) + 14.0 * s)
                .sum::<f32>()
                + row.value.matches('+').count() as f32 * 13.0 * s;
            key_chord(
                c,
                pal,
                vx + vw - tw,
                ry + (rh - 24.0 * s) / 2.0,
                &row.value,
                s,
            );
        } else if i == 5 || i == 7 {
            let off = crate::i18n::ALL
                .iter()
                .any(|l| row.value == crate::i18n::settings_words(*l).off);
            let bx = vx + vw - 44.0 * s;
            let by = ry + (rh - 22.0 * s) / 2.0;
            c.text(
                &row.value,
                vx,
                ry,
                vw - 58.0 * s,
                rh,
                15.0 * s,
                500,
                pal.sub,
                Align::Right,
            );
            c.rrect(
                bx,
                by,
                44.0 * s,
                22.0 * s,
                11.0 * s,
                if off { pal.chip } else { pal.accent },
            );
            c.circle(
                bx + if off { 11.0 * s } else { 33.0 * s },
                by + 11.0 * s,
                8.0 * s,
                if off { pal.sub } else { pal.on_accent },
            );
        } else {
            let arrows = if on { 26.0 * s } else { 0.0 };
            c.text(
                &row.value,
                vx,
                ry,
                vw - arrows,
                rh,
                16.0 * s,
                600,
                pal.text,
                Align::Right,
            );
            if on {
                let ax = vx + vw - 12.0 * s;
                let ay = ry + rh / 2.0;
                let tw = crate::text::width(&row.value, 16.0 * s, 600);
                // < before the value, > after it
                chevron(c, vx + vw - arrows - tw - 16.0 * s, ay, -1.0, pal.accent, s);
                chevron(c, ax, ay, 1.0, pal.accent, s);
            }
        }
    }
    if !v.note.is_empty() {
        c.rrect(x, y + h - 58.0 * s, w, 48.0 * s, pal.round * s, pal.pick);
        let fs = (14.0 * s)
            .min((14.0 * s * w / crate::text::width(&v.note, 14.0 * s, 600)).max(10.0 * s));
        c.text(
            &v.note,
            x + 12.0 * s,
            y + h - 56.0 * s,
            w - 24.0 * s,
            44.0 * s,
            fs,
            600,
            pal.accent,
            Align::Center,
        );
    }
}

fn chevron(c: &mut Canvas, x: f32, y: f32, dir: f32, col: Rgba, s: f32) {
    let k = 5.0 * s;
    c.line(x - dir * k * 0.5, y - k, x + dir * k * 0.5, y, 2.2 * s, col);
    c.line(x + dir * k * 0.5, y, x - dir * k * 0.5, y + k, 2.2 * s, col);
}

/// A trophy (cup, handles, stem, base) sized to a circle of radius `r`; `bg` cuts the handles.
pub fn trophy(c: &mut Canvas, cx: f32, cy: f32, r: f32, fg: Rgba, bg: Rgba) {
    trophy_paint(c, cx, cy, r, fg.into(), bg);
}

pub fn trophy_paint(c: &mut Canvas, cx: f32, cy: f32, r: f32, fg: Paint, bg: Rgba) {
    let u = r / 16.0;
    for side in [-1.0, 1.0] {
        c.rrect_line(
            cx + if side < 0.0 { -12.0 * u } else { 4.0 * u },
            cy - 8.0 * u,
            8.0 * u,
            10.0 * u,
            4.0 * u,
            (2.0 * u).max(0.85),
            fg,
        );
    }
    c.rrect(cx - 1.5 * u, cy, 3.0 * u, 9.0 * u, u, fg);
    c.rrect(cx - 7.0 * u, cy - 10.0 * u, 14.0 * u, 14.0 * u, 7.0 * u, fg);
    c.rrect(cx - 7.0 * u, cy - 10.0 * u, 14.0 * u, 7.0 * u, 1.0 * u, fg);
    c.rrect(cx - 8.0 * u, cy - 11.0 * u, 16.0 * u, 2.0 * u, u, fg);
    c.rrect(cx - 6.0 * u, cy + 8.0 * u, 12.0 * u, 2.8 * u, u, fg);
    if r > 10.0 {
        c.line(
            cx - 4.0 * u,
            cy - 7.0 * u,
            cx - 4.0 * u,
            cy - 3.0 * u,
            1.5 * u,
            bg.a(0.36),
        );
        c.line(
            cx - 2.0 * u,
            cy + 6.0 * u,
            cx + 2.0 * u,
            cy + 6.0 * u,
            1.6 * u,
            fg,
        );
    }
}

/// Fit the whole panel, including the shadow, inside the game window.
pub fn list_scale(theme: Theme, width: f32, height: f32, scale: f32) -> f32 {
    let (w, h, share) = match theme {
        Theme::Own => (1134.0, 934.0, 934.0 / 1080.0),
        Theme::Xbox | Theme::PlayStation => (1440.0, 810.0, 1.0),
    };
    let fit = (height / h).min(width / w);
    (fit * share * scale.min(1.0)).min(2.0)
}

/// Achievements on one page of the list in `theme`.
pub fn per_page(theme: Theme) -> usize {
    match theme {
        Theme::Own => crate::ui::PER_PAGE,
        Theme::Xbox => crate::xbox::PER_PAGE,
        Theme::PlayStation => crate::ps::PER_PAGE,
    }
}

/// Pages of the list in `theme` for `count` achievements.
pub fn pages(theme: Theme, count: usize) -> usize {
    count.div_ceil(per_page(theme)).max(1)
}

/// How long the toast takes to come in, in seconds.
pub fn toast_in(theme: Theme) -> f32 {
    match theme {
        Theme::Xbox => 0.58,
        Theme::PlayStation => 0.25,
        Theme::Own => 0.3,
    }
}

/// Whether the list should be drawn again next frame: while it opens and right after a change.
/// Themes with motion that keeps going can say yes for longer.
pub fn list_animating(_theme: Theme, st: &ListState) -> bool {
    st.motion.moving() || LIST_PENDING.get()
}

/// Whether the toast should be drawn again next frame; `open` is the time since it started
/// over `toast_in` (1 when it is fully in, more after).
pub fn toast_live(theme: Theme, open: f32) -> bool {
    open * toast_in(theme) < toast_in(theme).max(0.5) || TOAST_PENDING.get()
}

pub fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn key_chord(c: &mut Canvas, pal: &Palette, x: f32, y: f32, keys: &str, s: f32) -> f32 {
    let mut dx = 0.0;
    for (i, key) in keys.split('+').filter(|k| !k.is_empty()).enumerate() {
        if i > 0 {
            c.text(
                "+",
                x + dx,
                y,
                13.0 * s,
                24.0 * s,
                12.0 * s,
                400,
                pal.dim,
                Align::Center,
            );
            dx += 13.0 * s;
        }
        dx += keycap(c, pal, x + dx, y, key, s);
    }
    dx
}

pub fn finish_list(c: Canvas, st: &ListState) -> Canvas {
    let t = ease(st.motion.clock / 0.3);
    c.reveal(t, 0.0, ((1.0 - t) * 14.0).round(), 1.0)
}

/// A single moving tab indicator, with label metrics stable across selection changes.
#[allow(clippy::too_many_arguments)]
pub fn tabs(
    c: &mut Canvas,
    pal: &Palette,
    lang: Lang,
    total: usize,
    got: usize,
    st: &ListState,
    x: f32,
    y: f32,
    w: f32,
    style: u8,
    s: f32,
) {
    let labels: Vec<_> = crate::ui::tabs_of(lang, total, got)
        .into_iter()
        .map(|(f, n, k)| (f, k.map_or(n.to_string(), |k| format!("{n}  {k}"))))
        .collect();
    let w = if style == 0 { w } else { w.min(920.0 * s) };
    let size = if style == 0 { 15.0 } else { 18.0 };
    let weight = 600;
    let natural: f32 = labels
        .iter()
        .map(|(_, t)| crate::text::width(t, size * s, weight) + 30.0 * s)
        .sum::<f32>()
        + 40.0 * s;
    let ratio = (w / natural).min(1.0);
    let fs = size * s * ratio;
    let mut positions = Vec::new();
    let mut tx = x;
    for (_, t) in &labels {
        let tw = crate::text::width(t, fs, weight) + 30.0 * s * ratio;
        positions.push((tx, tw));
        tx += tw + 10.0 * s * ratio;
    }
    let cur = labels
        .iter()
        .position(|(f, _)| *f == st.filter)
        .unwrap_or(0);
    let prev = st
        .motion
        .from_filter
        .and_then(|f| labels.iter().position(|(a, _)| *a == f))
        .unwrap_or(cur);
    let t = ease((st.motion.clock - st.motion.changed_at) / 0.28);
    let (ax, aw) = positions[prev];
    let (bx, bw) = positions[cur];
    let (ix, iw) = (ax + (bx - ax) * t, aw + (bw - aw) * t);
    if style == 1 {
        c.rrect(ix, y + 34.0 * s, iw, 4.0 * s, 2.0 * s, pal.accent);
    } else if style == 0 {
        c.rrect(
            ix,
            y,
            iw,
            34.0 * s,
            17.0 * s,
            Paint::Linear(
                pal.accent,
                pal.accent.mix(pal.on_accent, 0.15),
                ix,
                y,
                ix,
                y + 34.0 * s,
            ),
        );
    } else {
        c.rrect(ix, y, iw, 34.0 * s, 17.0 * s, pal.accent);
    }
    for (i, (_, text)) in labels.iter().enumerate() {
        let (tx, tw) = positions[i];
        let center = tx + tw * 0.5;
        let coverage = if (ix..ix + iw).contains(&center) {
            1.0
        } else {
            0.0
        };
        if style == 0 && i != cur {
            c.rrect_line(tx, y, tw, 34.0 * s, 17.0 * s, s, pal.line);
        }
        let col = if style == 1 {
            if i == cur {
                pal.text
            } else {
                pal.sub
            }
        } else {
            pal.sub.mix(pal.on_accent, coverage)
        };
        c.text(text, tx, y, tw, 34.0 * s, fs, weight, col, Align::Center);
    }
}

/// The 100% tab: the game's completion large, with its bar, then the counters as rows.
#[allow(clippy::too_many_arguments)]
pub fn hundred_body<'a>(
    c: &mut Canvas,
    theme: Theme,
    pal: &Palette,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    v: &crate::ui::HundredView,
    lang: Lang,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    s: f32,
) {
    let hw = crate::i18n::hundred_words(lang);
    c.text(
        hw.completion,
        x,
        y + 4.0 * s,
        w * 0.5,
        30.0 * s,
        17.0 * s,
        600,
        pal.sub,
        Align::Left,
    );
    let big = v.percent.map_or("?".to_string(), |p| format!("{p:.2}%"));
    c.text(
        &big,
        x,
        y + 30.0 * s,
        w * 0.5,
        60.0 * s,
        46.0 * s,
        700,
        pal.text,
        Align::Left,
    );
    let sub = if v.live {
        hw.live.to_string()
    } else if v.percent.is_some() {
        crate::i18n::fill(hw.from_save, &v.save, &v.when)
    } else {
        hw.no_save.to_string()
    };
    let own = theme == Theme::Own;
    if own {
        c.text(&sub, x + w * 0.3, y + 30.0 * s, w * 0.7, 60.0 * s, 14.0 * s, 400, pal.sub, Align::Right);
    } else {
        let time = v.time;
        let words = crate::i18n::time_words(lang);
        let values = [time.total, time.jason, time.lucia, time.together];
        let count = values.iter().flatten().count();
        let width = w * 0.70 / count.max(1) as f32;
        let mut left = x + w * 0.30;
        for (label, ms) in words.labels.into_iter().zip(values) {
            let Some(ms) = ms else { continue };
            c.rrect(left, y + 29.0 * s, s, 50.0 * s, 0.0, pal.line);
            c.text(
                label,
                left,
                y + 24.0 * s,
                width,
                26.0 * s,
                15.0 * s,
                400,
                pal.sub,
                Align::Center,
            );
            c.text(
                &words.duration(ms),
                left,
                y + 48.0 * s,
                width,
                36.0 * s,
                21.0 * s,
                700,
                pal.text,
                Align::Center,
            );
            left += width;
        }
        c.text(
            &sub,
            x + w * 0.31,
            y,
            w * 0.69,
            22.0 * s,
            14.0 * s,
            400,
            pal.sub,
            Align::Right,
        );
    }
    let by = y + 96.0 * s;
    let bar = Layout::for_theme(theme).bar * s;
    c.rrect(x, by, w, bar, bar * 0.5, pal.chip);
    if let Some(p) = v.percent {
        c.rrect(
            x,
            by,
            (w * p / 100.0).clamp(bar, w),
            bar,
            bar * 0.5,
            pal.accent,
        );
    }
    // All 35 goals remain visible; group cards share a common baseline.
    let top = by + 22.0 * s;
    let foot = y + h - 42.0 * s;
    let gap = 14.0 * s;
    let cw = (w - gap * 2.0) / 3.0;
    let common_height = if own {
        let most = (0..3u8)
            .map(|g| v.goals.iter().filter(|x| x.group == g).count())
            .max().unwrap_or(1).max(1);
        Some(((foot - top - 64.0 * s) / most as f32).min(32.0 * s))
    } else { None };
    for group in 0..3u8 {
        let gx = x + group as f32 * (cw + gap);
        let lines: Vec<_> = v.goals.iter().filter(|g| g.group == group).collect();
        let rh = common_height.unwrap_or_else(|| ((foot - top - 56.0 * s) / lines.len().max(1) as f32).min(32.0 * s));
        let share: u32 = lines.iter().map(|g| g.weight as u32).sum();
        let done_count = lines
            .iter()
            .filter(|g| g.have.is_some_and(|n| n >= g.need))
            .count();
        let card_h = foot - top;
        c.rrect(
            gx,
            top + 3.0 * s,
            cw,
            card_h,
            10.0 * s,
            Rgba(0.0, 0.0, 0.0, 0.16),
        );
        c.rrect(
            gx,
            top,
            cw,
            card_h,
            10.0 * s,
            Paint::Linear(pal.pick.a(0.09), pal.chip.a(0.06), gx, top, gx, foot),
        );
        c.rrect_line(
            gx,
            top,
            cw,
            card_h,
            10.0 * s,
            1.0 * s,
            Paint::Linear(pal.accent.a(0.24), pal.line.a(0.05), gx, top, gx, foot),
        );
        let ix = gx + 12.0 * s;
        let iw = cw - 24.0 * s;
        let group_name = crate::saves::group_name(group, lang);
        let title_px = (15.0 * s)
            .min(15.0 * s * (iw - 46.0 * s) / crate::text::width(group_name, 15.0 * s, 700));
        c.text(
            group_name,
            ix,
            top + 8.0 * s,
            iw - 42.0 * s,
            25.0 * s,
            title_px,
            700,
            pal.text,
            Align::Left,
        );
        c.text(
            &format!("{share}%"),
            ix + iw - 42.0 * s,
            top + 8.0 * s,
            42.0 * s,
            25.0 * s,
            13.0 * s,
            600,
            pal.accent,
            Align::Right,
        );
        c.rrect(ix, top + 42.0 * s, iw, 3.0 * s, 1.5 * s, pal.chip);
        if done_count > 0 {
            c.rrect(
                ix,
                top + 42.0 * s,
                iw * done_count as f32 / lines.len().max(1) as f32,
                3.0 * s,
                1.5 * s,
                pal.accent,
            );
        }
        for (i, g) in lines.iter().enumerate() {
            let ry = top + 51.0 * s + i as f32 * rh;
            let done = g.have.is_some_and(|n| n >= g.need);
            let num = |n: u32| crate::saves::number(n, g.money, lang);
            let count = match g.have {
                Some(n) => format!(
                    "{}{} / {}",
                    num(n),
                    if g.at_least { "+" } else { "" },
                    num(g.need)
                ),
                None => format!("? / {}", num(g.need)),
            };
            let fs = if own { (rh * 0.57).min(14.0 * s) } else { (rh * 0.73).min(15.0 * s) };
            let cwid = crate::text::width(&count, fs, 600) + 6.0 * s;
            let col = if done {
                pal.accent
            } else if g.have.is_some() {
                pal.text
            } else {
                pal.sub.a(0.78)
            };
            let cy = ry + (rh - 3.0 * s) * 0.5;
            if done {
                c.line(ix, cy, ix + 3.0 * s, cy + 3.0 * s, 1.3 * s, col);
                c.line(
                    ix + 3.0 * s,
                    cy + 3.0 * s,
                    ix + 8.0 * s,
                    cy - 3.0 * s,
                    1.3 * s,
                    col,
                );
            } else {
                c.circle(ix + 4.0 * s, cy, 2.0 * s, col.a(0.45));
            }
            let nw = iw - cwid - 20.0 * s;
            let name_fs = fs.min((fs * nw / crate::text::width(&g.name, fs, 400)).max(10.0 * s));
            c.text(
                &g.name,
                ix + 14.0 * s,
                ry,
                nw,
                rh - 3.0 * s,
                name_fs,
                400,
                col,
                Align::Left,
            );
            c.text(
                &count,
                ix + iw - cwid,
                ry,
                cwid,
                rh - 3.0 * s,
                fs,
                600,
                col,
                Align::Right,
            );
            if let Some(n) = g.have {
                let f = (n as f32 / g.need.max(1) as f32).min(1.0);
                c.rrect(
                    ix + 14.0 * s,
                    ry + rh - 2.0 * s,
                    iw - 14.0 * s,
                    1.5 * s,
                    0.75 * s,
                    pal.chip.a(0.3),
                );
                if f > 0.0 {
                    c.rrect(
                        ix + 14.0 * s,
                        ry + rh - 2.0 * s,
                        ((iw - 14.0 * s) * f).max(1.5 * s),
                        1.5 * s,
                        0.75 * s,
                        pal.accent.a(0.6),
                    );
                }
            }
        }
    }
    let _ = icons;
    c.text(
        hw.note,
        x,
        y + h - 26.0 * s,
        w,
        22.0 * s,
        13.0 * s,
        400,
        pal.sub,
        Align::Center,
    );
}

fn theme_style(theme: Theme) -> u8 {
    match theme {
        Theme::Own => 0,
        Theme::Xbox => 1,
        Theme::PlayStation => 2,
    }
}

// The animated patches and the static frame must use the same coordinates.
struct Layout {
    tabs: f32,
    body: f32,
    scale: f32,
    settings_w: f32,
    settings_y: f32,
    bar: f32,
}

impl Layout {
    fn for_theme(theme: Theme) -> Self {
        if theme == Theme::Own {
            Self {
                tabs: 130.0,
                body: 174.0,
                scale: 1.0,
                settings_w: 1050.0,
                settings_y: 174.0,
                bar: 8.0,
            }
        } else {
            Self {
                tabs: 120.0,
                body: 164.0,
                scale: 1.0,
                settings_w: 1130.0,
                settings_y: 172.0,
                bar: 8.0,
            }
        }
    }
}

pub(crate) fn has_recent(filter: crate::ui::Filter, got: usize) -> bool {
    filter == crate::ui::Filter::All && got > 0
}

#[allow(clippy::too_many_arguments)]
fn recent<'a>(
    c: &mut Canvas,
    theme: Theme,
    pal: &Palette,
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    s: f32,
) {
    use crate::ui::{label, visible, Filter};
    let words = crate::i18n::words(lang);
    let (left, top, width, size) = match theme {
        Theme::Own => (60.0, 116.0, 1320.0, 44.0),
        Theme::Xbox => (410.0, 170.0, 970.0, 40.0),
        Theme::PlayStation => (60.0, 170.0, 876.0, 38.0),
    };
    let (left, top, width, size) = (left * s, top * s, width * s, size * s);
    let own = theme == Theme::Own;
    let xbox = theme == Theme::Xbox;
    let weight = if xbox { 600 } else { 400 };
    c.text(
        words.recent,
        left,
        top,
        width,
        22.0 * s,
        16.0 * s,
        weight,
        if own { pal.accent } else { pal.text },
        Align::Left,
    );
    let y = top + 27.0 * s;
    let gap = 8.0 * s;
    const LIMIT: usize = 5;
    let w = (width + gap) / LIMIT as f32 - gap;
    let h = 60.0 * s;
    for (i, id) in visible(p, pack, Filter::Unlocked)
        .into_iter()
        .take(LIMIT)
        .enumerate()
    {
        let x = left + i as f32 * (w + gap);
        let bg = match theme {
            Theme::Own => pal.chip.a(0.40),
            Theme::Xbox => Rgba::hex(0x2c2c2e),
            Theme::PlayStation => pal.text.a(0.08),
        };
        c.rrect(x, y, w, h, pal.round * s, bg);
        let ix = x + gap;
        let cy = y + 0.5 * h;
        if let Some(img) = icons(id) {
            c.image(img, ix, cy - size * 0.5, size, 4.0 * s, false);
        } else if own {
            crate::ui::emblem(c, ix + size * 0.5, cy, size * 0.43, true);
        } else {
            trophy(c, ix + size * 0.5, cy, size * 0.42, pal.text, pal.chip);
        }
        let tx = ix + size + gap;
        let tw = x + w - gap - tx;
        let name = label(words, pack, p, id, false).0;
        c.caption(
            &name,
            tx,
            y + 2.0 * s,
            tw,
            34.0 * s,
            if own { 16.0 * s } else { 14.0 * s },
            weight,
            pal.text,
            Align::Left,
        );
        // Old progress files without a date use 1 as the unlock marker.
        let date = match p.get(id).unlocked_at {
            1 => String::new(),
            at => crate::i18n::date(lang, at),
        };
        c.text(
            &date,
            tx,
            y + 34.0 * s,
            tw,
            19.0 * s,
            if own { 14.0 * s } else { 13.0 * s },
            400,
            pal.sub,
            Align::Left,
        );
        if xbox {
            c.text(
                &format!("{} G", crate::xbox::score(id)),
                tx,
                y + 34.0 * s,
                tw,
                19.0 * s,
                13.0 * s,
                600,
                pal.accent,
                Align::Right,
            );
        } else if !own {
            crate::ps::recent_cup(c, id, tx + tw - 9.0 * s, y + 43.0 * s, s);
        }
    }
}

/// Dynamic content starts below the header. The snapshot underneath also supplies
/// the background for the moving indicator and row transitions.
#[allow(clippy::too_many_arguments)]
pub fn body<'a>(
    c: &mut Canvas,
    theme: Theme,
    pal: &Palette,
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Vec<u32> {
    let all = pack.all_ids(p.items.keys().copied());
    let words = crate::i18n::words(lang);
    let ids = crate::ui::visible(p, pack, st.filter);
    let layout = Layout::for_theme(theme);
    let unit = s * layout.scale;
    let got = p.unlocked_among(&all);
    if has_recent(st.filter, got) {
        recent(c, theme, pal, lang, pack, p, icons, s);
    }
    if let Some(ms) = st.hundred.time.total {
        c.text(
            &crate::i18n::time_words(lang).summary(ms),
            990.0 * s,
            layout.tabs * s - 2.0 * unit,
            390.0 * s,
            38.0 * unit,
            18.0 * unit,
            600,
            pal.text,
            Align::Right,
        );
    }
    tabs(
        c,
        pal,
        lang,
        all.len(),
        got,
        st,
        60.0 * s,
        layout.tabs * s,
        1320.0 * s,
        theme_style(theme),
        unit,
    );
    c.rrect(60.0 * s, 754.0 * s, 1320.0 * s, s, 0.0, pal.line);
    footer(c, pal, 60.0 * s, 771.0 * s, st, lang, s);
    match st.filter {
        crate::ui::Filter::Settings => settings_motion(
            c,
            pal,
            (1440.0 - layout.settings_w) * 0.5 * s,
            172.0 * s,
            layout.settings_w * s,
            576.0 * unit,
            st,
            unit,
        ),
        crate::ui::Filter::Hundred => hundred_body(
            c,
            theme,
            pal,
            60.0 * s,
            (layout.body + 8.0) * s,
            1320.0 * s,
            (740.0 - layout.body) * s,
            &st.hundred,
            lang,
            icons,
            unit,
        ),
        _ => {
            let n = pages(theme, ids.len());
            c.text(
                &crate::i18n::fill(words.page, st.page.min(n - 1) + 1, n),
                1110.0 * s,
                769.0 * s,
                270.0 * s,
                28.0 * s,
                16.0 * s,
                600,
                pal.sub,
                Align::Right,
            );
            if ids.is_empty() {
                c.text(
                    if pack.ids.is_empty() {
                        words.no_pack
                    } else {
                        words.empty
                    },
                    80.0 * s,
                    350.0 * s,
                    1280.0 * s,
                    110.0 * s,
                    24.0 * s,
                    400,
                    pal.sub,
                    Align::Center,
                );
            }
        }
    }
    ids.into_iter()
        .skip(st.page * per_page(theme))
        .take(per_page(theme))
        .collect()
}

pub fn status(lang: Lang, p: &Progress, id: u32, secret: bool) -> String {
    let e = p.get(id);
    if e.unlocked_at == 1 {
        // A legacy or imported unlock has no known date.
        String::new()
    } else if e.unlocked() {
        crate::i18n::date(lang, e.unlocked_at)
    } else if !secret && e.pct > 0 {
        crate::ui::progress_text(id, e.pct, lang)
    } else {
        crate::i18n::words(lang).locked.into()
    }
}
