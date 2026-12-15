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

/// The unlock toast in `theme`. `open` runs 0 to 1 while it comes in (themes that unfold use it).
#[allow(clippy::too_many_arguments)]
/// `open` is the time since the toast started over `toast_in`: 0 to 1 while it comes in, then on.
pub fn toast(
    theme: Theme,
    lang: Lang,
    id: u32,
    name: &str,
    icon: Option<&Image>,
    got: usize,
    total: usize,
    s: f32,
    open: f32,
) -> Canvas {
    let w = crate::i18n::words(lang);
    match theme {
        Theme::Own => {
            let mut c = crate::ui::toast(w, name, icon, got, total, s);
            c.sheen(
                18.0 * s,
                18.0 * s,
                540.0 * s,
                96.0 * s,
                48.0 * s,
                (open * 0.3 - 0.35).max(0.0) / 3.6,
                0.12,
            );
            let t = ease(open);
            c.reveal(t, 0.0, (1.0 - t) * 16.0 * s, 0.94 + 0.06 * t)
        }
        Theme::Xbox => crate::xbox::toast(w, id, name, icon, s, open),
        Theme::PlayStation => crate::ps::toast_motion(w, id, name, icon, s, open),
    }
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
        reveal_hidden: st.reveal_hidden,
        key: st.key.clone(),
        device: st.device,
        settings: st.settings.clone(),
        hundred: st.hundred.clone(),
        motion: st.motion,
    };
    // Also tolerate callers which report the current selection as `from_*`. Remember
    // what was actually drawn, without requiring a change in the runtime's state layout.
    DRAWN.with(|last| {
        let mut last = last.borrow_mut();
        if let Some(old) = last.as_mut().filter(|old| st.motion.clock >= old.clock) {
            if old.filter != st.filter || old.page != st.page || old.sel != st.settings.sel {
                old.from = (old.filter, old.page, old.sel);
            }
            if st.motion.from_filter == Some(st.filter) {
                view.motion.from_filter = Some(old.from.0);
                view.motion.from_page = old.from.1;
                view.motion.from_sel = old.from.2;
            }
            old.filter = st.filter;
            old.page = st.page;
            old.sel = st.settings.sel;
            old.clock = st.motion.clock;
        } else {
            *last = Some(Drawn {
                filter: st.filter,
                page: st.page,
                sel: st.settings.sel,
                clock: st.motion.clock,
                from: (st.filter, st.page, st.settings.sel),
            });
        }
    });
    let st = &view;
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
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
    let settled = st.motion.clock >= 0.55 && st.motion.clock - st.motion.changed_at >= 0.5;
    let stable = ListState {
        filter: st.filter,
        page: st.page,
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
        PREVIOUS.with(|old| *old.borrow_mut() = cache.as_ref().map(|(_, c)| c.clone()));
        let c = draw();
        *cache = Some((key, c.clone()));
        c
    });
    let phase = st.motion.clock / 8.0;
    if settled {
        match theme {
            Theme::Own => c.sheen(42.0 * s, 118.0 * s, 1050.0 * s, 2.0 * s, s, phase, 0.28),
            Theme::Xbox => c.sheen(
                26.0 * s,
                86.0 * s,
                1088.0 * s,
                4.0 * s,
                2.0 * s,
                phase,
                0.22,
            ),
            Theme::PlayStation => c.sheen(
                770.0 * s,
                80.0 * s,
                300.0 * s,
                6.0 * s,
                3.0 * s,
                phase,
                0.22,
            ),
        }
    }
    let (x, y, w, h, r, step, cols, pal) = match theme {
        Theme::Own => (
            42.0,
            174.0,
            520.0,
            74.0,
            14.0,
            84.0,
            2,
            crate::ui::palette(),
        ),
        Theme::Xbox => (
            26.0,
            158.0,
            540.0,
            74.0,
            4.0,
            82.0,
            2,
            crate::xbox::palette(),
        ),
        Theme::PlayStation => (
            30.0,
            184.0,
            1040.0,
            74.0,
            10.0,
            82.0,
            1,
            crate::ps::palette(),
        ),
    };
    if !settled {
        if st.motion.from_filter.is_some_and(|prev| prev != st.filter) {
            let (ty, tw, tx, style) = match theme {
                Theme::Own => (130.0, 1050.0, 42.0, 0),
                Theme::Xbox => (108.0, 1088.0, 26.0, 1),
                Theme::PlayStation => (128.0, 1040.0, 30.0, 0),
            };
            let mut strip =
                c.background_strip(0, (ty * s) as usize, c.w, (42.0 * s).ceil() as usize);
            let all = pack.all_ids(p.items.keys().copied());
            tabs(
                &mut strip,
                &pal,
                lang,
                all.len(),
                p.unlocked_among(&all),
                st,
                tx * s,
                0.0,
                tw * s,
                style,
                s,
            );
            c.patch_region(&strip, 0, (ty * s) as usize);
        }
        if matches!(
            st.filter,
            crate::ui::Filter::Hundred | crate::ui::Filter::Settings
        ) {
            let width = c.w as f32 - x * s * 2.0;
            c.animate_rows(
                x * s,
                y * s,
                width,
                660.0 * s,
                680.0 * s,
                0.0,
                1,
                vec![row_motion(st, 0)],
            );
        } else {
            let times = (0..per_page(theme))
                .map(|slot| row_motion(st, slot / cols))
                .collect();
            c.animate_rows(
                x * s,
                y * s,
                w * s,
                h * s,
                step * s,
                if theme == Theme::Xbox {
                    8.0 * s
                } else {
                    10.0 * s
                },
                cols,
                times,
            );
        }
        if st.motion.clock < 0.55 {
            let all = pack.all_ids(p.items.keys().copied());
            let got = p.unlocked_among(&all);
            let frac = if theme == Theme::Xbox {
                let total: u32 = all.iter().map(|id| crate::xbox::score(*id)).sum();
                let earned: u32 = all
                    .iter()
                    .filter(|id| p.get(**id).unlocked())
                    .map(|id| crate::xbox::score(*id))
                    .sum();
                earned as f32 / total.max(1) as f32
            } else {
                got as f32 / all.len().max(1) as f32
            };
            if theme == Theme::Own {
                let mut ring = c.background_strip(
                    (1014.0 * s) as usize,
                    (28.0 * s) as usize,
                    (84.0 * s) as usize,
                    (84.0 * s) as usize,
                );
                ring.arc(42.0 * s, 42.0 * s, 34.0 * s, 6.0 * s, 1.0, pal.chip);
                ring.arc(
                    42.0 * s,
                    42.0 * s,
                    34.0 * s,
                    6.0 * s,
                    frac * fill_motion(st),
                    pal.accent,
                );
                c.patch_region(&ring, (1014.0 * s) as usize, (28.0 * s) as usize);
            } else {
                let (bx, by, bw, bh) = if theme == Theme::Xbox {
                    (26.0, 86.0, 1088.0, 4.0)
                } else {
                    (770.0, 80.0, 300.0, 6.0)
                };
                progress_patch(
                    &mut c,
                    &pal,
                    bx * s,
                    by * s,
                    bw * s,
                    bh * s,
                    frac * fill_motion(st),
                );
            }
            if st.filter == crate::ui::Filter::Hundred {
                let bw = c.w as f32 - x * s * 2.0;
                progress_patch(
                    &mut c,
                    &pal,
                    x * s,
                    (y + 96.0) * s,
                    bw,
                    8.0 * s,
                    st.hundred.percent.unwrap_or(0.0) / 100.0 * fill_motion(st),
                );
            } else {
                let ids = crate::ui::visible(p, pack, st.filter);
                for (slot, id) in ids
                    .iter()
                    .skip(st.page * per_page(theme))
                    .take(per_page(theme))
                    .enumerate()
                {
                    let e = p.get(*id);
                    if !e.unlocked() && e.pct > 0 && (!pack.is_hidden(*id) || st.reveal_hidden) {
                        let (dx, dy, barw, barh) = match theme {
                            Theme::Own => (81.0, 62.0, 423.0, 4.0),
                            Theme::Xbox => (80.0, 63.0, 446.0, 4.0),
                            Theme::PlayStation => (82.0, 64.0, 768.0, 3.0),
                        };
                        let gap = if theme == Theme::Xbox { 8.0 } else { 10.0 };
                        let bar_palette = Palette {
                            accent: if theme == Theme::PlayStation {
                                Rgba::hex(0x3d8bff)
                            } else {
                                pal.accent
                            },
                            ..pal
                        };
                        progress_patch(
                            &mut c,
                            &bar_palette,
                            (x + (slot % cols) as f32 * (w + gap) + dx) * s,
                            (y + (slot / cols) as f32 * step + dy) * s,
                            barw * s,
                            barh * s,
                            e.pct as f32 / 100.0 * fill_motion(st),
                        );
                    }
                }
            }
        }
        if st.motion.clock > 0.55
            && (st.motion.from_filter.is_some_and(|prev| prev != st.filter)
                || st.motion.from_page != st.page)
        {
            c.transition_from(PREVIOUS.with(|old| old.borrow().clone()));
        }
        c = finish_list(c, st);
    }
    if st.filter == crate::ui::Filter::Settings {
        let age = ease((st.motion.clock - st.motion.changed_at) / 0.22);
        let sel =
            st.motion.from_sel as f32 + (st.settings.sel as f32 - st.motion.from_sel as f32) * age;
        let width = c.w as f32 - x * s * 2.0;
        let mut highlight = selection_surface(width, s, &pal);
        if settled {
            highlight.sheen(0.0, 0.0, width, SETTING_HEIGHT * s, pal.round * s, phase, 0.035);
        }
        c.patch_over(
            &highlight,
            (x * s) as usize,
            ((y + sel * SETTING_STEP) * s) as usize,
        );
    } else if settled && st.filter == crate::ui::Filter::Hundred {
        c.sheen(
            x * s,
            (y + 96.0) * s,
            (c.w as f32 / s - x * 2.0) * s,
            8.0 * s,
            4.0 * s,
            phase,
            0.18,
        );
    } else if settled {
        let ids = crate::ui::visible(p, pack, st.filter);
        if let Some(slot) = ids
            .iter()
            .skip(st.page * per_page(theme))
            .take(per_page(theme))
            .position(|id| p.get(*id).unlocked())
        {
            c.sheen(
                (x + (slot % cols) as f32 * (w + if theme == Theme::Xbox { 8.0 } else { 10.0 }))
                    * s,
                (y + (slot / cols) as f32 * step) * s,
                w * s,
                h * s,
                r * s,
                phase,
                0.035,
            );
        }
    }
    c.finish_patches();
    c
}

thread_local! {
    // One live window, one immutable resting surface. The slow reflection is a tiny overlay.
    static LIST_CACHE: std::cell::RefCell<Option<(u64,Canvas)>> = const { std::cell::RefCell::new(None) };
    static PREVIOUS: std::cell::RefCell<Option<Canvas>> = const {std::cell::RefCell::new(None)};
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
        let mut highlight = Canvas::new(width.ceil() as usize, (SETTING_HEIGHT * s).ceil() as usize);
        highlight.rrect(
            0.0,
            0.0,
            width,
            SETTING_HEIGHT * s,
            pal.round * s,
            Paint::Linear(pal.pick, pal.pick.a(0.025), 0.0, 0.0, width, 0.0),
        );
        highlight.rrect_line(
            0.0,
            0.0,
            width,
            SETTING_HEIGHT * s,
            pal.round * s,
            s,
            Paint::Linear(
                pal.accent.a(0.65),
                pal.accent.a(0.12),
                0.0,
                0.0,
                0.0,
                SETTING_HEIGHT * s,
            ),
        );
        highlight.rrect(s, 12.0 * s, 3.0 * s, 22.0 * s, 1.5 * s, pal.accent);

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
    let px = 13.0 * s;
    let tw = crate::text::width(label, px, 700) + 14.0 * s;
    c.rrect(x, y, tw, 24.0 * s, pal.round * s, pal.chip);
    c.rrect_line(x, y, tw, 24.0 * s, pal.round * s, 1.0 * s, pal.line);
    c.text(label, x, y, tw, 24.0 * s, px, 700, pal.text, Align::Center);
    tw
}

/// A shoulder button (LB, L1), drawn as the pill it is on the pad.
fn shoulder(c: &mut Canvas, pal: &Palette, x: f32, y: f32, label: &str, s: f32) -> f32 {
    let px = 12.0 * s;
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
    if device == Device::PlayStation {
        let k = r * 0.42;
        match button {
            input::A => {
                c.line(cx - k, cy - k, cx + k, cy + k, 2.0 * s, pal.text);
                c.line(cx - k, cy + k, cx + k, cy - k, 2.0 * s, pal.text);
            }
            _ => {
                c.circle(cx, cy, k * 1.1, pal.text);
                c.circle(cx, cy, k * 1.1 - 2.0 * s, pal.chip);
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
    } else {
        vec![
            (
                if pad {
                    vec![Press::Dpad(input::LEFT | input::RIGHT)]
                } else {
                    vec![Press::Key("PgUp"), Press::Key("PgDn")]
                },
                w.hint_pages,
            ),
            (tabs, w.hint_filter),
            (close, w.hint_close),
        ]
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
const SETTING_STEP: f32 = 45.0;
const SETTING_HEIGHT: f32 = SETTING_STEP - 3.0;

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
    let rh = SETTING_HEIGHT * s;
    let gap = (SETTING_STEP - SETTING_HEIGHT) * s;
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
            key_chord(c, pal, vx + vw - tw, ry + (rh - 24.0 * s) / 2.0, &row.value, s);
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
    for side in [-1.0, 1.0] {
        c.circle(cx + side * 0.36 * r, cy - 0.22 * r, 0.2 * r, fg);
        c.circle(cx + side * 0.36 * r, cy - 0.22 * r, 0.1 * r, bg);
    }
    c.rrect(cx - 0.36 * r, cy - 0.5 * r, 0.72 * r, 0.62 * r, 0.3 * r, fg);
    c.rrect(cx - 0.36 * r, cy - 0.5 * r, 0.72 * r, 0.2 * r, 0.0, fg);
    c.rrect(cx - 0.07 * r, cy + 0.05 * r, 0.14 * r, 0.3 * r, 0.0, fg);
    c.rrect(cx - 0.3 * r, cy + 0.32 * r, 0.6 * r, 0.14 * r, 0.04 * r, fg);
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
        Theme::Xbox => 0.5,
        Theme::PlayStation => 0.25,
        Theme::Own => 0.3,
    }
}

/// Whether the list should be drawn again next frame: while it opens and right after a change.
/// Themes with motion that keeps going can say yes for longer.
pub fn list_animating(_theme: Theme, _st: &ListState) -> bool {
    // An eight-second reflection stays subtle, but requires the runtime's frame clock.
    true
}

/// Whether the toast should be drawn again next frame; `open` is the time since it started
/// over `toast_in` (1 when it is fully in, more after).
pub fn toast_live(_theme: Theme, _open: f32) -> bool {
    true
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

/// Each row arrives in reading order, within 430 ms including the stagger.
pub fn row_motion(st: &ListState, row: usize) -> f32 {
    if st.filter == crate::ui::Filter::Settings && st.motion.from_filter == Some(st.filter) {
        return ease(st.motion.clock / 0.3);
    }

    let age = st.motion.clock.min(st.motion.clock - st.motion.changed_at);
    ease((age - row as f32 * 0.018) / 0.26)
}

pub fn fill_motion(st: &ListState) -> f32 {
    ease(st.motion.clock / 0.48)
}

pub fn finish_list(c: Canvas, st: &ListState) -> Canvas {
    let t = ease(st.motion.clock / 0.3);
    c.reveal(t, 0.0, (1.0 - t) * 10.0, 0.975 + 0.025 * t)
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
    let natural: f32 = labels
        .iter()
        .map(|(_, t)| crate::text::width(t, 15.0 * s, 600) + 30.0 * s)
        .sum::<f32>()
        + 40.0 * s;
    let ratio = (w / natural).min(1.0);
    let fs = 15.0 * s * ratio;
    let mut positions = Vec::new();
    let mut tx = x;
    for (_, t) in &labels {
        let tw = crate::text::width(t, fs, 600) + 30.0 * s * ratio;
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
        c.rrect(ix, y + 34.0 * s, iw, 3.0 * s, 1.5 * s, pal.accent);
    } else {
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
    }
    for (i, (_, text)) in labels.iter().enumerate() {
        let (tx, tw) = positions[i];
        if style != 1 && i != cur {
            c.rrect_line(tx, y, tw, 34.0 * s, 17.0 * s, 1.0 * s, pal.line);
        }
        let col = if style != 1 && i == cur {
            pal.text.mix(pal.on_accent, t)
        } else if i == cur {
            pal.text
        } else {
            pal.sub
        };
        c.text(text, tx, y, tw, 34.0 * s, fs, 600, col, Align::Center);
    }
}

/// The 100% tab: the game's completion large, with its bar, then the counters as rows.
#[allow(clippy::too_many_arguments)]
pub fn hundred_body<'a>(
    c: &mut Canvas,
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
    c.text(
        &sub,
        x + w * 0.5,
        y + 30.0 * s,
        w * 0.5,
        60.0 * s,
        14.0 * s,
        400,
        pal.sub,
        Align::Right,
    );
    let by = y + 96.0 * s;
    c.rrect(x, by, w, 8.0 * s, 4.0 * s, pal.chip);
    if let Some(p) = v.percent {
        c.rrect(
            x,
            by,
            (w * p / 100.0).clamp(8.0 * s, w),
            8.0 * s,
            4.0 * s,
            pal.accent,
        );
    }
    // All 35 goals remain visible; group cards share a common baseline.
    let top = by + 22.0 * s;
    let foot = y + h - 42.0 * s;
    let gap = 14.0 * s;
    let cw = (w - gap * 2.0) / 3.0;
    let most = (0..3u8)
        .map(|g| v.goals.iter().filter(|x| x.group == g).count())
        .max()
        .unwrap_or(1)
        .max(1);
    let rh = ((foot - top - 64.0 * s) / most as f32).min(32.0 * s);
    for group in 0..3u8 {
        let gx = x + group as f32 * (cw + gap);
        let lines: Vec<_> = v.goals.iter().filter(|g| g.group == group).collect();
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
            let ry = top + 56.0 * s + i as f32 * rh;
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
            let fs = (rh * 0.51).min(14.0 * s);
            let cwid = crate::text::width(&count, fs, 600) + 6.0 * s;
            let col = if done {
                pal.accent
            } else if g.have.is_some() {
                pal.text
            } else {
                pal.sub.a(0.78)
            };
            let cy = ry + (rh - 5.0 * s) * 0.5;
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
                rh - 5.0 * s,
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
                rh - 5.0 * s,
                fs,
                600,
                col,
                Align::Right,
            );
            if let Some(n) = g.have {
                let f = (n as f32 / g.need.max(1) as f32).min(1.0);
                c.rrect(
                    ix + 14.0 * s,
                    ry + rh - 4.0 * s,
                    iw - 14.0 * s,
                    1.5 * s,
                    0.75 * s,
                    pal.chip.a(0.3),
                );
                if f > 0.0 {
                    c.rrect(
                        ix + 14.0 * s,
                        ry + rh - 4.0 * s,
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
        pal.dim,
        Align::Center,
    );
}
