// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! `config.ini` in the data folder. Written with the defaults on first start, so the player
//! sees what can be changed, and again whenever a setting changes in the game.

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// `auto` or a language tag (`ru`, `uk`, `en`...).
    pub language: String,
    /// Show names of hidden achievements before they are unlocked.
    pub reveal_hidden: bool,
    pub sound: bool,
    /// None follows trainer detection. Changes take effect at the next game launch.
    pub input_hold: Option<bool>,
    /// Size of the toast and the list, 0.6 to 2.0 times the default.
    pub scale: f32,
    /// Seconds the toast stays on screen.
    pub toast_seconds: f32,
    /// Keys held together that open and close the list: up to three virtual keys, 0 for none.
    pub key: Keys,
    /// Pad buttons held together that open and close the list: 2 or 3 of the XInput bits.
    pub pad: u16,
    pub theme: Theme,
    /// Where the toast shows; `Auto` is the theme's own place.
    pub place: Place,
    /// Loudness of the toast's sound, 0 to 100.
    pub volume: u8,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            language: "auto".into(),
            reveal_hidden: false,
            sound: true,
            input_hold: None,
            scale: 1.0,
            toast_seconds: 5.5,
            key: [0x7A, 0, 0],
            pad: crate::input::LB | crate::input::RB | crate::input::DOWN,
            theme: Theme::Own,
            place: Place::Auto,
            volume: 80,
        }
    }
}

/// The look of the toast and the list.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Theme {
    #[default]
    Own,
    Xbox,
    PlayStation,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Own, Theme::Xbox, Theme::PlayStation];
    pub fn tag(self) -> &'static str {
        match self {
            Theme::Own => "own",
            Theme::Xbox => "xbox",
            Theme::PlayStation => "playstation",
        }
    }
    /// Where this theme puts the toast unless the player chose a place.
    pub fn place(self) -> Place {
        if self == Theme::PlayStation {
            Place::TopRight
        } else {
            Place::Bottom
        }
    }
}

/// A place on the screen for the toast.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Place {
    #[default]
    Auto,
    TopLeft,
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Place {
    pub const ALL: [Place; 7] = [Place::Auto, Place::TopLeft, Place::Top, Place::TopRight, Place::BottomLeft, Place::Bottom, Place::BottomRight];
    pub fn tag(self) -> &'static str {
        match self {
            Place::Auto => "auto",
            Place::TopLeft => "top-left",
            Place::Top => "top",
            Place::TopRight => "top-right",
            Place::BottomLeft => "bottom-left",
            Place::Bottom => "bottom",
            Place::BottomRight => "bottom-right",
        }
    }
    /// (column, row): column 0 left, 1 centre, 2 right; row 0 top, 1 bottom. `Auto` follows `theme`.
    pub fn grid(self, theme: Theme) -> (u8, u8) {
        match self {
            Place::Auto => theme.place().grid(theme),
            Place::TopLeft => (0, 0),
            Place::Top => (1, 0),
            Place::TopRight => (2, 0),
            Place::BottomLeft => (0, 1),
            Place::Bottom => (1, 1),
            Place::BottomRight => (2, 1),
        }
    }
}

fn pick<T: Copy>(all: &[T], tag: impl Fn(T) -> &'static str, v: &str) -> Option<T> {
    all.iter().copied().find(|x| tag(*x).eq_ignore_ascii_case(v.trim()))
}

/// The file's text for `c`: every setting, each under a line saying what it takes.
pub fn to_text(c: &Config) -> String {
    let langs: Vec<&str> = crate::i18n::ALL.iter().map(|l| l.tag()).collect();
    let places: Vec<&str> = Place::ALL.iter().map(|p| p.tag()).collect();
    format!(
        "; Achievements for larp. Also changed in the game: open the list, then Settings.\n\
         ; language: auto (Windows' language, else English) or {langs}\n\
         language = {}\n\
         ; theme: own, xbox or playstation\n\
         theme = {}\n\
         ; place: where the toast shows: {places} (auto: the theme's place)\n\
         place = {}\n\
         ; hidden: hide (names of hidden achievements stay secret until unlocked) or show\n\
         hidden = {}\n\
         ; sound: on or off\n\
         sound = {}\n\
         ; volume: loudness of the sound, 0 to 100\n\
         volume = {}\n\
         ; scale: size of the toast and the list, 0.6 to 2.0\n\
         scale = {}\n\
         ; toast_seconds: how long the toast stays, 2 to 15\n\
         toast_seconds = {}\n\
         ; key: opens and closes the list: one key or up to three held together, like F11 or Ctrl+Shift+A\n\
         ;      (larp takes F6, F7, F8, F9, F10)\n\
         key = {}\n\
         ; pad: opens and closes the list from the pad: 2 or 3 buttons held together, like LB+RB+Down\n\
         ;      (A B X Y LB RB L3 R3 View Menu Up Down Left Right Guide Touchpad; PlayStation names work too)\n\
         pad = {}\n\
         ; input_hold: auto (off with WorldSmith), on or off. Restart the game after changing this.\n\
         input_hold = {}\n",
        c.language,
        c.theme.tag(),
        c.place.tag(),
        if c.reveal_hidden { "show" } else { "hide" },
        if c.sound { "on" } else { "off" },
        c.volume,
        c.scale,
        c.toast_seconds,
        key_name(c.key),
        pad_name(c.pad, false),
        match c.input_hold { None => "auto", Some(true) => "on", Some(false) => "off" },
        langs = langs.join(", "),
        places = places.join(", "),
    )
}

fn on(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "1" | "on" | "yes" | "true" | "show" => Some(true),
        "0" | "off" | "no" | "false" | "hide" => Some(false),
        _ => None,
    }
}

pub fn parse(text: &str) -> Config {
    let mut c = Config::default();
    for line in text.lines() {
        let line = line.split([';', '#']).next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
        match k.as_str() {
            "language" if !v.is_empty() => c.language = v.to_string(),
            "hidden" => c.reveal_hidden = on(v).unwrap_or(c.reveal_hidden),
            "sound" => c.sound = on(v).unwrap_or(c.sound),
            "input_hold" if v.eq_ignore_ascii_case("auto") => c.input_hold = None,
            "input_hold" => c.input_hold = on(v).or(c.input_hold),
            "scale" => c.scale = v.parse::<f32>().ok().filter(|x| x.is_finite()).map_or(c.scale, |x| x.clamp(0.6, 2.0)),
            "toast_seconds" => {
                c.toast_seconds = v.parse::<f32>().ok().filter(|x| x.is_finite()).map_or(c.toast_seconds, |x| x.clamp(2.0, 15.0))
            }
            "key" => c.key = key_code(v).unwrap_or(c.key),
            "pad" => c.pad = pad_code(v).filter(|p| !pad_taken(*p)).unwrap_or(c.pad),
            "theme" => c.theme = pick(&Theme::ALL, Theme::tag, v).unwrap_or(c.theme),
            "place" => c.place = pick(&Place::ALL, Place::tag, v).unwrap_or(c.place),
            "volume" => c.volume = v.parse::<u32>().map_or(c.volume, |x| x.min(100) as u8),
            _ => {}
        }
    }
    c
}

/// A key or keys held together: virtual keys, unused ones 0.
pub type Keys = [u8; 3];

/// Names of the keys the list can be bound to; others go by their number, like `0xE2`.
const NAMES: [(u8, &str); 42] = [
    (0x08, "Backspace"), (0x09, "Tab"), (0x0D, "Enter"), (0x10, "Shift"), (0x11, "Ctrl"), (0x12, "Alt"),
    (0x13, "Pause"), (0x14, "CapsLock"), (0x1B, "Esc"), (0x20, "Space"), (0x21, "PgUp"), (0x22, "PgDn"),
    (0x23, "End"), (0x24, "Home"), (0x25, "Left"), (0x26, "Up"), (0x27, "Right"), (0x28, "Down"),
    (0x2D, "Insert"), (0x2E, "Delete"), (0x6A, "Num*"), (0x6B, "Num+"), (0x6D, "Num-"), (0x6E, "Num."),
    (0x6F, "Num/"), (0x90, "NumLock"), (0x91, "ScrollLock"), (0xBA, ";"), (0xBB, "="), (0xBC, ","),
    (0xBD, "-"), (0xBE, "."), (0xBF, "/"), (0xC0, "`"), (0xDB, "["), (0xDC, "\\"), (0xDD, "]"), (0xDE, "'"),
    (0x5D, "Menu"), (0x2C, "PrintScreen"), (0x03, "Break"), (0x0C, "Clear"),
];

/// The name of one virtual key.
pub fn vk_name(vk: u8) -> String {
    match vk {
        b'0'..=b'9' | b'A'..=b'Z' => (vk as char).to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        _ => NAMES.iter().find(|n| n.0 == vk).map_or_else(|| format!("0x{vk:02X}"), |n| n.1.to_string()),
    }
}

fn vk_code(name: &str) -> Option<u8> {
    let n = name.trim();
    let up = n.to_ascii_uppercase();
    if let [c] = up.as_bytes() {
        if c.is_ascii_alphanumeric() {
            return Some(*c);
        }
    }
    if let Some(h) = up.strip_prefix("0X") {
        return u8::from_str_radix(h, 16).ok().filter(|v| *v > 0);
    }
    if let Some(f) = up.strip_prefix('F').and_then(|f| f.parse::<u8>().ok()) {
        return (1..=24).contains(&f).then(|| 0x6F + f);
    }
    if let Some(d) = up.strip_prefix("NUM").and_then(|d| d.parse::<u8>().ok()) {
        return (d <= 9).then(|| 0x60 + d);
    }
    let alias = match up.as_str() {
        "CONTROL" => "CTRL",
        "ESCAPE" => "ESC",
        "RETURN" => "ENTER",
        "PAGEUP" => "PGUP",
        "PAGEDOWN" => "PGDN",
        _ => up.as_str(),
    };
    NAMES.iter().find(|x| x.1.eq_ignore_ascii_case(alias)).map(|x| x.0)
}

/// `F11` or `Ctrl+Shift+A` to its keys; `None` for an unknown name or more than three keys.
pub fn key_code(text: &str) -> Option<Keys> {
    // "+" alone or last is the key itself ("Ctrl++" does not happen: the plus key is "=")
    let parts: Vec<&str> = text.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.is_empty() || parts.len() > 3 {
        return None;
    }
    let mut k = [0u8; 3];
    for (i, p) in parts.iter().enumerate() {
        let v = vk_code(p)?;
        if k.contains(&v) {
            return None;
        }
        k[i] = v;
    }
    Some(order(k))
}

/// Ctrl, Shift and Alt first, then the rest as pressed.
pub fn order(k: Keys) -> Keys {
    let rank = |v: u8| match v {
        0x11 => 0,
        0x10 => 1,
        0x12 => 2,
        0 => 4,
        _ => 3,
    };
    let mut k = k;
    k.sort_by_key(|v| rank(*v));
    k
}

/// The name shown for keys, like `Ctrl+Shift+A`.
pub fn key_name(k: Keys) -> String {
    k.iter().filter(|v| **v != 0).map(|v| vk_name(*v)).collect::<Vec<_>>().join("+")
}

/// Why keys cannot open the list: a single key the list or larp already uses.
pub fn key_taken(k: Keys) -> bool {
    let one: Vec<u8> = k.iter().copied().filter(|v| *v != 0).collect();
    match one.as_slice() {
        [] => true,
        [v] => matches!(v, 0x08 | 0x09 | 0x0D | 0x10..=0x12 | 0x1B | 0x21 | 0x22 | 0x25..=0x28 | 0x75..=0x79),
        _ => false,
    }
}

/// Pad buttons by their bit: the Xbox name, the PlayStation name, other names taken in the file.
const BUTTONS: [(u16, &str, &str, &str); 16] = {
    use crate::input::*;
    [
        (LB, "LB", "L1", ""), (RB, "RB", "R1", ""), (L3, "L3", "L3", "LS"), (R3, "R3", "R3", "RS"),
        (BACK, "View", "Create", "Back"), (START, "Menu", "Options", "Start"), (HOME, "Guide", "PS", "Home"),
        (TOUCHPAD, "Touchpad", "Touchpad", "Share"),
        (UP, "Up", "Up", ""), (DOWN, "Down", "Down", ""), (LEFT, "Left", "Left", ""), (RIGHT, "Right", "Right", ""),
        (A, "A", "Cross", ""), (B, "B", "Circle", ""), (X, "X", "Square", ""), (Y, "Y", "Triangle", ""),
    ]
};

/// `LB+RB+Down` (or `L1+R1+Down`) to its bits; `None` for an unknown name or more than three.
pub fn pad_code(text: &str) -> Option<u16> {
    let parts: Vec<&str> = text.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.is_empty() || parts.len() > 3 {
        return None;
    }
    let mut m = 0u16;
    for p in parts {
        let b = BUTTONS.iter().find(|b| [b.1, b.2, b.3].iter().any(|n| !n.is_empty() && n.eq_ignore_ascii_case(p)))?;
        m |= b.0;
    }
    Some(m)
}

/// The name shown for pad buttons, with PlayStation names for a PlayStation pad.
pub fn pad_name(m: u16, ps: bool) -> String {
    BUTTONS.iter().filter(|b| m & b.0 != 0).map(|b| if ps { b.2 } else { b.1 }).collect::<Vec<_>>().join("+")
}

/// Why buttons cannot open the list: fewer than 2 or more than 3 (one button is the game's),
/// or what the game (L3+R3) and larp (LB+RB+View) already use.
pub fn pad_taken(m: u16) -> bool {
    use crate::input::*;
    !(2..=3).contains(&m.count_ones()) || m == L3 | R3 || m == LB | RB | BACK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        assert_eq!(parse(&to_text(&Config::default())), Config::default());
        let c = Config {
            language: "uk".into(),
            reveal_hidden: true,
            sound: false,
            input_hold: Some(false),
            scale: 1.4,
            toast_seconds: 8.0,
            key: [0x11, 0x10, b'A'],
            pad: crate::input::LB | crate::input::Y,
            theme: Theme::PlayStation,
            place: Place::TopLeft,
            volume: 35,
        };
        assert_eq!(parse(&to_text(&c)), c);
        assert_eq!(parse("input_hold = ON").input_hold, Some(true));
        assert_eq!(parse("input_hold = off\ninput_hold = auto").input_hold, None);
    }

    #[test]
    fn values() {
        let c = parse("language = uk\nhidden=show ; comment\nsound = off\nscale = 9\ntoast_seconds = nope\n[x]\n");
        assert_eq!(c.language, "uk");
        assert!(c.reveal_hidden && !c.sound);
        assert_eq!(c.scale, 2.0);
        assert_eq!(c.toast_seconds, 5.5);
        assert_eq!(c.key, [0x7A, 0, 0]);
        assert_eq!(parse("key = f7").key, [0x76, 0, 0]);
        assert_eq!(parse("key = F25").key, [0x7A, 0, 0]);
        assert_eq!(parse("key = a + ctrl+ Shift").key, [0x11, 0x10, b'A']);
        assert_eq!(parse("key = Ctrl+Alt+Shift+A").key, [0x7A, 0, 0]);
        assert_eq!(parse("key = Ctrl+Ctrl").key, [0x7A, 0, 0]);
        assert_eq!(key_name([0x12, 0xC0, 0]), "Alt+`");
        assert_eq!(key_code("Num5+0xE2"), Some([0x65, 0xE2, 0]));
        assert_eq!(key_name(key_code("Shift+\\").unwrap()), "Shift+\\");
        use crate::input::*;
        assert_eq!(c.pad, LB | RB | DOWN);
        assert_eq!(parse("pad = l1 + Triangle").pad, LB | Y);
        assert_eq!(parse("pad = A").pad, LB | RB | DOWN);
        assert_eq!(parse("pad = LB+RB+View").pad, LB | RB | DOWN);
        assert_eq!(parse("pad = A+B+X+Y").pad, LB | RB | DOWN);
        assert_eq!((pad_name(LB | RB | DOWN, false), pad_name(LB | A, true)), ("LB+RB+Down".into(), "L1+Cross".into()));
        assert!(key_taken([0x1B, 0, 0]) && key_taken([0x77, 0, 0]) && !key_taken([0x11, 0x1B, 0]) && !key_taken([0x7A, 0, 0]));
        let c = parse("theme = PlayStation\nplace = nowhere\nvolume = 400");
        assert_eq!((c.theme, c.place, c.volume), (Theme::PlayStation, Place::Auto, 100));
        assert_eq!(Place::Auto.grid(Theme::PlayStation), (2, 0));
    }
}
