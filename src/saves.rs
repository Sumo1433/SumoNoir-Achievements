// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! What the 100% tab shows: the game's checklist from its own stats while it runs (`stats`),
//! else the completion from the open header of its newest story save (no decryption: the header
//! is plain) and counters from the achievements.
//!
//! Header layout and checksum as found by GTA VI Save Tools (Twiggy4K, MIT): "ASAV", the save's
//! title as UTF-16 at 0x28, completion as a float at 0x158, a checksum of the header at 0x160.
use crate::i18n::Lang;
use crate::progress::Progress;
use crate::ui::Goal;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const HEADER: usize = 0x170;
const CHECKSUM: usize = 0x160;

fn checksum(h: &[u8]) -> u32 {
    let mut x: u32 = 0x4bf6_72ed;
    for (i, b) in h[..HEADER].iter().enumerate() {
        let b = if (CHECKSUM..CHECKSUM + 4).contains(&i) { 0 } else { *b as i8 as i32 as u32 };
        x = x.wrapping_add(b);
        x = x.wrapping_add(x << 10);
        x ^= x >> 6;
    }
    x = x.wrapping_add(x << 3);
    x ^= x >> 11;
    x.wrapping_add(x << 15)
}

/// Completion and title from a story save's first bytes, when they are a whole, valid header.
pub fn read_header(b: &[u8]) -> Option<(f32, String)> {
    if b.len() < HEADER || &b[..4] != b"ASAV" {
        return None;
    }
    if u32::from_le_bytes(b[CHECKSUM..CHECKSUM + 4].try_into().ok()?) != checksum(b) {
        return None;
    }
    let pct = f32::from_le_bytes(b[0x158..0x15c].try_into().ok()?);
    if !(0.0..=100.0).contains(&pct) {
        return None;
    }
    let words: Vec<u16> = b[0x28..0x128].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|w| *w != 0).collect();
    Some((pct, String::from_utf16_lossy(&words)))
}

/// The newest story save under the given `saves` folders: completion, title, when written.
/// Layout: `saves\<user>\<id>\SARC<n>~<hash>\v<version>\0`.
pub fn newest(roots: &[PathBuf]) -> Option<(f32, String, SystemTime)> {
    let kids = |p: &Path| -> Vec<PathBuf> { std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect() };
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for root in roots {
        for slot in kids(root).iter().flat_map(|u| kids(u)).flat_map(|i| kids(&i)) {
            if !slot.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("SARC")) {
                continue;
            }
            let version = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix('v')).and_then(|v| v.parse::<u64>().ok());
            let Some(v) = kids(&slot).into_iter().filter(|p| version(p).is_some()).max_by_key(|p| version(p)) else { continue };
            let file = v.join("0");
            let Ok(t) = std::fs::metadata(&file).and_then(|m| m.modified()) else { continue };
            if best.as_ref().is_none_or(|(bt, _)| t > *bt) {
                best = Some((t, file));
            }
        }
    }
    let (t, file) = best?;
    let mut head = vec![0u8; HEADER];
    use std::io::Read;
    std::fs::File::open(&file).ok()?.read_exact(&mut head).ok()?;
    let (pct, title) = read_header(&head)?;
    Some((pct, title, t))
}

/// Achievements that count something: (id, goal, in dollars).
const COUNTS: [(u32, u32, bool); 13] = [
    (14, 250, false),
    (16, 42, false),
    (18, 20, false),
    (24, 8, false),
    (27, 18, false),
    (29, 3, false),
    (30, 100, false),
    (31, 50, false),
    (34, 100, false),
    (39, 5, false),
    (54, 10, false),
    (51, 250_000, true),
    (52, 100_000, true),
];

/// How far a counting achievement is: (have, goal, in dollars). The game reports a share in
/// whole percent, so `have` is that share of the goal, rounded down.
pub fn count(id: u32, pct: u8) -> Option<(u32, u32, bool)> {
    let &(_, need, money) = COUNTS.iter().find(|c| c.0 == id)?;
    Some(((need as u64 * pct.min(100) as u64 / 100) as u32, need, money))
}

/// A number as the list shows it: digits grouped, dollars with their sign.
pub fn number(n: u32, money: bool, lang: Lang) -> String {
    let sep = if lang == Lang::En { ',' } else { ' ' };
    let d = n.to_string();
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) && d.len() > 4 {
            out.push(sep);
        }
        out.push(c);
    }
    if money { format!("${out}") } else { out }
}

/// "41 / 100" for an achievement that counts, while it is locked.
pub fn count_text(id: u32, pct: u8, lang: Lang) -> Option<String> {
    let (have, need, money) = count(id, pct)?;
    Some(format!("{} / {}", number(have, money, lang), number(need, money, lang)))
}

/// Where a checklist line gets its count from.
#[derive(Clone, Copy)]
enum From {
    /// Nothing the mod can read.
    Unknown,
    /// The chapter achievements, one per chapter.
    Chapters,
    /// A counting achievement (see `COUNTS`) that counts the same thing.
    Ach(u32),
}

/// The game's own 100% checklist (Progress > Stats > 100% Completion): group, English and
/// Russian name, goal, share of the 100%, in dollars, where its count comes from, and the
/// qualifier of its row in the game's stat `totalprogressmade` (see `stats`). Goals and shares
/// as listed by GTABase; optional tasks are out of 101 in the game's own count.
#[allow(clippy::type_complexity)]
const CHECKLIST: [(u8, &str, &str, u32, u8, bool, From, u32); 35] = [
    (0, "Story chapters", "Главы сюжета", 5, 50, false, From::Chapters, 0xae6e_9c22),
    (0, "Optional tasks", "Дополнительные задания", 101, 6, false, From::Unknown, 0x9cf7_e52d),
    (0, "Gang operations cleared", "Точки банд зачищены", 39, 3, false, From::Unknown, 0x3361_65a1),
    (0, "Bank jobs", "Ограбления банков", 22, 2, false, From::Unknown, 0xff8e_60ab),
    (0, "Payday loan jobs", "Ограбления микрозаймов", 7, 2, false, From::Unknown, 0x394a_10cc),
    (0, "Smash 'n' grabs", "Налёты на витрины", 34, 2, false, From::Unknown, 0x03db_1ca3),
    (0, "Stick ups", "Ограбления магазинов", 50, 2, false, From::Unknown, 0x9fd5_c77f),
    (0, "Narcotics fenced", "Наркотики сбыты", 100_000, 2, true, From::Unknown, 0x986f_9d9b),
    (0, "Jewelry fenced", "Украшения сбыты", 100_000, 2, true, From::Unknown, 0x830d_57d1),
    (0, "Marked bills fenced", "Меченые купюры отмыты", 250_000, 2, true, From::Ach(51), 0xf210_0f6e),
    (0, "Vaults hit", "Хранилища вскрыты", 8, 2, false, From::Ach(39), 0x7aee_1fa5),
    (0, "Vehicles fenced", "Машины сбыты", 200_000, 2, true, From::Unknown, 0x45d2_d4c4),
    (1, "Kenton sets", "Наборы Кентона", 5, 1, false, From::Unknown, 0x064b_814a),
    (1, "Collectible card sets", "Наборы карточек", 15, 1, false, From::Ach(29), 0x0905_5145),
    (1, "WAiNK locations", "Места для WAiNK", 100, 1, false, From::Ach(30), 0x3854_e2d1),
    (1, "Underwater discoveries", "Находки под водой", 33, 1, false, From::Unknown, 0x3c1f_f692),
    (1, "Magazines, books and comics", "Журналы, книги и комиксы", 30, 1, false, From::Unknown, 0xa224_761e),
    (1, "Meditation spots", "Места для медитации", 15, 1, false, From::Ach(27), 0xe07d_ddc2),
    (1, "Cocaine flamingos", "Кокаиновые фламинго", 100, 1, false, From::Unknown, 0x66d7_b9dd),
    (1, "Unique playlists", "Особые плейлисты", 2, 1, false, From::Unknown, 0x69ed_6abb),
    (1, "Styles discovered", "Стили открыты", 70, 1, false, From::Unknown, 0x8b41_af94),
    (1, "Unique races won", "Гонки выиграны", 30, 1, false, From::Ach(18), 0xd70b_b3fc),
    (1, "Race challenge golds", "Золото в гоночных испытаниях", 10, 1, false, From::Unknown, 0x785b_43aa),
    (1, "Shooting range golds", "Золото в тирах", 42, 1, false, From::Ach(16), 0x3568_f5fe),
    (1, "Video games played", "Видеоигры", 4, 1, false, From::Unknown, 0xe922_06e3),
    (1, "Pool opponents beaten", "Соперники в бильярде", 5, 1, false, From::Unknown, 0xda95_6bab),
    (1, "Mini golf courses", "Мини-гольф", 2, 1, false, From::Unknown, 0xef2d_00a2),
    (1, "Basketball hoops", "Баскетбольные кольца", 90, 1, false, From::Unknown, 0x5768_2bab),
    (1, "Drone time trials", "Гонки дронов на время", 42, 1, false, From::Unknown, 0xed95_c41d),
    (1, "Stunts", "Трюки", 300, 1, false, From::Ach(14), 0x0a1a_8fe7),
    (1, "Challenges", "Испытания", 70, 1, false, From::Ach(31), 0xa1a4_b648),
    (1, "Bret's target decks", "Мишени Брета", 15, 1, false, From::Unknown, 0xa49f_352b),
    (2, "Vehicles scanned", "Машины отсканированы", 200, 1, false, From::Ach(34), 0x7fda_f325),
    (2, "Standard weapons found", "Обычное оружие найдено", 50, 1, false, From::Unknown, 0x7f85_cc27),
    (2, "Animals studied", "Животные изучены", 100, 1, false, From::Unknown, 0xe759_c3f0),
];

/// The checklist's groups, as the game names them.
pub fn group_name(group: u8, lang: Lang) -> &'static str {
    if let Some(s) = crate::checklist_i18n::group(group, lang) {
        return s;
    }
    let ru = matches!(lang, Lang::Ru);
    match (group, ru) {
        (0, false) => "Story & Tasks",
        (0, true) => "Сюжет и задания",
        (1, false) => "Exploration & Activities",
        (1, true) => "Исследование и занятия",
        (_, false) => "Discovery",
        (_, true) => "Открытия",
    }
}

/// Chapter 1 to 5: Paradise Lost, T**s Ass Drug Money, Vice City Baby, Top Of The World Ma, the final mission.
const CHAPTERS: [u32; 5] = [2, 3, 4, 5, 6];

/// The qualifiers of the checklist's rows in `totalprogressmade`.
pub const QUALIFIERS: [u32; 35] = {
    let mut q = [0; 35];
    let mut i = 0;
    while i < 35 {
        q[i] = CHECKLIST[i].7;
        i += 1;
    }
    q
};

/// The checklist with what is known about each line. `live` is what the game's own stats say
/// (`stats::shares`: qualifier to share done in percent), empty when they could not be read;
/// otherwise the achievements tell what they can. A count nothing tells stays `None`; one
/// from an unlocked achievement whose goal is lower than the checklist's is a lower bound
/// (`at_least`).
pub fn checklist(p: &Progress, lang: Lang, live: &HashMap<u32, f32>) -> Vec<Goal> {
    CHECKLIST
        .iter()
        .enumerate()
        .map(|(i, &(group, en, ru, need, weight, money, from, qual))| {
            let (id, have, at_least) = match from {
                From::Chapters => (6, Some(CHAPTERS.iter().filter(|id| p.get(**id).unlocked()).count() as u32), false),
                _ if live.contains_key(&qual) => {
                    let id = if let From::Ach(id) = from { id } else { 0 };
                    (id, Some((need as f64 * live[&qual] as f64 / 100.0).round() as u32), false)
                }
                From::Unknown => (0, None, false),
                From::Ach(id) => {
                    let e = p.get(id);
                    let (have, goal, _) = count(id, e.pct).unwrap_or((0, need, money));
                    // past its own goal the achievement says nothing more
                    (id, Some(have.min(need)), e.unlocked() && goal < need)
                }
            };
            let name = crate::checklist_i18n::line(i, lang).unwrap_or(if matches!(lang, Lang::Ru) { ru } else { en }).to_string();
            Goal { id, group, name, have, need, at_least, money, weight }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_header() {
        let mut h = vec![0u8; HEADER + 16];
        h[..4].copy_from_slice(b"ASAV");
        h[4] = 2;
        for (i, w) in "Save".encode_utf16().enumerate() {
            h[0x28 + i * 2..0x2a + i * 2].copy_from_slice(&w.to_le_bytes());
        }
        h[0x158..0x15c].copy_from_slice(&56.43f32.to_le_bytes());
        let c = checksum(&h);
        h[CHECKSUM..CHECKSUM + 4].copy_from_slice(&c.to_le_bytes());
        assert_eq!(read_header(&h), Some((56.43, "Save".to_string())));
        h[0x30] ^= 1;
        assert_eq!(read_header(&h), None);
        assert_eq!(read_header(b"ASAV"), None);
    }

    #[test]
    fn counts_and_checklist() {
        let mut p = Progress::new();
        p.apply(14, 36, 0);
        p.apply(51, 100, 0);
        p.apply(2, 100, 0);
        p.apply(3, 100, 0);
        p.apply(30, 100, 0);
        assert_eq!(count(14, 36), Some((90, 250, false)));
        assert_eq!(count(20, 50), None);
        assert_eq!(count_text(52, 18, Lang::En).as_deref(), Some("$18,000 / $100,000"));
        assert_eq!(count_text(30, 41, Lang::Ru).as_deref(), Some("41 / 100"));
        assert_eq!(number(5000, false, Lang::En), "5000");
        let c = checklist(&p, Lang::En, &HashMap::new());
        assert_eq!(c.iter().map(|g| g.weight as u32).sum::<u32>(), 100);
        let get = |n: &str| c.iter().find(|g| g.name == n).unwrap().clone();
        assert_eq!((get("Story chapters").have, get("Story chapters").need), (Some(2), 5));
        let stunts = get("Stunts");
        assert_eq!((stunts.have, stunts.need, stunts.at_least), (Some(90), 300, false));
        p.apply(14, 100, 0);
        let stunts = checklist(&p, Lang::En, &HashMap::new()).into_iter().find(|g| g.name == "Stunts").unwrap();
        assert_eq!((stunts.have, stunts.at_least), (Some(250), true));
        let w = get("WAiNK locations");
        assert_eq!((w.have, w.at_least), (Some(100), false));
        assert_eq!(get("Bank jobs").have, None);

        // the game's own stats win over the achievements, past their goals too (shares from a real game)
        let live: HashMap<u32, f32> = [(0x0a1a_8fe7, 2.0), (0x9cf7_e52d, 52.47), (0x986f_9d9b, 89.72), (0xae6e_9c22, 56.43), (0x3c1f_f692, 3.030303)].into();
        let c = checklist(&p, Lang::En, &live);
        let get = |n: &str| c.iter().find(|g| g.name == n).unwrap().clone();
        let stunts = get("Stunts");
        assert_eq!((stunts.id, stunts.have, stunts.at_least), (14, Some(6), false));
        assert_eq!(get("Optional tasks").have, Some(53));
        assert_eq!(get("Narcotics fenced").have, Some(89_720));
        assert_eq!(get("Underwater discoveries").have, Some(1));
        assert_eq!(get("Story chapters").have, Some(2));
        assert_eq!(get("Bank jobs").have, None);
        assert_eq!(QUALIFIERS[1], 0x9cf7_e52d);
    }
}
