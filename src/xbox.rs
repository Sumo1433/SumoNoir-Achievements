// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The theme in the spirit of the Xbox console: flat graphite, green for what is earned, the
//! gamerscore, a toast that pops a circle and unfolds into a pill, pivots for tabs.
//! Drawn by the mod: no logos or art of the platform.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::pack::Pack;
use crate::progress::Progress;
use crate::skin::{self, Palette};
use crate::ui::{label, ListState};

const GREEN: Rgba = Rgba::hex(0x108313);
const GREEN_LIGHT: Rgba = Rgba::hex(0x67df51);
const PANEL: Rgba = Rgba::hex(0x1b1b1c);
const TOAST: Rgba = Rgba::hex(0x1b1b1b);
const CARD: Rgba = Rgba::hex(0x2c2c2e);
const CHIP: Rgba = Rgba::hex(0x3c3c3f);
const WHITE: Rgba = Rgba::hex(0xffffff);
const NAME: Rgba = Rgba::hex(0xe4e4e8);
const GREY: Rgba = Rgba::hex(0xa9a9b0);
const DIM: Rgba = Rgba::hex(0xa6a7aa);

const PAL: Palette = Palette {
    chip: CHIP,
    line: Rgba(1.0, 1.0, 1.0, 0.10),
    text: WHITE,
    sub: GREY,
    dim: DIM,
    accent: GREEN_LIGHT,
    on_accent: Rgba::hex(0x111111),
    pick: Rgba(0.27, 0.71, 0.29, 0.14),
    round: 4.0,
};

pub fn palette() -> Palette {
    PAL
}

pub const PER_PAGE: usize = 5;

/// Gamerscore by id (index + 1), 1000 in all.
const SCORES: [u32; 54] = [
    5, 20, 20, 20, 20, 50, 10, 25, 15, 15, 25, 25, 100, 40, 20, 40, 15, 20, 10, 10, 15, 15, 15, 30,
    20, 15, 10, 15, 30, 30, 5, 20, 20, 20, 10, 10, 10, 10, 40, 10, 20, 20, 5, 5, 5, 5, 5, 5, 5, 5,
    20, 15, 15, 15,
];

pub fn score(id: u32) -> u32 {
    SCORES
        .get((id as usize).wrapping_sub(1))
        .copied()
        .unwrap_or(0)
}

fn check(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba) {
    let t = 0.26 * r;
    c.line(cx - 0.45 * r, cy, cx - 0.12 * r, cy + 0.33 * r, t, col);
    c.line(
        cx - 0.12 * r,
        cy + 0.33 * r,
        cx + 0.48 * r,
        cy - 0.3 * r,
        t,
        col,
    );
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// A pop that overshoots a little and settles.
fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * t * t * t + 1.7 * t * t
}

/// A round badge appears at the final centre, then rides the expanding left edge.
pub(crate) fn medal_x(width: f32, s: f32, open: f32) -> f32 {
    let u = ((open - 0.3) / 0.7).clamp(0.0, 1.0);
    let unfold = 1.0 - (1.0 - u).powi(4);
    width * 0.5 - (width * 0.5 - 48.0 * s) * unfold
}

pub fn toast(w: &Words, id: u32, name: &str, icon: Option<&Image>, s: f32, open: f32) -> Canvas {
    let line = match score(id) {
        0 => name.to_string(),
        g => format!("{g} G  –  {name}"),
    };
    let width = (crate::text::width(&line, 19.0 * s, 500) + 144.0 * s)
        .clamp(440.0 * s, 730.0 * s)
        .ceil();
    let mut c = Canvas::new(width as usize, (96.0 * s).ceil() as usize);
    let cx = medal_x(width, s, open);
    let cy = 48.0 * s;
    let r = 35.0 * s * ease_back(open / 0.3);
    if r <= 0.0 {
        return c;
    }
    let rare = score(id) >= 40;
    let accent = if rare { Rgba::hex(0x057868) } else { GREEN };
    let x = cx - 40.0 * s;
    let bw = width - x * 2.0;
    if open > 0.30 {
        c.rrect(
            x,
            8.0 * s,
            bw,
            80.0 * s,
            40.0 * s,
            Paint::Linear(accent, TOAST, x, cy, x + bw * 0.44, cy),
        );
        let tx = cx + 52.0 * s;
        let tw = width - 132.0 * s;
        if open > 0.44 {
            c.opacity(ease_out((open - 0.44) / 0.32));
            c.text(
                w.unlocked_toast,
                tx,
                18.0 * s,
                tw,
                28.0 * s,
                20.0 * s,
                600,
                WHITE,
                Align::Left,
            );
            c.caption(
                &line,
                tx,
                44.0 * s,
                tw,
                38.0 * s,
                19.0 * s,
                500,
                WHITE,
                Align::Left,
            );
            c.opacity(1.0);
            if open < 1.0 {
                c.clip_rrect(x, 8.0 * s, bw, 80.0 * s, 40.0 * s);
            }
        }
    }
    c.circle(cx, cy, r, accent);
    if rare {
        skin::diamond(&mut c, cx, cy, r * 0.7, WHITE);
        skin::diamond(&mut c, cx, cy, r * 0.46, accent);
    } else {
        skin::trophy(&mut c, cx, cy, r * 0.86, WHITE, accent);
    }
    if let Some(img) = icon.filter(|_| open > 0.83) {
        c.opacity(ease_out((open - 0.83) / 0.17));
        c.image(img, cx - r, cy - r, 2.0 * r, r, false);
        c.opacity(1.0);
    }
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
    let mut c = Canvas::scene(Theme::Xbox, s);
    let w = i18n::words(lang);
    let all = pack.all_ids(p.items.keys().copied());
    let got = p.unlocked_among(&all);
    let points: u32 = all.iter().map(|id| score(*id)).sum();
    let earned: u32 = all
        .iter()
        .filter(|id| p.get(**id).unlocked())
        .map(|id| score(*id))
        .sum();
    let frac = earned as f32 / points.max(1) as f32;
    c.text(
        w.title,
        60.0 * s,
        32.0 * s,
        800.0 * s,
        66.0 * s,
        46.0 * s,
        600,
        WHITE,
        Align::Left,
    );
    c.text(
        &pack.label,
        980.0 * s,
        36.0 * s,
        400.0 * s,
        52.0 * s,
        26.0 * s,
        500,
        NAME,
        Align::Right,
    );
    let ids = skin::body(&mut c, Theme::Xbox, &PAL, lang, pack, p, icons, st, s);
    if ids.is_empty() {
        return c;
    }
    c.text(
        &format!("{earned} / {points} G"),
        60.0 * s,
        178.0 * s,
        315.0 * s,
        55.0 * s,
        35.0 * s,
        600,
        WHITE,
        Align::Left,
    );
    c.text(
        &i18n::fill(w.n_of_m, got, all.len()),
        60.0 * s,
        239.0 * s,
        210.0 * s,
        40.0 * s,
        21.0 * s,
        400,
        NAME,
        Align::Left,
    );
    c.text(
        &format!("{}%", (frac * 100.0) as u32),
        278.0 * s,
        239.0 * s,
        87.0 * s,
        40.0 * s,
        21.0 * s,
        600,
        WHITE,
        Align::Right,
    );
    c.rrect(60.0 * s, 296.0 * s, 305.0 * s, 7.0 * s, 2.0 * s, CHIP);
    if earned > 0 {
        c.rrect(
            60.0 * s,
            296.0 * s,
            305.0 * s * frac,
            7.0 * s,
            2.0 * s,
            GREEN_LIGHT,
        );
    }
    // Reserve one strip above the five rows only when there is a history.
    let recent = skin::has_recent(st.filter, got);
    let (top, step, height) = if recent {
        (276, 95, 83.0)
    } else {
        (181, 114, 102.0)
    };
    for (slot, &id) in ids.iter().enumerate() {
        let (name, desc, secret) = label(w, pack, p, id, st.reveal_hidden);
        let e = p.get(id);
        let done = e.unlocked();
        let selected = st.cursor == slot;
        let y = (top + step * slot) as f32 * s;
        let icon = if secret { None } else { icons(id) };
        let (x, bw, bh) = (410.0 * s, 970.0 * s, height * s);
        if selected {
            c.rrect_line(
                x - 5.0 * s,
                y - 5.0 * s,
                bw + 10.0 * s,
                bh + 10.0 * s,
                10.0 * s,
                3.5 * s,
                GREEN_LIGHT,
            );
            c.rrect_line(
                x - s,
                y - s,
                bw + 2.0 * s,
                bh + 2.0 * s,
                7.0 * s,
                1.5 * s,
                PANEL,
            );
            if let Some(img) = icon {
                c.image(img, 77.0 * s, 359.0 * s, 271.0 * s, 6.0 * s, false);
            } else if secret {
                skin::lock(&mut c, 212.0 * s, 507.0 * s, 120.0 * s, GREY, PANEL, false);
            } else {
                skin::trophy(&mut c, 212.0 * s, 507.0 * s, 100.0 * s, GREY, PANEL);
            }
            c.caption(
                &name,
                60.0 * s,
                640.0 * s,
                305.0 * s,
                64.0 * s,
                23.0 * s,
                600,
                WHITE,
                Align::Center,
            );
            c.text(
                &skin::status(lang, p, id, secret),
                60.0 * s,
                704.0 * s,
                305.0 * s,
                30.0 * s,
                17.0 * s,
                400,
                GREY,
                Align::Center,
            );
        }
        c.rrect(
            x,
            y,
            bw,
            bh,
            6.0 * s,
            if selected { Rgba::hex(0x3c3c3c) } else { CARD },
        );
        if let Some(img) = icon {
            c.image(
                img,
                x + 10.0 * s,
                y + 10.0 * s,
                bh - 20.0 * s,
                4.0 * s,
                !done,
            );
        } else if secret {
            skin::lock(
                &mut c,
                x + bh * 0.5,
                y + bh * 0.5,
                38.0 * s,
                GREY,
                CARD,
                false,
            );
        } else {
            skin::trophy(
                &mut c,
                x + bh * 0.5,
                y + bh * 0.5,
                (bh * 0.32).min(32.0 * s),
                NAME,
                CARD,
            );
        }
        if done {
            c.circle(x + bh - 18.0 * s, y + bh - 19.0 * s, 12.0 * s, GREEN);
            check(
                &mut c,
                x + bh - 18.0 * s,
                y + bh - 19.0 * s,
                14.0 * s,
                WHITE,
            );
        }
        let tx = x + bh + 10.0 * s;
        let title_y = y + if recent { 2.0 * s } else { 9.0 * s };
        let desc_y = y + if recent { 32.0 * s } else { 42.0 * s };
        c.caption(
            &name,
            tx,
            title_y,
            654.0 * s,
            35.0 * s,
            22.0 * s,
            600,
            WHITE,
            Align::Left,
        );
        c.caption(
            &desc,
            tx,
            desc_y,
            654.0 * s,
            44.0 * s,
            18.0 * s,
            400,
            NAME,
            Align::Left,
        );
        if !secret && e.pct > 0 && !done {
            let bar_y = y + bh - if recent { 7.0 * s } else { 12.0 * s };
            c.rrect(tx, bar_y, 640.0 * s, 4.0 * s, 2.0 * s, CHIP);
            c.rrect(
                tx,
                bar_y,
                6.4 * s * e.pct as f32,
                4.0 * s,
                2.0 * s,
                GREEN_LIGHT,
            );
        }
        if score(id) >= 40 {
            skin::diamond(
                &mut c,
                x + 853.0 * s,
                title_y + 20.0 * s,
                8.0 * s,
                GREEN_LIGHT,
            );
        }
        c.text(
            &format!("{} G", score(id)),
            x + 871.0 * s,
            title_y + 3.0 * s,
            77.0 * s,
            34.0 * s,
            20.0 * s,
            600,
            WHITE,
            Align::Right,
        );
        c.caption(
            &skin::status(lang, p, id, secret),
            x + 785.0 * s,
            desc_y + 7.0 * s,
            163.0 * s,
            36.0 * s,
            16.0 * s,
            400,
            GREY,
            Align::Right,
        );
    }
    c
}

#[cfg(test)]
mod tests {
    #[test]
    fn gamerscore_adds_up() {
        assert_eq!(super::SCORES.iter().sum::<u32>(), 1000);
        assert_eq!(
            (super::score(0), super::score(13), super::score(55)),
            (0, 100, 0)
        );
    }
}
