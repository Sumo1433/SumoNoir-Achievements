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
const AQUA: Rgba = Rgba::hex(0x62eee0);
const INK: Rgba = Rgba::hex(0x111326);
const LINE: Rgba = Rgba(0.9, 0.84, 1.0, 0.13);
const GOLD: Rgba = Rgba::hex(0xffcf7d);
const GOLD_DEEP: Rgba = PINK;
const WHITE: Rgba = Rgba::hex(0xfff9ff);
const GREY: Rgba = Rgba::hex(0xd3d4e5);
const DIM: Rgba = Rgba::hex(0xb9b2ce);
const TRACK: Rgba = Rgba::hex(0x393750);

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
    let mut c = Canvas::new((444.0 * s).ceil() as usize, (88.0 * s).ceil() as usize);
    let (x, y, bw, bh) = (8.0 * s, 8.0 * s, 428.0 * s, 72.0 * s);
    c.shadow(x, y, bw, bh, 8.0 * s, 8.0 * s, INK.a(0.55));
    c.rrect(
        x,
        y,
        bw,
        bh,
        8.0 * s,
        Paint::Linear(Rgba::hex(0x34213f), INK, x, y, x + bw, y),
    );
    c.rrect_line(
        x,
        y,
        bw,
        bh,
        8.0 * s,
        s,
        Paint::Linear(PINK.a(0.60), AQUA.a(0.60), x, y, x + bw, y),
    );
    if let Some(img) = icon {
        c.image(img, 18.0 * s, 18.0 * s, 52.0 * s, 5.0 * s, false);
    } else {
        emblem(&mut c, 44.0 * s, 44.0 * s, 24.0 * s, true);
    }
    c.text(
        w.unlocked_toast,
        83.0 * s,
        16.0 * s,
        271.0 * s,
        20.0 * s,
        14.0 * s,
        400,
        AQUA,
        Align::Left,
    );
    c.caption(
        name,
        83.0 * s,
        35.0 * s,
        271.0 * s,
        37.0 * s,
        20.0 * s,
        600,
        WHITE,
        Align::Left,
    );
    c.text(
        &format!("{got}/{total}"),
        364.0 * s,
        26.0 * s,
        56.0 * s,
        24.0 * s,
        14.0 * s,
        500,
        WHITE,
        Align::Center,
    );
    progress_bar(&mut c, 364.0 * s, 55.0 * s, 56.0 * s, 3.0 * s, got, total);
    c
}

fn progress_bar(c: &mut Canvas, x: f32, y: f32, width: f32, h: f32, got: usize, total: usize) {
    c.rrect(x, y, width, h, h / 2.0, TRACK);
    if got > 0 {
        let fill = width * got as f32 / total.max(1) as f32;
        c.rrect(
            x,
            y,
            fill,
            h,
            h / 2.0,
            Paint::Linear(PINK, AQUA, x, y, x + fill, y),
        );
    }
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

pub const COLUMNS: usize = 8;
pub const PER_PAGE: usize = COLUMNS * 4;

/// Keep the pack order except in the unlock history. Equal timestamps retain pack order.
pub fn visible(p: &Progress, pack: &Pack, filter: Filter) -> Vec<u32> {
    let mut ids: Vec<_> = pack
        .all_ids(p.items.keys().copied())
        .into_iter()
        .filter(|id| match filter {
            Filter::All => true,
            Filter::Unlocked => p.get(*id).unlocked(),
            Filter::Locked => !p.get(*id).unlocked(),
            Filter::Settings | Filter::Hundred => false,
        })
        .collect();
    if filter == Filter::Unlocked {
        ids.sort_by_key(|&id| std::cmp::Reverse(p.get(id).unlocked_at));
    }
    ids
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
    assert_eq!(navigate(0, 31, 54, PER_PAGE, 1, 0), (1, 0));
    assert_eq!(navigate(0, 31, 54, PER_PAGE, 0, 1), (1, 21));
    assert_eq!(
        navigate(1, 1, 54, PER_PAGE, -(COLUMNS as isize), 0),
        (0, 25)
    );
    assert_eq!(navigate(1, 1, 0, PER_PAGE, 0, 0), (0, 0));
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
    /// Opening, switches and the checklist's progress bar all settle within 380 ms.
    pub fn moving(&self) -> bool {
        self.clock < 0.30 || self.clock - self.changed_at < 0.38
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
    round: 5.0,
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
    // Soften the palms behind the tabs and fade the mask out before the list.
    c.fill(
        0.0,
        0.0,
        755.0 * s,
        120.0 * s,
        Paint::Linear(INK.a(0.72), INK.a(0.0), 580.0 * s, 0.0, 755.0 * s, 0.0),
        |_, y| ((120.0 * s - y) / (25.0 * s)).clamp(0.0, 1.0),
    );
    // Fade the skyline into the panel before the first row of achievements.
    c.rrect(
        0.0,
        0.0,
        1440.0 * s,
        120.0 * s,
        0.0,
        Paint::Linear(INK.a(0.27), INK.a(0.89), 0.0, 49.0 * s, 0.0, 118.0 * s),
    );
    c.rrect(
        0.0,
        120.0 * s,
        1440.0 * s,
        690.0 * s,
        0.0,
        Paint::Linear(INK.a(0.89), INK.a(0.48), 0.0, 120.0 * s, 0.0, 650.0 * s),
    );
    c.mark_underlay();

    let title_w = c.text(
        w.title,
        60.0 * s,
        14.0 * s,
        410.0 * s,
        48.0 * s,
        34.0 * s,
        600,
        WHITE,
        Align::Left,
    );
    c.text(
        &pack.label,
        80.0 * s + title_w,
        19.0 * s,
        260.0 * s,
        44.0 * s,
        16.0 * s,
        400,
        GREY,
        Align::Left,
    );
    c.text(
        &i18n::fill(w.n_of_m, got, all.len()),
        1140.0 * s,
        17.0 * s,
        162.0 * s,
        30.0 * s,
        18.0 * s,
        400,
        WHITE,
        Align::Left,
    );
    c.text(
        &format!("{}%", (frac * 100.0).round() as u32),
        1302.0 * s,
        17.0 * s,
        78.0 * s,
        30.0 * s,
        21.0 * s,
        600,
        AQUA,
        Align::Right,
    );
    progress_bar(
        &mut c,
        1140.0 * s,
        53.0 * s,
        240.0 * s,
        3.0 * s,
        got,
        all.len(),
    );
    let ids = skin::body(&mut c, Theme::Own, &OWN, lang, pack, p, icons, st, s);
    let cursor = st.cursor.min(ids.len().saturating_sub(1));
    let top = if skin::has_recent(st.filter, got) {
        216.0
    } else {
        124.0
    };
    for (slot, &id) in ids.iter().enumerate() {
        let e = p.get(id);
        let lit = e.unlocked();
        let (name, desc, secret) = label(w, pack, p, id, st.reveal_hidden);
        let selected = cursor == slot;
        let x = (60 + 166 * (slot % COLUMNS)) as f32 * s;
        let y = (top + 116.0 * (slot / COLUMNS) as f32) * s;
        let (bw, bh) = (158.0 * s, 108.0 * s);
        let cx = x + bw * 0.5;
        let radius = 6.0 * s;
        if selected {
            c.shadow(x, y, bw, bh, radius, 6.0 * s, AQUA.a(0.19));
        }
        let tint = if selected {
            0x244556
        } else if lit {
            0x44314f
        } else {
            0x292842
        };
        c.rrect(
            x,
            y,
            bw,
            bh,
            radius,
            Paint::Linear(Rgba::hex(tint).a(0.85), INK.a(0.66), x, y, x, y + bh),
        );
        c.rrect_line(
            x,
            y,
            bw,
            bh,
            radius,
            if selected { 1.5 * s } else { s },
            if selected {
                AQUA
            } else if lit {
                PINK.a(0.26)
            } else {
                LINE
            },
        );
        let size = 56.0 * s;
        let icon_y = y + 7.0 * s;
        if secret {
            skin::lock(&mut c, cx, icon_y + size * 0.5, 34.0 * s, DIM, INK, false);
        } else if let Some(img) = icons(id) {
            c.image(
                img,
                cx - size * 0.5,
                icon_y,
                size,
                5.0 * s,
                !lit && !selected,
            );
        } else {
            emblem(&mut c, cx, icon_y + size * 0.5, size * 0.41, lit);
        }
        if lit {
            check(&mut c, x + bw - 15.0 * s, y + 15.0 * s, 10.0 * s, AQUA);
        } else if !secret && e.pct > 0 {
            c.text(
                &format!("{}%", e.pct),
                x + bw - 47.0 * s,
                y + 6.0 * s,
                39.0 * s,
                18.0 * s,
                13.0 * s,
                400,
                AQUA,
                Align::Right,
            );
            c.rrect(
                x + 10.0 * s,
                y + bh - 4.0 * s,
                (bw - 20.0 * s) * e.pct as f32 / 100.0,
                2.0 * s,
                s,
                AQUA,
            );
        }
        c.caption(
            &name,
            x + 6.0 * s,
            y + 66.0 * s,
            bw - 12.0 * s,
            36.0 * s,
            15.0 * s,
            400,
            if selected || lit { WHITE } else { GREY },
            Align::Center,
        );
        if selected {
            c.rrect(
                60.0 * s,
                686.0 * s,
                1320.0 * s,
                60.0 * s,
                5.0 * s,
                INK.a(0.75),
            );
            c.rrect(60.0 * s, 692.0 * s, 2.0 * s, 48.0 * s, s, AQUA);
            c.caption(
                &name,
                76.0 * s,
                690.0 * s,
                1060.0 * s,
                23.0 * s,
                17.0 * s,
                600,
                AQUA,
                Align::Left,
            );
            c.caption(
                &desc,
                76.0 * s,
                712.0 * s,
                1060.0 * s,
                31.0 * s,
                16.0 * s,
                400,
                WHITE,
                Align::Left,
            );
            c.text(
                &skin::status(lang, p, id, secret),
                1145.0 * s,
                693.0 * s,
                219.0 * s,
                46.0 * s,
                15.0 * s,
                400,
                GREY,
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
        assert_eq!((pages(0), pages(32), pages(33), pages(54)), (1, 1, 2, 2));
    }

    #[test]
    fn newest_unlocks_come_first_even_across_pages() {
        let p = Progress::from_text(
            "1 100 30\n2 100 70\n3 100 70\n4 45 0\n5 100 10\n6 100 20\n7 100 90",
        );
        assert_eq!(visible(&p, &pack(), Filter::Unlocked), [7, 2, 3, 1, 6, 5]);
        assert_eq!(visible(&p, &pack(), Filter::All), [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(visible(&p, &pack(), Filter::Locked), [4]);
    }

    #[test]
    fn history_is_only_shown_on_all_with_unlocks() {
        assert!(!skin::has_recent(Filter::All, 0));
        assert!(skin::has_recent(Filter::All, 1));
        for filter in [
            Filter::Unlocked,
            Filter::Locked,
            Filter::Hundred,
            Filter::Settings,
        ] {
            assert!(!skin::has_recent(filter, 6));
        }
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
        assert_eq!((t.w, t.h), (444, 88));
    }
}
