// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! What the player sees: the unlock toast and the achievements list, drawn onto a canvas.
//! Everything here is plain drawing, so it renders the same in the game and in previews.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::input::Device;
use crate::pack::Pack;
use crate::progress::Progress;
use crate::skin::{self, Palette, SettingsView};

// The mod's own look: night violet panels, gold for what is earned.
const PANEL_TOP: Rgba = Rgba::hex(0x282137);
const PANEL_BOTTOM: Rgba = Rgba::hex(0x121118);
const CARD_TOP: Rgba = Rgba::hex(0x26232f);
const CARD_BOTTOM: Rgba = Rgba::hex(0x1e1c26);
const CARD_DONE_TOP: Rgba = Rgba::hex(0x393128);
const LINE: Rgba = Rgba(1.0, 1.0, 1.0, 0.07);
const GOLD: Rgba = Rgba::hex(0xf4c25b);
const GOLD_DEEP: Rgba = Rgba::hex(0xd9822b);
const VIOLET: Rgba = Rgba::hex(0x8b5cf6);
const WHITE: Rgba = Rgba::hex(0xf5f3fa);
const GREY: Rgba = Rgba::hex(0xa6a2b5);
const DIM: Rgba = Rgba::hex(0x6d697c);
const TRACK: Rgba = Rgba::hex(0x3a3746);
const SHADOW: Rgba = Rgba(0.0, 0.0, 0.0, 0.55);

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

/// A padlock, for a hidden achievement that is still locked.
fn lock(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgba) {
    c.arc(cx, cy - s * 0.12, s * 0.3, s * 0.09, 1.0, col);
    c.rrect(
        cx - s * 0.36,
        cy - s * 0.1,
        s * 0.72,
        s * 0.52,
        s * 0.08,
        col,
    );
    c.circle(cx, cy + s * 0.12, s * 0.07, Rgba::hex(0x1e1c26));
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

fn upper(s: &str) -> String {
    s.to_uppercase()
}

/// The unlock toast.
pub fn toast(
    w: &Words,
    name: &str,
    icon: Option<&Image>,
    got: usize,
    total: usize,
    s: f32,
) -> Canvas {
    let _font = crate::text::own_font();
    let pad = 18.0 * s;
    let (bw, bh) = (540.0 * s, 96.0 * s);
    let mut c = Canvas::new(
        (bw + pad * 2.0).ceil() as usize,
        (bh + pad * 2.0).ceil() as usize,
    );
    let (x, y) = (pad, pad);
    c.shadow(x, y + 4.0 * s, bw, bh, bh / 2.0, 14.0 * s, SHADOW);
    c.rrect(
        x,
        y,
        bw,
        bh,
        bh / 2.0,
        Paint::Linear(PANEL_TOP.a(0.97), PANEL_BOTTOM.a(0.97), x, y, x, y + bh),
    );
    c.rrect_line(x, y, bw, bh, bh / 2.0, 1.2 * s, LINE);
    // icon in a gold ring
    let (icx, icy, ir) = (x + bh / 2.0, y + bh / 2.0, bh / 2.0 - 12.0 * s);
    c.circle(
        icx,
        icy,
        ir + 3.0 * s,
        gold(icx - ir, icy - ir, icx + ir, icy + ir),
    );
    match icon {
        Some(img) => {
            c.circle(icx, icy, ir, PANEL_BOTTOM);
            c.image(img, icx - ir, icy - ir, ir * 2.0, ir, false);
        }
        None => emblem(&mut c, icx, icy, ir, true),
    }
    let tx = x + bh + 4.0 * s;
    let right = 88.0 * s;
    let tw = bw - (tx - x) - right;
    c.text(
        &upper(w.unlocked_toast),
        tx,
        y + 18.0 * s,
        tw,
        24.0 * s,
        14.5 * s,
        700,
        GOLD,
        Align::Left,
    );
    c.text(
        name,
        tx,
        y + 42.0 * s,
        tw,
        36.0 * s,
        23.0 * s,
        600,
        WHITE,
        Align::Left,
    );
    if total > 0 {
        let cx = x + bw - right / 2.0 - 14.0 * s;
        let cy = y + bh / 2.0;
        let r = 27.0 * s;
        c.arc(cx, cy, r, 4.0 * s, 1.0, TRACK);
        c.arc(
            cx,
            cy,
            r,
            4.0 * s,
            got as f32 / total as f32,
            gold(cx - r, cy, cx + r, cy),
        );
        c.text(
            &format!("{got}"),
            cx - r,
            cy - 15.0 * s,
            r * 2.0,
            20.0 * s,
            15.5 * s,
            700,
            WHITE,
            Align::Center,
        );
        c.text(
            &format!("/{total}"),
            cx - r,
            cy + 1.0 * s,
            r * 2.0,
            14.0 * s,
            11.0 * s,
            600,
            GREY,
            Align::Center,
        );
    }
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

pub const PER_COLUMN: usize = 8;
pub const PER_PAGE: usize = PER_COLUMN * 2;

/// The history occupies two slots on the first page only.
pub fn history_slots(filter: Filter, got: usize) -> usize {
    if skin::has_recent(filter, got) {
        2
    } else {
        0
    }
}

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
    assert_eq!(navigate(0, 15, 54, PER_PAGE, 1, 0), (1, 0));
    assert_eq!(navigate(2, 15, 54, PER_PAGE, 0, 1), (3, 5));
    assert_eq!(navigate(1, 0, 54, PER_PAGE, -1, 0), (0, 15));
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
    accent: GOLD,
    on_accent: Rgba::hex(0x1a1720),
    pick: Rgba(0.96, 0.76, 0.36, 0.10),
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

/// A single strip above the cards, in the same order as the Unlocked tab.
fn history<'a>(
    c: &mut Canvas,
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    s: f32,
) {
    let w = i18n::words(lang);
    let (x, y, width, h) = (42.0 * s, 174.0 * s, 1050.0 * s, 74.0 * s);
    c.rrect(x, y, width, h, 14.0 * s, OWN.pick.a(0.045));
    let title = crate::text::width(w.recent, 15.0 * s, 600) + 34.0 * s;
    c.text(w.recent, x, y, title, h, 15.0 * s, 600, GOLD, Align::Center);
    let recent = visible(p, pack, Filter::Unlocked);
    let step = (width - title) / recent.len().clamp(1, 3) as f32;
    for (i, id) in recent.into_iter().take(3).enumerate() {
        let left = x + title + i as f32 * step;
        c.rrect(left, y + 17.0 * s, s, 40.0 * s, 0.0, LINE);
        let ix = left + 16.0 * s;
        if let Some(img) = icons(id) {
            c.image(img, ix, y + 15.0 * s, 44.0 * s, 10.0 * s, false);
        } else {
            emblem(c, ix + 22.0 * s, y + h * 0.5, 21.0 * s, true);
        }
        let tx = ix + 56.0 * s;
        let tw = step - 84.0 * s;
        let at = p.get(id).unlocked_at;
        let name = label(w, pack, p, id, false).0;
        let ny = if at > 1 { 14.0 } else { 25.0 };
        c.text(
            &name,
            tx,
            y + ny * s,
            tw,
            24.0 * s,
            16.0 * s,
            600,
            WHITE,
            Align::Left,
        );
        if at > 1 {
            c.text(
                &i18n::date(lang, at),
                tx,
                y + 38.0 * s,
                tw,
                22.0 * s,
                14.0 * s,
                400,
                GREY,
                Align::Left,
            );
        }
    }
}

/// The list.
pub fn list<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Canvas {
    let w = i18n::words(lang);
    let _font = crate::text::own_font();
    let pad = 22.0 * s;
    let (cw, ch, gap) = (520.0 * s, 74.0 * s, 10.0 * s);
    let head = 104.0 * s;
    let tabs = 50.0 * s;
    let foot = 56.0 * s;
    let bw = pad * 2.0 + cw * 2.0 + gap;
    let bh = head + tabs + (ch + gap) * PER_COLUMN as f32 - gap + foot + pad;
    let m = 20.0 * s; // room for the shadow
    let mut c = Canvas::new(
        (bw + m * 2.0).ceil() as usize,
        (bh + m * 2.0).ceil() as usize,
    );
    let (x0, y0) = (m, m);
    c.shadow(x0, y0 + 6.0 * s, bw, bh, 22.0 * s, 18.0 * s, SHADOW);
    c.rrect(
        x0,
        y0,
        bw,
        bh,
        22.0 * s,
        Paint::Linear(PANEL_TOP.a(0.97), PANEL_BOTTOM.a(0.97), x0, y0, x0, y0 + bh),
    );
    c.rrect_line(x0, y0, bw, bh, 22.0 * s, 1.2 * s, LINE);

    let all = pack.all_ids(p.items.keys().copied());
    let total = all.len();
    let got = p.unlocked_among(&all);
    let frac = if total > 0 {
        got as f32 / total as f32
    } else {
        0.0
    };

    // header
    let hx = x0 + pad;
    emblem(&mut c, hx + 26.0 * s, y0 + 50.0 * s, 26.0 * s, true);
    c.text(
        "Achievements",
        hx + 66.0 * s,
        y0 + 22.0 * s,
        600.0 * s,
        40.0 * s,
        31.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    let mut sub = if pack.dir.is_none() && pack.label.is_empty() {
        format!("{}  ·  {}", i18n::fill(w.n_of_m, got, total), w.no_pack)
    } else if pack.label.is_empty() {
        i18n::fill(w.n_of_m, got, total)
    } else {
        format!("{}  ·  {}", i18n::fill(w.n_of_m, got, total), pack.label)
    };
    if let Some(ms) = st.hundred.time.total {
        sub.push_str("  ·  ");
        sub.push_str(&i18n::time_words(lang).summary(ms));
    }
    c.text(
        &sub,
        hx + 66.0 * s,
        y0 + 60.0 * s,
        890.0 * s,
        26.0 * s,
        16.0 * s,
        400,
        GREY,
        Align::Left,
    );
    // completion ring
    let (rx, ry, rr) = (x0 + bw - pad - 36.0 * s, y0 + 50.0 * s, 34.0 * s);
    c.arc(rx, ry, rr, 6.0 * s, 1.0, TRACK);
    c.arc(
        rx,
        ry,
        rr,
        6.0 * s,
        frac,
        gold(rx - rr, ry - rr, rx + rr, ry + rr),
    );
    c.text(
        &format!("{}%", (frac * 100.0).floor() as u32),
        rx - rr,
        ry - 14.0 * s,
        rr * 2.0,
        28.0 * s,
        17.0 * s,
        700,
        WHITE,
        Align::Center,
    );
    // a line under the header, gold into violet
    let ly = y0 + head - 6.0 * s;
    c.rrect(
        hx,
        ly,
        bw - pad * 2.0,
        2.0 * s,
        1.0 * s,
        Paint::Linear(GOLD.a(0.8), VIOLET.a(0.0), hx, ly, hx + bw - pad * 2.0, ly),
    );

    c.mark_underlay();
    skin::tabs(
        &mut c,
        &OWN,
        lang,
        total,
        got,
        st,
        hx,
        y0 + head + 6.0 * s,
        bw - pad * 2.0,
        0,
        s,
    );

    // cards
    let ids = visible(p, pack, st.filter);
    let gy = y0 + head + tabs;
    if st.filter == Filter::Settings {
        skin::settings_motion(
            &mut c,
            &OWN,
            hx,
            gy,
            bw - pad * 2.0,
            (ch + gap) * PER_COLUMN as f32,
            st,
            s,
        );
    } else if st.filter == Filter::Hundred {
        skin::hundred_body(
            &mut c,
            crate::config::Theme::Own,
            &OWN,
            hx,
            gy,
            bw - pad * 2.0,
            (ch + gap) * PER_COLUMN as f32,
            &st.hundred,
            lang,
            icons,
            s,
        );
    } else if ids.is_empty() {
        c.text(
            w.empty,
            x0,
            gy,
            bw,
            (ch + gap) * PER_COLUMN as f32,
            20.0 * s,
            400,
            DIM,
            Align::Center,
        );
    }
    let reserved = history_slots(st.filter, got);
    let page_count = pages(ids.len() + reserved);
    let page = st.page.min(page_count - 1);
    if reserved != 0 && page == 0 {
        history(&mut c, lang, pack, p, icons, s);
    }
    for slot in 0..PER_PAGE {
        let Some(index) = (page * PER_PAGE + slot).checked_sub(reserved) else {
            continue;
        };
        let Some(&id) = ids.get(index) else { break };
        let e = p.get(id);
        let done = e.unlocked();
        let (name, desc, secret) = label(w, pack, p, id, st.reveal_hidden);
        // row by row, like reading
        let x = x0 + pad + (slot % 2) as f32 * (cw + gap);
        let y = gy + (slot / 2) as f32 * (ch + gap);
        let top = if done { CARD_DONE_TOP } else { CARD_TOP };
        c.rrect(
            x,
            y,
            cw,
            ch,
            14.0 * s,
            Paint::Linear(top, CARD_BOTTOM, x, y, x, y + ch),
        );
        c.rrect_line(
            x,
            y,
            cw,
            ch,
            14.0 * s,
            1.0 * s,
            if done { GOLD.a(0.22) } else { LINE },
        );

        let isz = 56.0 * s;
        let (ix, iy) = (x + 11.0 * s, y + (ch - isz) / 2.0);
        let (icx, icy) = (ix + isz / 2.0, iy + isz / 2.0);
        if secret {
            c.rrect(ix, iy, isz, isz, 12.0 * s, TRACK);
            lock(&mut c, icx, icy, isz * 0.62, DIM);
        } else if let Some(img) = icons(id) {
            if done {
                c.rrect(
                    ix - 2.5 * s,
                    iy - 2.5 * s,
                    isz + 5.0 * s,
                    isz + 5.0 * s,
                    14.0 * s,
                    gold(ix, iy, ix + isz, iy + isz),
                );
            }
            c.image(img, ix, iy, isz, 12.0 * s, !done);
        } else {
            emblem(&mut c, icx, icy, isz / 2.0, done);
        }
        if done {
            let (bx, by, br) = (ix + isz - 3.0 * s, iy + isz - 3.0 * s, 10.0 * s);
            c.circle(bx, by, br + 2.5 * s, CARD_BOTTOM);
            c.circle(bx, by, br, gold(bx - br, by - br, bx + br, by + br));
            check(&mut c, bx, by, br, Rgba::hex(0x1a1720));
        }

        let tx = ix + isz + 14.0 * s;
        let right = 112.0 * s;
        let has_bar = !done && e.pct > 0 && !secret;
        // without a description the name sits in the middle (or above the bar)
        let ny = if desc.is_empty() {
            y + (ch - 26.0 * s) / 2.0 - if has_bar { 6.0 * s } else { 0.0 }
        } else {
            y + 12.0 * s
        };
        c.text(
            &name,
            tx,
            ny,
            cw - (tx - x) - right,
            26.0 * s,
            18.0 * s,
            600,
            if secret { GREY } else { WHITE },
            Align::Left,
        );
        c.text(
            &desc,
            tx,
            y + 38.0 * s,
            cw - (tx - x) - 14.0 * s,
            22.0 * s,
            14.0 * s,
            400,
            if secret { DIM } else { GREY },
            Align::Left,
        );
        let rx = x + cw - right - 12.0 * s;
        if done && e.unlocked_at > 1 {
            c.text(
                &i18n::date(lang, e.unlocked_at),
                rx,
                ny,
                right,
                26.0 * s,
                13.5 * s,
                600,
                GOLD.a(0.9),
                Align::Right,
            );
        } else if has_bar {
            c.text(
                &progress_text(id, e.pct, lang),
                rx,
                ny,
                right,
                26.0 * s,
                15.0 * s,
                700,
                GREY,
                Align::Right,
            );
            let (bx, by, bwid) = (tx, y + ch - 12.0 * s, cw - (tx - x) - 16.0 * s);
            c.rrect(bx, by, bwid, 4.0 * s, 2.0 * s, TRACK);
            let fw = (bwid * e.pct as f32 / 100.0).max(4.0 * s);
            c.rrect(bx, by, fw, 4.0 * s, 2.0 * s, gold(bx, by, bx + bwid, by));
        }
    }

    // footer: keys and page
    let fy = y0 + bh - pad - 30.0 * s;
    skin::footer(&mut c, &OWN, hx, fy + 3.0 * s, st, lang, s);
    if !matches!(st.filter, Filter::Settings | Filter::Hundred) {
        c.text(
            &i18n::fill(w.page, page + 1, page_count),
            x0 + bw - pad - 240.0 * s,
            fy,
            240.0 * s,
            30.0 * s,
            14.0 * s,
            600,
            GREY,
            Align::Right,
        );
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
        assert_eq!((pages(0), pages(16), pages(17), pages(54)), (1, 1, 2, 4));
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
            let size = match theme {
                crate::config::Theme::Own => (1134, 934),
                _ => (1440, 810),
            };
            assert_eq!((frame.w, frame.h), size);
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
        assert_eq!((t.w, t.h), (576, 132));
    }
}
