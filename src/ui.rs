// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! What the player sees: the unlock toast and the achievements list, drawn onto a canvas.
//! Everything here is plain drawing, so it renders the same in the game and in previews.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::input::Device;
use crate::pack::Pack;
use crate::progress::Progress;
use crate::skin::{self, Palette, SettingsView};

const PINK: Rgba = Rgba::hex(0xff439b);
const AQUA: Rgba = Rgba::hex(0x55ffed);
const INK: Rgba = Rgba::hex(0x140e28);
const LINE: Rgba = Rgba(0.9, 0.79, 1.0, 0.21);
const GOLD: Rgba = Rgba::hex(0xffcf7d);
const GOLD_DEEP: Rgba = PINK;
const WHITE: Rgba = Rgba::hex(0xfff9ff);
const GREY: Rgba = Rgba::hex(0xddd5ed);
const DIM: Rgba = Rgba::hex(0xb9b2ce);
const TRACK: Rgba = Rgba::hex(0x453763);

fn gold(x0: f32, y0: f32, x1: f32, y1: f32) -> Paint {
    Paint::Linear(GOLD, GOLD_DEEP, x0, y0, x1, y1)
}

/// The mod's emblem: a gold medal with a star. Also stands in for an achievement without an icon.
pub fn emblem(c: &mut Canvas, cx: f32, cy: f32, r: f32, lit: bool) {
    let (ring, star) = if lit {
        (
            gold(cx - r, cy - r, cx + r, cy + r),
            gold(cx, cy - r, cx, cy + r),
        )
    } else {
        (TRACK.into(), DIM.into())
    };
    c.circle(cx, cy, r, ring);
    c.circle(
        cx,
        cy,
        r * 0.82,
        Paint::Linear(
            Rgba::hex(0x2c2838),
            Rgba::hex(0x17151e),
            cx,
            cy - r,
            cx,
            cy + r,
        ),
    );
    star_shape(c, cx, cy + r * 0.03, r * 0.5, star);
}

fn star_shape(c: &mut Canvas, cx: f32, cy: f32, r: f32, paint: Paint) {
    let pts: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            (cx + rr * a.sin(), cy - rr * a.cos())
        })
        .collect();
    polygon(c, &pts, paint);
}

/// A filled polygon, 4x4 supersampled.
fn polygon(c: &mut Canvas, pts: &[(f32, f32)], paint: Paint) {
    let inside = |x: f32, y: f32| {
        let mut odd = false;
        let mut j = pts.len() - 1;
        for i in 0..pts.len() {
            let (xi, yi) = pts[i];
            let (xj, yj) = pts[j];
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                odd = !odd;
            }
            j = i;
        }
        odd
    };
    let x0 = pts.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let x1 = pts.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let y0 = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let y1 = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    c.fill(x0, y0, x1, y1, paint, |px, py| {
        let mut n = 0;
        for sy in 0..4 {
            for sx in 0..4 {
                if inside(
                    px - 0.5 + (sx as f32 + 0.5) / 4.0,
                    py - 0.5 + (sy as f32 + 0.5) / 4.0,
                ) {
                    n += 1;
                }
            }
        }
        n as f32 / 16.0
    });
}

fn check(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba) {
    let t = r * 0.26;
    c.line(
        cx - r * 0.42,
        cy + r * 0.02,
        cx - r * 0.1,
        cy + r * 0.34,
        t,
        col,
    );
    c.line(
        cx - r * 0.1,
        cy + r * 0.34,
        cx + r * 0.45,
        cy - r * 0.3,
        t,
        col,
    );
}

pub fn toast(
    w: &Words,
    name: &str,
    icon: Option<&Image>,
    got: usize,
    total: usize,
    s: f32,
) -> Canvas {
    let mut c = Canvas::new((576.0 * s).ceil() as usize, (132.0 * s).ceil() as usize);
    let (x, y, bw, bh) = (18.0 * s, 18.0 * s, 540.0 * s, 96.0 * s);
    let edge = Paint::Linear(PINK, AQUA, x, y, x + bw, y);
    c.shadow(x, y, bw, bh, 16.0 * s, 17.0 * s, PINK.a(0.8));
    c.rrect(
        x,
        y,
        bw,
        bh,
        16.0 * s,
        Paint::Linear(Rgba::hex(0x7b1f76), INK, x, y, x + 320.0 * s, y + bh),
    );
    c.rrect_line(x, y, bw, bh, 16.0 * s, 2.5 * s, edge);
    c.rrect(
        28.0 * s,
        28.0 * s,
        76.0 * s,
        76.0 * s,
        12.0 * s,
        gold(x, y, x + 90.0 * s, y + bh),
    );
    if let Some(img) = icon {
        c.image(img, 30.0 * s, 30.0 * s, 72.0 * s, 10.0 * s, false);
    } else {
        emblem(&mut c, 66.0 * s, 66.0 * s, 36.0 * s, true);
    }
    c.neon(
        &w.unlocked_toast.to_uppercase(),
        121.0 * s,
        32.0 * s,
        330.0 * s,
        22.0 * s,
        s * 0.55,
    );
    c.caption(
        name,
        122.0 * s,
        55.0 * s,
        340.0 * s,
        50.0 * s,
        26.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    c.arc(508.0 * s, 66.0 * s, 31.0 * s, 4.0 * s, 1.0, TRACK);
    c.arc(
        508.0 * s,
        66.0 * s,
        31.0 * s,
        4.0 * s,
        got as f32 / total.max(1) as f32,
        AQUA,
    );
    c.text(
        &format!("{got}/{total}"),
        479.0 * s,
        46.0 * s,
        58.0 * s,
        40.0 * s,
        15.0 * s,
        700,
        AQUA,
        Align::Center,
    );
    c
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    All,
    Unlocked,
    Locked,
    Hundred,
    Settings,
}

impl Filter {
    pub fn prev(self) -> Filter {
        self.next().next().next().next()
    }
    pub fn next(self) -> Filter {
        match self {
            Filter::All => Filter::Unlocked,
            Filter::Unlocked => Filter::Locked,
            Filter::Locked => Filter::Hundred,
            Filter::Hundred => Filter::Settings,
            Filter::Settings => Filter::All,
        }
    }
}

pub const COLUMNS: usize = 6;
pub const PER_PAGE: usize = COLUMNS * 3;

/// The ids the list shows under `filter`: unlocked first by unlock time is not what a
/// checklist wants, so the pack's order is kept.
pub fn visible(p: &Progress, pack: &Pack, filter: Filter) -> Vec<u32> {
    pack.all_ids(p.items.keys().copied())
        .into_iter()
        .filter(|id| match filter {
            Filter::All => true,
            Filter::Unlocked => p.get(*id).unlocked(),
            Filter::Locked => !p.get(*id).unlocked(),
            Filter::Settings | Filter::Hundred => false,
        })
        .collect()
}

pub fn pages(count: usize) -> usize {
    count.div_ceil(PER_PAGE).max(1)
}

pub fn navigate(
    page: usize,
    cursor: usize,
    count: usize,
    per: usize,
    delta: isize,
    pages: isize,
) -> (usize, usize) {
    let last = count.saturating_sub(1);
    let index = if pages != 0 {
        (page.saturating_add_signed(pages).min(last / per) * per + cursor).min(last)
    } else {
        (page * per + cursor).saturating_add_signed(delta).min(last)
    };
    (index / per, index % per)
}

#[test]
fn navigation_handles_partial_pages_and_live_filters() {
    assert_eq!(navigate(0, 17, 20, 18, 1, 0), (1, 0));
    assert_eq!(navigate(0, 16, 20, 18, 0, 1), (1, 1));
    assert_eq!(navigate(1, 1, 20, 18, -6, 0), (0, 13));
    assert_eq!(navigate(1, 1, 0, 18, 0, 0), (0, 0));
}

pub struct ListState {
    pub filter: Filter,
    pub page: usize,
    /// Index on the current page.
    pub cursor: usize,
    pub reveal_hidden: bool,
    /// Name of the key that closes the list, for the hint.
    pub key: String,
    /// What was pressed last: the footer shows its buttons.
    pub device: Device,
    pub settings: SettingsView,
    pub hundred: HundredView,
    pub motion: Motion,
}

/// Time, for themes that move: the list is drawn again every frame while `skin::list_animating`
/// says so.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// Seconds since the list opened.
    pub clock: f32,
    /// `clock` when the tab, the page or the chosen setting last changed.
    pub changed_at: f32,
    /// What was shown before that change.
    pub from_filter: Option<Filter>,
    pub from_page: usize,
    pub from_sel: usize,
}

impl Motion {
    /// Whether the list is still opening or changing (every theme's moves end within 0.48 s).
    pub fn moving(&self) -> bool {
        self.clock < 0.48 || self.clock - self.changed_at < 0.39
    }
}

/// The 100% tab: the game's own completion from its newest save, and its checklist with what
/// the achievements tell about each line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HundredView {
    pub time: crate::stats::PlayTime,
    /// Completion in percent: the running game's own total (`live`), else the newest save's
    /// share as the game's save menu shows it.
    pub percent: Option<f32>,
    /// `percent` comes from the running game, not a save.
    pub live: bool,
    /// The save it comes from (the game's own title for it) and when it was written.
    pub save: String,
    pub when: String,
    pub goals: Vec<Goal>,
}

/// A line of the game's 100% checklist.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Goal {
    /// The achievement the count comes from (its icon), 0 when none.
    pub id: u32,
    /// 0 Story & Tasks, 1 Exploration & Activities, 2 Discovery (`saves::group_name`).
    pub group: u8,
    pub name: String,
    /// What the achievements tell, `None` when the mod cannot read it.
    pub have: Option<u32>,
    pub need: u32,
    /// `have` is only a lower bound: the achievement it comes from stops counting earlier.
    pub at_least: bool,
    /// Counted in dollars.
    pub money: bool,
    /// Its share of the game's 100%, in percent.
    pub weight: u8,
}

/// How far a locked achievement is: "41 / 100" when it counts something, else "41%".
pub fn progress_text(id: u32, pct: u8, lang: Lang) -> String {
    crate::saves::count_text(id, pct, lang).unwrap_or_else(|| format!("{pct}%"))
}

/// The name and description shown for `id`, keeping hidden ones secret while locked.
pub fn label(
    w: &Words,
    pack: &Pack,
    p: &Progress,
    id: u32,
    reveal: bool,
) -> (String, String, bool) {
    let secret = pack.is_hidden(id) && !p.get(id).unlocked() && !reveal;
    if secret {
        return (w.hidden_name.into(), w.hidden_desc.into(), true);
    }
    let name = pack
        .name(id)
        .map(str::to_string)
        .unwrap_or_else(|| i18n::fill(w.numbered, id, ""));
    (name, pack.description(id).unwrap_or("").to_string(), false)
}

const OWN: Palette = Palette {
    chip: TRACK,
    line: LINE,
    text: WHITE,
    sub: GREY,
    dim: DIM,
    accent: AQUA,
    on_accent: Rgba::hex(0x1a1720),
    pick: Rgba(0.2, 0.85, 1.0, 0.16),
    round: 8.0,
};

/// The tabs: each filter with its count, then the settings.
pub fn tabs_of(lang: Lang, total: usize, got: usize) -> [(Filter, &'static str, Option<usize>); 5] {
    let w = i18n::words(lang);
    [
        (Filter::All, w.all, Some(total)),
        (Filter::Unlocked, w.unlocked, Some(got)),
        (Filter::Locked, w.locked, Some(total - got)),
        (Filter::Hundred, "100%", None),
        (Filter::Settings, i18n::settings_words(lang).settings, None),
    ]
}

pub fn palette() -> Palette {
    OWN
}

pub fn list<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Canvas {
    use crate::config::Theme;
    let mut c = Canvas::scene(Theme::Own, s);
    let w = i18n::words(lang);
    let all = pack.all_ids(p.items.keys().copied());
    let got = p.unlocked_among(&all);
    let frac = got as f32 / all.len().max(1) as f32;
    c.neon(
        &w.title.to_uppercase(),
        54.0 * s,
        25.0 * s,
        530.0 * s,
        71.0 * s,
        s,
    );
    c.text(
        &pack.label,
        1100.0 * s,
        20.0 * s,
        280.0 * s,
        26.0 * s,
        19.0 * s,
        700,
        PINK,
        Align::Right,
    );
    c.text(
        &i18n::fill(w.n_of_m, got, all.len()),
        1070.0 * s,
        46.0 * s,
        205.0 * s,
        45.0 * s,
        25.0 * s,
        700,
        WHITE,
        Align::Right,
    );
    c.text(
        &format!("{}%", (frac * 100.0).round() as u32),
        1282.0 * s,
        42.0 * s,
        98.0 * s,
        50.0 * s,
        33.0 * s,
        700,
        AQUA,
        Align::Right,
    );
    c.rrect(1100.0 * s, 95.0 * s, 280.0 * s, 6.0 * s, 3.0 * s, TRACK);
    if got > 0 {
        c.rrect(
            1100.0 * s,
            95.0 * s,
            280.0 * s * frac,
            6.0 * s,
            3.0 * s,
            Paint::Linear(
                PINK,
                AQUA,
                1100.0 * s,
                0.0,
                (1100.0 + 280.0 * frac) * s,
                0.0,
            ),
        );
    }
    let ids = skin::body(&mut c, Theme::Own, &OWN, lang, pack, p, icons, st, s);
    for (slot, &id) in ids.iter().enumerate() {
        let e = p.get(id);
        let lit = e.unlocked();
        let (name, desc, secret) = label(w, pack, p, id, st.reveal_hidden);
        let selected = st.cursor == slot;
        let grow = if selected { 4.5 * s } else { 0.0 };
        let x = (60 + 222 * (slot % COLUMNS)) as f32 * s - grow;
        let y = (181 + 158 * (slot / COLUMNS)) as f32 * s - grow;
        let bw = 210.0 * s + 2.0 * grow;
        let bh = 145.0 * s + 2.0 * grow;
        let cx = x + bw * 0.5;
        let radius = 14.0 * s;
        if selected {
            c.shadow(x, y, bw, bh, radius, 11.0 * s, PINK.a(0.95));
        }
        let tint = if selected {
            0x963472
        } else if lit {
            0x67387f
        } else {
            0x46365f
        };
        c.rrect(
            x,
            y,
            bw,
            bh,
            radius,
            Paint::Linear(Rgba::hex(tint).a(0.78), INK.a(0.64), x, y, x, y + bh),
        );
        if lit {
            c.rrect(
                x + radius,
                y + s,
                bw - 2.0 * radius,
                1.5 * s,
                0.0,
                WHITE.a(0.20),
            );
        }
        let edge = if selected {
            Paint::Linear(PINK, AQUA, x, y, x + bw, y + bh)
        } else if lit {
            gold(x, y, x + bw, y + bh)
        } else {
            LINE.into()
        };
        c.rrect_line(
            x,
            y,
            bw,
            bh,
            radius,
            if selected { 3.0 * s } else { s },
            edge,
        );
        let size = 86.0 * s + grow * 2.0;
        let top = y + 9.0 * s;
        if secret {
            skin::lock(&mut c, cx, top + size * 0.5, 46.0 * s, DIM, INK, false);
        } else if let Some(img) = icons(id) {
            c.image(img, cx - size * 0.5, top, size, 11.0 * s, !lit && !selected);
        } else {
            emblem(&mut c, cx, top + size * 0.5, size * 0.43, lit);
        }
        if lit {
            c.circle(x + bw - 20.0 * s, y + 20.0 * s, 10.5 * s, AQUA);
            check(&mut c, x + bw - 20.0 * s, y + 20.0 * s, 11.0 * s, INK);
        } else if !secret && e.pct > 0 {
            c.text(
                &format!("{}%", e.pct),
                x + bw - 52.0 * s,
                y + 9.0 * s,
                44.0 * s,
                24.0 * s,
                15.0 * s,
                700,
                AQUA,
                Align::Center,
            );
            c.rrect(
                x + 14.0 * s,
                y + bh - 6.0 * s,
                (bw - 28.0 * s) * e.pct as f32 / 100.0,
                3.0 * s,
                s,
                AQUA,
            );
        }
        c.caption(
            &name,
            x + 8.0 * s,
            y + bh - 48.0 * s,
            bw - 16.0 * s,
            43.0 * s,
            18.0 * s,
            700,
            if selected || lit { WHITE } else { GREY },
            Align::Center,
        );
        if selected {
            c.rrect(
                60.0 * s,
                663.0 * s,
                1320.0 * s,
                78.0 * s,
                12.0 * s,
                INK.a(0.78),
            );
            c.rrect_line(
                60.0 * s,
                663.0 * s,
                1320.0 * s,
                78.0 * s,
                12.0 * s,
                s,
                Paint::Linear(AQUA.a(0.45), PINK.a(0.18), 60.0 * s, 0.0, 1380.0 * s, 0.0),
            );
            c.rrect(60.0 * s, 671.0 * s, 5.0 * s, 62.0 * s, 2.5 * s, AQUA);
            c.caption(
                &name,
                84.0 * s,
                669.0 * s,
                1030.0 * s,
                29.0 * s,
                22.0 * s,
                700,
                AQUA,
                Align::Left,
            );
            c.caption(
                &desc,
                84.0 * s,
                697.0 * s,
                1040.0 * s,
                40.0 * s,
                18.0 * s,
                400,
                WHITE,
                Align::Left,
            );
            c.text(
                &skin::status(lang, p, id, secret),
                1130.0 * s,
                681.0 * s,
                225.0 * s,
                42.0 * s,
                18.0 * s,
                600,
                WHITE,
                Align::Right,
            );
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use std::collections::{BTreeMap, BTreeSet};

    fn pack() -> Pack {
        let mut names = BTreeMap::new();
        names.insert(1, ("One".to_string(), "first".to_string()));
        names.insert(2, ("Two".to_string(), "second".to_string()));
        Pack {
            dir: None,
            ids: vec![1, 2, 3],
            hidden: BTreeSet::from([2]),
            names,
            label: String::new(),
        }
    }

    #[test]
    fn hidden_stay_secret_until_unlocked() {
        let w = i18n::words(Lang::Ru);
        let mut p = Progress::new();
        let (n, d, secret) = label(w, &pack(), &p, 2, false);
        assert!(secret && n == w.hidden_name && d == w.hidden_desc);
        assert_eq!(label(w, &pack(), &p, 2, true).0, "Two");
        p.apply(2, 100, 5);
        assert_eq!(label(w, &pack(), &p, 2, false).0, "Two");
        assert_eq!(label(w, &pack(), &p, 3, false).0, "Достижение 3");
    }

    #[test]
    fn filters_and_pages() {
        let mut p = Progress::new();
        p.apply(1, 100, 1);
        p.apply(9, 40, 1); // the pack does not know 9: shown after its own
        assert_eq!(visible(&p, &pack(), Filter::All), vec![1, 2, 3, 9]);
        assert_eq!(visible(&p, &pack(), Filter::Unlocked), vec![1]);
        assert_eq!(visible(&p, &pack(), Filter::Locked), vec![2, 3, 9]);
        assert_eq!(
            (
                Filter::Locked.next(),
                Filter::Settings.next(),
                Filter::All.prev()
            ),
            (Filter::Hundred, Filter::All, Filter::Settings)
        );
        assert!(visible(&p, &pack(), Filter::Settings).is_empty());
        assert_eq!((pages(0), pages(18), pages(19), pages(54)), (1, 1, 2, 3));
    }

    #[test]
    fn motion_stops_after_a_last_frame_even_if_time_skips() {
        let lang = Lang::En;
        let p = Progress::new();
        let pack = pack();
        for theme in crate::config::Theme::ALL {
            let mut st = ListState {
                filter: Filter::All,
                page: 0,
                cursor: 0,
                reveal_hidden: false,
                key: "F11".into(),
                device: Device::Keys,
                settings: Default::default(),
                hundred: Default::default(),
                motion: Default::default(),
            };
            let draw = |st: &ListState| skin::list(theme, lang, &pack, &p, &|_| None, st, 1.0);
            assert!(skin::list_animating(theme, &st));
            let frame = draw(&st);
            assert_eq!((frame.w, frame.h), (1440, 810));
            st.motion.clock = 2.0;
            assert!(skin::list_animating(theme, &st));
            draw(&st);
            assert!(!skin::list_animating(theme, &st));
            st.motion.changed_at = 1.98;
            assert!(skin::list_animating(theme, &st));
            let toast = |open, hidden| {
                skin::toast(
                    theme,
                    lang,
                    skin::Unlock { id: 1, hidden },
                    "Name",
                    None,
                    1,
                    54,
                    1.0,
                    open,
                )
            };
            toast(0.1, false);
            assert!(skin::toast_live(theme, 5.0));
            let held = toast(5.0, false).bgra();
            assert!(!skin::toast_live(theme, 5.0));
            assert_eq!(held, toast(8.0, false).bgra());
            assert_ne!(held, toast(8.0, true).bgra());
        }
    }

    #[test]
    fn draws_without_a_pack_or_icons() {
        let p = Progress::new();
        let st = ListState {
            filter: Filter::All,
            page: 3,
            cursor: 0,
            reveal_hidden: false,
            key: "F11".into(),
            device: Device::Keys,
            settings: SettingsView::default(),
            hundred: Default::default(),
            motion: Default::default(),
        };
        let c = list(Lang::En, &Pack::default(), &p, &|_| None, &st, 0.6);
        assert!(c.w > 600 && c.h > 400);
        let t = toast(i18n::words(Lang::En), "Name", None, 0, 0, 1.0);
        assert!(t.w > 500);
    }
}
