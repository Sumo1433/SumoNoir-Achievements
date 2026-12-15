// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The settings page: its rows, and what left and right do to each.
use crate::config::{key_code, key_name, pad_name, Config, Place, Theme};
use crate::i18n::{self, Lang};
use crate::skin::{Row, SettingsView};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Theme,
    Language,
    Place,
    Time,
    Size,
    Sound,
    Volume,
    Hidden,
    Key,
    Pad,
    TestNotification,
    Reset,
    Restore,
}

pub const ITEMS: [Item; 13] =
    [Item::Theme, Item::Language, Item::Place, Item::Time, Item::Size, Item::Sound, Item::Volume, Item::Hidden, Item::Key, Item::Pad, Item::TestNotification, Item::Reset, Item::Restore];

/// Keys the list can take: larp has F6 to F10.
const KEYS: [&str; 7] = ["F1", "F2", "F3", "F4", "F5", "F11", "F12"];

/// The page for `cfg`, its words in `lang`.
/// `ps`: name pad buttons the PlayStation way.
pub fn view(cfg: &Config, lang: Lang, sel: usize, note: &str, ps: bool) -> SettingsView {
    let w = i18n::settings_words(lang);
    let theme = match cfg.theme {
        Theme::Own => w.theme_own,
        Theme::Xbox => "Xbox",
        Theme::PlayStation => "PlayStation",
    };
    let language = match Lang::from_tag(&cfg.language).filter(|_| !cfg.language.eq_ignore_ascii_case("auto")) {
        Some(l) => l.native().to_string(),
        None => w.lang_auto.to_string(),
    };
    let place = w.places[Place::ALL.iter().position(|p| *p == cfg.place).unwrap_or(0)];
    let rows = ITEMS
        .iter()
        .map(|item| {
            let (label, value, action) = match item {
                Item::Theme => (w.theme, theme.to_string(), false),
                Item::Language => (w.language, language.clone(), false),
                Item::Place => (w.place, place.to_string(), false),
                Item::Time => (w.time, i18n::fill(w.seconds, cfg.toast_seconds, ""), false),
                Item::Size => (w.size, format!("{:.0}%", cfg.scale * 100.0), false),
                Item::Sound => (w.sound, (if cfg.sound { w.on } else { w.off }).to_string(), false),
                Item::Volume => (w.volume, format!("{}%", cfg.volume), false),
                Item::Hidden => (w.hidden, (if cfg.reveal_hidden { w.on } else { w.off }).to_string(), false),
                Item::Key => (w.key, key_name(cfg.key), false),
                Item::Pad => (w.pad, pad_name(cfg.pad, ps), false),
                Item::TestNotification => (w.test_notification, w.show_sample.to_string(), true),
                Item::Reset => (w.reset, w.reset_do.to_string(), true),
                Item::Restore => (w.restore, w.restore_do.to_string(), true),
            };
            Row { label: label.to_string(), value, action }
        })
        .collect();
    SettingsView { rows, sel: sel.min(ITEMS.len() - 1), note: note.to_string() }
}

/// Steps `list` from `cur` by `dir` (-1 or 1), wrapping around.
fn step<T: Copy + PartialEq>(list: &[T], cur: T, dir: i32) -> T {
    let i = list.iter().position(|x| *x == cur).unwrap_or(0) as i32;
    list[(i + dir).rem_euclid(list.len() as i32) as usize]
}

/// Left (`dir` -1) or right (1) on `item`; whether anything changed.
pub fn change(cfg: &mut Config, item: Item, dir: i32) -> bool {
    let before = cfg.clone();
    match item {
        Item::Theme => cfg.theme = step(&Theme::ALL, cfg.theme, dir),
        Item::Language => {
            let mut tags = vec!["auto"];
            tags.extend(i18n::ALL.iter().map(|l| l.tag()));
            let cur = Lang::from_tag(&cfg.language).map_or("auto", |l| l.tag());
            let cur = if cfg.language.eq_ignore_ascii_case("auto") { "auto" } else { cur };
            cfg.language = step(&tags, cur, dir).to_string();
        }
        Item::Place => cfg.place = step(&Place::ALL, cfg.place, dir),
        Item::Time => cfg.toast_seconds = (cfg.toast_seconds + 0.5 * dir as f32).clamp(2.0, 15.0),
        Item::Size => cfg.scale = ((cfg.scale * 10.0).round() + dir as f32).clamp(6.0, 20.0) / 10.0,
        Item::Sound => cfg.sound = !cfg.sound,
        Item::Volume => cfg.volume = (cfg.volume as i32 + 10 * dir).clamp(0, 100) as u8,
        Item::Hidden => cfg.reveal_hidden = !cfg.reveal_hidden,
        Item::Key => {
            let cur = key_name(cfg.key);
            let cur = KEYS.iter().copied().find(|k| *k == cur).unwrap_or("F11");
            cfg.key = key_code(step(&KEYS, cur, dir)).unwrap_or(cfg.key);
            // a combination steps on from the default key
        }
        Item::Pad | Item::TestNotification | Item::Reset | Item::Restore => {}
    }
    *cfg != before
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_is_an_action_in_every_language() {
        let mut cfg = Config::default();
        let idx = ITEMS.iter().position(|i| *i == Item::TestNotification).unwrap();
        for lang in i18n::ALL {
            let v = view(&cfg, lang, idx, "", false);
            let row = &v.rows[idx];
            assert!(row.action && !row.label.is_empty() && !row.value.is_empty());
        }
        assert!(!change(&mut cfg, ITEMS[idx], 1));
        assert!(!change(&mut cfg, ITEMS[idx], -1));
    }

    #[test]
    fn left_and_right() {
        let mut c = Config::default();
        assert!(change(&mut c, Item::Theme, -1) && c.theme == Theme::PlayStation);
        assert!(change(&mut c, Item::Language, 1) && c.language == "en");
        assert!(change(&mut c, Item::Language, -1) && c.language == "auto");
        change(&mut c, Item::Key, 1);
        assert_eq!(key_name(c.key), "F12");
        change(&mut c, Item::Key, 1);
        assert_eq!(key_name(c.key), "F1");
        assert!(!change(&mut c, Item::Volume, 1) || c.volume == 90);
        c.scale = 2.0;
        assert!(!change(&mut c, Item::Size, 1));
        assert!(change(&mut c, Item::Size, -1) && (c.scale - 1.9).abs() < 1e-6);
        assert!(!change(&mut c, Item::Reset, 1));
        let v = view(&c, Lang::Ru, 99, "", false);
        assert_eq!((v.rows.len(), v.sel), (ITEMS.len(), ITEMS.len() - 1));
        assert_eq!(v.rows[0].value, "PlayStation");
    }
}
