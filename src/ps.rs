// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The theme in the spirit of the PlayStation 5: deep night-blue, white type, a small dark card
//! in the top right corner, one long list of rows with a cup of its tier (bronze, silver,
//! gold) on each. The tiers are the mod's own, from the gamerscore. Drawn by the mod: no logos
//! or art of the platform.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::pack::Pack;
use crate::progress::Progress;
use crate::skin::{self, Palette};
use crate::ui::{label, ListState};

const BG_TOP: Rgba = Rgba::hex(0x101521);
const TOAST: Rgba = Rgba::hex(0x232428);
const CHIP: Rgba = Rgba(1.0, 1.0, 1.0, 0.14);
const WHITE: Rgba = Rgba::hex(0xffffff);
const GREY: Rgba = Rgba::hex(0xb3b8c6);
const DIM: Rgba = Rgba::hex(0x9ca8bb);
const BRONZE: Rgba = Rgba::hex(0xd08a55);
const SILVER: Rgba = Rgba::hex(0xc5ccd8);
const GOLD: Rgba = Rgba::hex(0xf0c75e);
const PLATINUM: Rgba = Rgba::hex(0xa9d4ff);

const PAL: Palette = Palette {
    chip: CHIP,
    line: Rgba(1.0, 1.0, 1.0, 0.16),
    text: WHITE,
    sub: GREY,
    dim: DIM,
    accent: WHITE,
    on_accent: Rgba::hex(0x0b1020),
    pick: Rgba(1.0, 1.0, 1.0, 0.10),
    round: 8.0,
};

pub fn palette() -> Palette {
    PAL
}

pub const PER_PAGE: usize = 10;

/// The tier of an achievement, from its gamerscore: 40 and up gold, 20 and up silver.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Bronze,
    Silver,
    Gold,
}

pub fn tier(id: u32) -> Tier {
    match crate::xbox::score(id) {
        g if g >= 40 => Tier::Gold,
        g if g >= 20 => Tier::Silver,
        _ => Tier::Bronze,
    }
}

fn tier_colour(t: Tier) -> Rgba {
    match t {
        Tier::Bronze => BRONZE,
        Tier::Silver => SILVER,
        Tier::Gold => GOLD,
    }
}

/// A tier cup: the trophy shape in the tier's metal, shaded top to bottom.
fn cup(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba, lit: bool, bg: Rgba) {
    let col = if lit { col } else { col.mix(DIM, 0.42).a(0.86) };
    skin::trophy_paint(
        c,
        cx,
        cy,
        r,
        Paint::Linear(
            col.mix(WHITE, if lit { 0.68 } else { 0.33 }),
            col.mix(BG_TOP, 0.32),
            cx - r * 0.42,
            cy - r * 0.33,
            cx + r * 0.45,
            cy + r * 0.5,
        ),
        bg,
    );
}

pub(crate) fn recent_cup(c: &mut Canvas, id: u32, x: f32, y: f32, s: f32) {
    cup(c, x, y, 11.0 * s, tier_colour(tier(id)), true, BG_TOP);
}

/// The unlock toast: a small dark card with the icon, the tier's cup, "unlocked" and the name.
pub fn toast(w: &Words, id: u32, name: &str, icon: Option<&Image>, s: f32) -> Canvas {
    let bw = (crate::text::width(name, 21.0 * s, 500) + 165.0 * s).clamp(426.0 * s, 670.0 * s);
    let mut c = Canvas::new((bw + 24.0 * s).ceil() as usize, (108.0 * s).ceil() as usize);
    let off = 12.0 * s;
    c.shadow(
        off,
        15.0 * s,
        bw,
        84.0 * s,
        17.0 * s,
        11.0 * s,
        Rgba::hex(0x000000).a(0.54),
    );
    c.rrect(
        off,
        off,
        bw,
        84.0 * s,
        17.0 * s,
        Paint::Linear(
            Rgba::hex(0x34353a).a(0.98),
            TOAST.a(0.98),
            off,
            off,
            bw,
            80.0 * s,
        ),
    );
    if let Some(img) = icon {
        c.image(img, 24.0 * s, 24.0 * s, 60.0 * s, 5.0 * s, false);
    } else {
        cup(
            &mut c,
            54.0 * s,
            54.0 * s,
            28.0 * s,
            tier_colour(tier(id)),
            true,
            TOAST,
        );
    }
    cup(
        &mut c,
        112.0 * s,
        39.0 * s,
        13.0 * s,
        tier_colour(tier(id)),
        true,
        TOAST,
    );
    c.caption(
        name,
        136.0 * s,
        20.0 * s,
        bw - 146.0 * s,
        38.0 * s,
        21.0 * s,
        500,
        WHITE,
        Align::Left,
    );
    c.text(
        w.trophy_toast,
        101.0 * s,
        56.0 * s,
        bw - 110.0 * s,
        29.0 * s,
        17.0 * s,
        400,
        Rgba::hex(0xdadade),
        Align::Left,
    );
    c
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
    let mut c = Canvas::scene(Theme::PlayStation, s);
    let w = i18n::words(lang);
    let all = pack.all_ids(p.items.keys().copied());
    let got = p.unlocked_among(&all);
    let frac = got as f32 / all.len().max(1) as f32;
    c.text(
        w.trophies,
        60.0 * s,
        25.0 * s,
        580.0 * s,
        60.0 * s,
        42.0 * s,
        400,
        WHITE,
        Align::Left,
    );
    c.text(
        &pack.label,
        60.0 * s,
        80.0 * s,
        460.0 * s,
        26.0 * s,
        19.0 * s,
        400,
        GREY,
        Align::Left,
    );
    let mut cx = 605.0 * s;
    for level in [
        None,
        Some(Tier::Gold),
        Some(Tier::Silver),
        Some(Tier::Bronze),
    ] {
        let col = level.map_or(PLATINUM, tier_colour);
        let n = level.map_or_else(
            || usize::from(got > 0 && got == all.len()),
            |level| {
                all.iter()
                    .filter(|id| p.get(**id).unlocked() && tier(**id) == level)
                    .count()
            },
        );
        cup(&mut c, cx, 67.0 * s, 18.0 * s, col, true, BG_TOP);
        c.text(
            &n.to_string(),
            cx + 22.0 * s,
            48.0 * s,
            53.0 * s,
            38.0 * s,
            24.0 * s,
            400,
            WHITE,
            Align::Left,
        );
        cx += 89.0 * s;
    }
    c.text(
        &i18n::fill(w.n_of_m, got, all.len()),
        1030.0 * s,
        35.0 * s,
        220.0 * s,
        45.0 * s,
        22.0 * s,
        400,
        GREY,
        Align::Left,
    );
    c.text(
        &format!("{}%", (frac * 100.0).round() as u32),
        1240.0 * s,
        28.0 * s,
        138.0 * s,
        55.0 * s,
        36.0 * s,
        400,
        WHITE,
        Align::Right,
    );
    c.rrect(1030.0 * s, 90.0 * s, 350.0 * s, 5.0 * s, 2.5 * s, CHIP);
    if got > 0 {
        c.rrect(
            1030.0 * s,
            90.0 * s,
            350.0 * s * frac,
            5.0 * s,
            2.5 * s,
            WHITE,
        );
    }
    let ids = skin::body(
        &mut c,
        Theme::PlayStation,
        &PAL,
        lang,
        pack,
        p,
        icons,
        st,
        s,
    );
    let recent = skin::has_recent(st.filter, got);
    // compact rows, ten to a page
    let top = if recent { 274.0 } else { 179.0 };
    let step = (744.0 - top) / PER_PAGE as f32;
    let height = step - 4.0;
    for (slot, &id) in ids.iter().enumerate() {
        let (name, desc, secret) = label(w, pack, p, id, st.reveal_hidden);
        let e = p.get(id);
        let done = e.unlocked();
        let selected = slot == st.cursor;
        let y = (top + step * slot as f32) * s;
        let mid = y + height * 0.5 * s;
        let icon = if secret { None } else { icons(id) };
        let metal = tier_colour(tier(id));
        if slot > 0 && !selected && st.cursor + 1 != slot {
            c.rrect(76.0 * s, y - 3.0 * s, 840.0 * s, s, 0.0, WHITE.a(0.075));
        }
        if selected {
            c.rrect(60.0 * s, y, 876.0 * s, height * s, 12.0 * s, WHITE.a(0.105));
            c.rrect_line(
                60.0 * s,
                y,
                876.0 * s,
                height * s,
                12.0 * s,
                2.5 * s,
                Paint::Linear(WHITE, GREY, 60.0 * s, y, 935.0 * s, y),
            );
            c.rrect(
                976.0 * s,
                179.0 * s,
                404.0 * s,
                340.0 * s,
                16.0 * s,
                Paint::Linear(
                    Rgba::hex(0x384252).a(0.85),
                    Rgba::hex(0x1c2028).a(0.9),
                    0.0,
                    179.0 * s,
                    0.0,
                    519.0 * s,
                ),
            );
            c.rrect_line(
                976.0 * s,
                179.0 * s,
                404.0 * s,
                340.0 * s,
                16.0 * s,
                s,
                WHITE.a(0.09),
            );
            if let Some(img) = icon {
                c.image(img, 1128.0 * s, 199.0 * s, 100.0 * s, 6.0 * s, false);
            } else if secret {
                skin::lock(
                    &mut c,
                    1178.0 * s,
                    249.0 * s,
                    50.0 * s,
                    GREY,
                    BG_TOP,
                    false,
                );
            } else {
                cup(&mut c, 1178.0 * s, 249.0 * s, 40.0 * s, metal, done, BG_TOP);
            }
            c.caption(
                &name,
                1000.0 * s,
                308.0 * s,
                356.0 * s,
                48.0 * s,
                19.0 * s,
                400,
                WHITE,
                Align::Center,
            );
            c.caption(
                &desc,
                999.0 * s,
                356.0 * s,
                358.0 * s,
                74.0 * s,
                14.0 * s,
                400,
                Rgba::hex(0xe0e5ee),
                Align::Center,
            );
            c.rrect(1000.0 * s, 445.0 * s, 356.0 * s, s, 0.0, CHIP);
            cup(&mut c, 1016.0 * s, 482.0 * s, 15.0 * s, metal, done, BG_TOP);
            c.text(
                &skin::status(lang, p, id, secret),
                1050.0 * s,
                466.0 * s,
                302.0 * s,
                32.0 * s,
                16.0 * s,
                400,
                WHITE,
                Align::Right,
            );
        }
        if let Some(img) = icon {
            let size = (height - 8.0) * s;
            c.image(
                img,
                116.0 * s - size * 0.5,
                mid - size * 0.5,
                size,
                5.0 * s,
                !done,
            );
        } else if secret {
            skin::lock(&mut c, 116.0 * s, mid, 24.0 * s, GREY, BG_TOP, false);
        } else {
            cup(&mut c, 116.0 * s, mid, 18.0 * s, metal, done, BG_TOP);
        }
        c.caption(
            &name,
            150.0 * s,
            mid - 19.0 * s,
            680.0 * s,
            21.0 * s,
            16.0 * s,
            400,
            WHITE,
            Align::Left,
        );
        c.text(
            &skin::status(lang, p, id, secret),
            150.0 * s,
            mid + 1.0 * s,
            520.0 * s,
            18.0 * s,
            12.5 * s,
            400,
            GREY,
            Align::Left,
        );
        if !done && !secret && e.pct > 0 {
            c.rrect(150.0 * s, mid + height * 0.5 * s - 4.0 * s, 480.0 * s, 2.0 * s, 1.0 * s, CHIP);
            c.rrect(
                150.0 * s,
                mid + height * 0.5 * s - 4.0 * s,
                4.8 * e.pct as f32 * s,
                2.0 * s,
                1.0 * s,
                WHITE,
            );
        }
        cup(&mut c, 900.0 * s, mid, 15.0 * s, metal, done, BG_TOP);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_follow_the_gamerscore() {
        assert_eq!(
            (tier(1), tier(2), tier(13), tier(99)),
            (Tier::Bronze, Tier::Silver, Tier::Gold, Tier::Bronze)
        );
    }
}
