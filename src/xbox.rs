// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The theme in the spirit of the Xbox console: flat graphite, green for what is earned, the
//! gamerscore, a toast that pops a circle and unfolds into a pill, pivots for tabs.
//! Drawn by the mod: no logos or art of the platform.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::pack::Pack;
use crate::progress::Progress;
use crate::skin::{self, Palette};
use crate::ui::{label, visible, Filter, ListState};

const GREEN: Rgba = Rgba::hex(0x107c10);
const GREEN_LIGHT: Rgba = Rgba::hex(0x70d65b);
const PANEL: Rgba = Rgba::hex(0x1b1b1c);
const TOAST: Rgba = Rgba::hex(0x252526);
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

pub const PER_COLUMN: usize = 8;
pub const PER_PAGE: usize = PER_COLUMN * 2;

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

fn medal(c: &mut Canvas, cx: f32, cy: f32, r: f32) {
    c.circle(cx, cy, r, GREEN);
    skin::trophy(c, cx, cy, r, WHITE, GREEN);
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
    let unfold = 1.0 - (1.0 - ((open - 0.18) / 0.82).clamp(0.0, 1.0)).powi(5);
    width * 0.5 - (width * 0.5 - 48.0 * s) * unfold
}

pub fn toast(w: &Words, id: u32, name: &str, icon: Option<&Image>, s: f32, open: f32) -> Canvas {
    let line = match score(id) {
        0 => name.to_string(),
        g => format!("{g} G  ·  {name}"),
    };
    let width = (crate::text::width(&line, 19.0 * s, 700).max(crate::text::width(
        w.unlocked_toast,
        16.0 * s,
        400,
    )) + 134.0 * s)
        .clamp(400.0 * s, 700.0 * s)
        .ceil();
    let mut c = Canvas::new(width as usize, (96.0 * s).ceil() as usize);
    let cx = medal_x(width, s, open);
    let cy = 48.0 * s;
    let r = 33.0 * s * ease_back(open / 0.24);
    if r <= 0.0 {
        return c;
    }
    let accent = if score(id) >= 40 {
        Rgba::hex(0x007568)
    } else {
        GREEN
    };
    if open > 0.18 {
        let x = cx - 40.0 * s;
        let bw = width - 2.0 * x;
        let h = 80.0 * s;
        let y = 8.0 * s;
        c.rrect(
            x,
            y,
            bw,
            h,
            h / 2.0,
            Paint::Linear(Rgba::hex(0x303332), TOAST, x, y, x, y + h),
        );
        c.rrect_line(x, y, bw, h, h / 2.0, s, WHITE.a(0.13));
        let tx = cx + 47.0 * s;
        let tw = width - 132.0 * s;
        // Fade the label in once both lines fit, including long translated names.
        let need = crate::text::width(&line, 19.0 * s, 700)
            .max(crate::text::width(w.unlocked_toast, 16.0 * s, 400))
            .min(tw);
        let room = (x + bw - tx - need - 14.0 * s) / (14.0 * s);
        c.opacity(ease_out((open - 0.26) / 0.46) * room.clamp(0.0, 1.0));
        c.text(
            w.unlocked_toast,
            tx,
            19.0 * s,
            tw,
            26.0 * s,
            16.0 * s,
            400,
            Rgba::hex(0xd7ddd9),
            Align::Left,
        );
        c.text(
            &line,
            tx,
            44.0 * s,
            tw,
            30.0 * s,
            19.0 * s,
            700,
            WHITE,
            Align::Left,
        );
        c.opacity(1.0);
        if open < 1.0 {
            c.clip_rrect(x, y, bw, h, h / 2.0);
        }
    }
    c.circle(cx, cy, r + 2.0 * s, accent);
    c.arc(cx, cy, r + 2.0 * s, 1.3 * s, 1.0, WHITE.a(0.23));
    if score(id) >= 40 {
        skin::diamond(&mut c, cx, cy, r * 0.65, WHITE);
    } else {
        skin::trophy(&mut c, cx, cy, r * 0.84, WHITE, accent);
    }
    if let Some(img) = icon.filter(|_| open > 0.56) {
        c.opacity(ease_out((open - 0.56) / 0.29));
        c.image(img, cx - r, cy - r, r * 2.0, r, false);
        c.opacity(1.0);
    }
    c
}

/// The list: trophy, title, gamerscore and a green bar, pivots, two columns of tiles; or the
/// settings.
pub fn list<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Canvas {
    let w = i18n::words(lang);
    let pad = 26.0 * s;
    let (cw, ch, gap) = (540.0 * s, 74.0 * s, 8.0 * s);
    let head = 104.0 * s;
    let tabs = 54.0 * s;
    let foot = 58.0 * s;
    let bw = pad * 2.0 + cw * 2.0 + gap;
    let body = (ch + gap) * PER_COLUMN as f32 - gap;
    let bh = head + tabs + body + foot + pad;
    let mut c = Canvas::new(bw.ceil() as usize, bh.ceil() as usize);
    c.rrect(
        0.0,
        0.0,
        bw,
        bh,
        8.0 * s,
        Paint::Linear(
            Rgba::hex(0x202222).a(0.98),
            PANEL.a(0.98),
            0.0,
            0.0,
            0.0,
            bh,
        ),
    );

    c.rrect_line(
        0.5 * s,
        0.5 * s,
        bw - s,
        bh - s,
        8.0 * s,
        1.0 * s,
        Paint::Linear(WHITE.a(0.16), WHITE.a(0.025), 0.0, 0.0, 0.0, bh),
    );

    let all = pack.all_ids(p.items.keys().copied());
    let total = all.len();
    let got = p.unlocked_among(&all);
    let max_g: u32 = all.iter().map(|&id| score(id)).sum();
    let got_g: u32 = all
        .iter()
        .filter(|&&id| p.get(id).unlocked())
        .map(|&id| score(id))
        .sum();

    // header: trophy, title, counts; the gamerscore on the right
    medal(&mut c, pad + 24.0 * s, 44.0 * s, 24.0 * s);
    c.text(
        w.title,
        pad + 62.0 * s,
        16.0 * s,
        560.0 * s,
        40.0 * s,
        28.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    c.text(
        &i18n::fill(w.n_of_m, got, total),
        pad + 62.0 * s,
        52.0 * s,
        560.0 * s,
        24.0 * s,
        15.0 * s,
        400,
        GREY,
        Align::Left,
    );
    if max_g > 0 {
        let g = format!("{got_g} / {max_g} G");
        c.text(
            &g,
            bw - pad - 400.0 * s,
            20.0 * s,
            400.0 * s,
            40.0 * s,
            26.0 * s,
            700,
            WHITE,
            Align::Right,
        );
    }
    let pct = (got_g * 100).checked_div(max_g).map_or_else(
        || (got * 100).checked_div(total).unwrap_or(0),
        |p| p as usize,
    );
    c.text(
        &format!("{pct}%"),
        bw - pad - 400.0 * s,
        54.0 * s,
        400.0 * s,
        22.0 * s,
        15.0 * s,
        600,
        GREY,
        Align::Right,
    );
    let lw = bw - pad * 2.0;
    let ly = 86.0 * s;
    c.rrect(pad, ly, lw, 4.0 * s, 2.0 * s, CHIP);
    let frac = if max_g > 0 {
        got_g as f32 / max_g as f32
    } else if total > 0 {
        got as f32 / total as f32
    } else {
        0.0
    };
    if frac > 0.0 {
        c.rrect(
            pad,
            ly,
            (lw * frac * skin::fill_motion(st)).max(4.0 * s),
            4.0 * s,
            2.0 * s,
            GREEN_LIGHT,
        );
    }

    c.mark_underlay();
    skin::tabs(
        &mut c,
        &PAL,
        lang,
        total,
        got,
        st,
        pad,
        head + 4.0 * s,
        lw,
        1,
        s,
    );

    let ids = visible(p, pack, st.filter);
    let gy = head + tabs;
    let page = st.page.min(ids.len().div_ceil(PER_PAGE).max(1) - 1);
    if st.filter == Filter::Settings {
        skin::settings_motion(&mut c, &PAL, pad, gy, lw, body, st, s);
    } else if st.filter == Filter::Hundred {
        skin::hundred_body(&mut c, &PAL, pad, gy, lw, body, &st.hundred, lang, icons, s);
    } else if ids.is_empty() {
        c.text(
            w.empty,
            0.0,
            gy,
            bw,
            body,
            20.0 * s,
            400,
            GREY,
            Align::Center,
        );
    }
    for (slot, &id) in ids.iter().skip(page * PER_PAGE).take(PER_PAGE).enumerate() {
        let e = p.get(id);
        let done = e.unlocked();
        let (name, desc, secret) = label(w, pack, p, id, st.reveal_hidden);
        let x = pad + (slot % 2) as f32 * (cw + gap);
        let arrive = skin::row_motion(st, slot / 2);
        let y = gy + (slot / 2) as f32 * (ch + gap) + (1.0 - arrive) * 12.0 * s;
        c.opacity(arrive);
        c.rrect(x, y + 2.0 * s, cw, ch, 4.0 * s, Rgba(0.0, 0.0, 0.0, 0.18));
        c.rrect(
            x,
            y,
            cw,
            ch,
            4.0 * s,
            Paint::Linear(
                if done { Rgba::hex(0x293a30) } else { CARD },
                Rgba::hex(0x252628),
                x,
                y,
                x,
                y + ch,
            ),
        );
        c.rrect_line(
            x,
            y,
            cw,
            ch,
            4.0 * s,
            1.0 * s,
            Paint::Linear(WHITE.a(0.10), WHITE.a(0.02), x, y, x, y + ch),
        );
        if done {
            c.rrect(x, y + 6.0 * s, 3.0 * s, ch - 12.0 * s, 1.5 * s, GREEN_LIGHT);
        }
        let sz = 58.0 * s;
        let (ix, iy) = (x + 8.0 * s, y + (ch - sz) / 2.0);
        let (icx, icy) = (ix + sz / 2.0, iy + sz / 2.0);
        match icons(id).filter(|_| !secret) {
            Some(img) => c.image(img, ix, iy, sz, 2.0 * s, !done),
            None if secret => {
                c.rrect(ix, iy, sz, sz, 3.0 * s, CHIP);
                skin::lock(&mut c, icx, icy, 28.0 * s, GREY, CHIP, false);
            }
            None => {
                c.rrect(ix, iy, sz, sz, 2.0 * s, if done { GREEN } else { CHIP });
                skin::trophy(
                    &mut c,
                    icx,
                    icy,
                    sz * 0.42,
                    if done { WHITE } else { DIM },
                    if done { GREEN } else { CHIP },
                );
            }
        }
        if done {
            let (bx, by, br) = (ix + sz - 3.0 * s, iy + sz - 3.0 * s, 9.0 * s);
            c.circle(bx, by, br + 2.0 * s, CARD);
            c.circle(bx, by, br, GREEN);
            check(&mut c, bx, by, br, WHITE);
        }
        let tx = ix + sz + 14.0 * s;
        let right = 76.0 * s;
        c.text(
            &name,
            tx,
            y + 9.0 * s,
            cw - (tx - x) - right,
            26.0 * s,
            17.0 * s,
            700,
            if done { WHITE } else { NAME },
            Align::Left,
        );
        c.text(
            &desc,
            tx,
            y + 35.0 * s,
            cw - (tx - x)
                - if done || (e.pct > 0 && !secret) {
                    136.0 * s
                } else {
                    16.0 * s
                },
            20.0 * s,
            13.5 * s,
            400,
            GREY,
            Align::Left,
        );
        let g = score(id);
        if g > 0 {
            if g >= 40 {
                skin::diamond(
                    &mut c,
                    x + cw - 72.0 * s,
                    y + 22.0 * s,
                    5.5 * s,
                    GREEN_LIGHT,
                );
            }
            c.text(
                &format!("{g} G"),
                x + cw - right - 12.0 * s,
                y + 9.0 * s,
                right,
                26.0 * s,
                15.5 * s,
                700,
                if done { GREEN_LIGHT } else { GREY },
                Align::Right,
            );
        }
        if !done && e.pct > 0 && !secret {
            let (bx, by, bwid) = (tx, y + ch - 11.0 * s, cw - (tx - x) - 14.0 * s);
            c.rrect(bx, by, bwid, 4.0 * s, 2.0 * s, CHIP);
            c.rrect(
                bx,
                by,
                (bwid * e.pct as f32 / 100.0 * skin::fill_motion(st)).max(4.0 * s),
                4.0 * s,
                2.0 * s,
                GREEN_LIGHT,
            );
            let t = crate::ui::progress_text(id, e.pct, lang);
            c.text(
                &t,
                x + cw - 176.0 * s,
                y + 35.0 * s,
                164.0 * s,
                20.0 * s,
                13.5 * s,
                600,
                GREY,
                Align::Right,
            );
        } else if done {
            let date = i18n::date(lang, e.unlocked_at);
            c.text(
                &date,
                x + cw - 200.0 * s - 12.0 * s,
                y + 35.0 * s,
                200.0 * s,
                20.0 * s,
                13.5 * s,
                400,
                DIM,
                Align::Right,
            );
        }
        c.opacity(1.0);
    }

    let fy = bh - pad - 28.0 * s;
    skin::footer(&mut c, &PAL, pad, fy, st, lang, s);
    if !matches!(st.filter, Filter::Settings | Filter::Hundred) {
        let pages = ids.len().div_ceil(PER_PAGE).max(1);
        c.text(
            &i18n::fill(w.page, page + 1, pages),
            bw - pad - 240.0 * s,
            fy - 3.0 * s,
            240.0 * s,
            30.0 * s,
            14.5 * s,
            600,
            GREY,
            Align::Right,
        );
    }
    skin::finish_list(c, st)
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
