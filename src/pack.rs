// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The content pack: names, descriptions, which achievements are hidden, and icons.
//!
//! The mod itself ships no game content. Everything that belongs to the game lives in a
//! separate pack, a folder the player adds:
//!
//! ```text
//! achievements\              (beside Achievements.dll in mods\, or <data folder>\pack)
//!   list.tsv                 id <TAB> hidden (0/1), one line per achievement, in display order
//!   names.<lang>.tsv         id <TAB> name <TAB> description (any of the languages in i18n)
//!   icons\<id>.png           PNG, JPEG or WebP, square looks best
//!   pack.ini                 optional: name = ..., version = ..., source = ...
//! ```
//!
//! Without a pack the mod still works: it lists the ids the game reported, by number.
use crate::i18n::Lang;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Default, Debug)]
pub struct Pack {
    pub dir: Option<PathBuf>,
    /// Display order; empty without a pack.
    pub ids: Vec<u32>,
    pub hidden: BTreeSet<u32>,
    /// Name and description by id, in the chosen language (falling back as `load` says).
    pub names: BTreeMap<u32, (String, String)>,
    pub label: String,
}

impl Pack {
    pub fn is_hidden(&self, id: u32) -> bool {
        self.hidden.contains(&id)
    }

    pub fn name(&self, id: u32) -> Option<&str> {
        self.names.get(&id).map(|n| n.0.as_str()).filter(|s| !s.is_empty())
    }

    pub fn description(&self, id: u32) -> Option<&str> {
        self.names.get(&id).map(|n| n.1.as_str()).filter(|s| !s.is_empty())
    }

    /// The ids to show: the pack's, then any the game reported that the pack does not know.
    pub fn all_ids(&self, seen: impl Iterator<Item = u32>) -> Vec<u32> {
        let mut out = self.ids.clone();
        let known: BTreeSet<u32> = out.iter().copied().collect();
        let mut extra: Vec<u32> = seen.filter(|id| !known.contains(id)).collect();
        extra.sort_unstable();
        extra.dedup();
        out.extend(extra);
        out
    }

    /// The icon file for `id`: the player's own (`overrides`) first, then the pack's.
    pub fn icon_path(&self, overrides: &Path, id: u32) -> Option<PathBuf> {
        let dirs = [Some(overrides.to_path_buf()), self.dir.as_ref().map(|d| d.join("icons"))];
        for dir in dirs.into_iter().flatten() {
            for ext in ["png", "jpg", "jpeg", "webp", "bmp"] {
                let p = dir.join(format!("{id}.{ext}"));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }
}

/// `list.tsv`: (ids in order, hidden ids). Comments start with `#`.
pub fn parse_list(text: &str) -> (Vec<u32>, BTreeSet<u32>) {
    let mut ids = Vec::new();
    let mut hidden = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for line in lines(text) {
        let mut cols = line.split('\t');
        let Some(id) = cols.next().and_then(|c| c.trim().parse::<u32>().ok()).filter(|id| *id > 0) else { continue };
        if !seen.insert(id) {
            continue;
        }
        ids.push(id);
        if matches!(cols.next().map(str::trim), Some("1" | "yes" | "hidden" | "true")) {
            hidden.insert(id);
        }
    }
    (ids, hidden)
}

/// `names.<lang>.tsv`: id -> (name, description).
pub fn parse_names(text: &str) -> BTreeMap<u32, (String, String)> {
    let mut out = BTreeMap::new();
    for line in lines(text) {
        let mut cols = line.split('\t');
        let Some(id) = cols.next().and_then(|c| c.trim().parse::<u32>().ok()) else { continue };
        let name = cols.next().unwrap_or("").trim().to_string();
        let desc = cols.next().unwrap_or("").trim().to_string();
        if !name.is_empty() {
            out.entry(id).or_insert((name, desc));
        }
    }
    out
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.trim_start_matches('\u{feff}').lines().map(|l| l.trim_end_matches('\r')).filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
}

fn read(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    // Notepad's "Unicode" is UTF-16 LE with a BOM
    if bytes.starts_with(&[0xff, 0xfe]) {
        let units: Vec<u16> = bytes[2..].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        return String::from_utf16(&units).ok();
    }
    String::from_utf8(bytes).ok()
}

/// The first of `dirs` that holds a pack.
pub fn find(dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter().find(|d| d.join("list.tsv").is_file()).cloned()
}

/// The mod's own plain names (`crate::builtin`), shown until a pack is installed: Russian,
/// Ukrainian or English, the last for every other language.
pub fn builtin(lang: Lang) -> Pack {
    let col = match lang {
        Lang::Ru => 0,
        Lang::Uk => 4,
        _ => 2,
    };
    let names = crate::builtin::LIST.iter().zip(1u32..).map(|(r, id)| (id, (r[col].to_string(), r[col + 1].to_string()))).collect();
    Pack { dir: None, ids: (1..=crate::builtin::LIST.len() as u32).collect(), hidden: BTreeSet::new(), names, label: String::new() }
}

/// Loads the pack in `dir` for `lang`. Names come from that language, then English, then
/// Russian, then any other file in the pack, id by id.
/// Without a folder, the pack built into the DLL.
pub fn load(dir: Option<&Path>, lang: Lang) -> Pack {
    match dir {
        Some(dir) => load_with(|f| read(&dir.join(f)), Some(dir.to_path_buf()), lang),
        None if crate::embedded::file("list.tsv").is_some() => load_with(|f| crate::embedded::file(f).map(str::to_string), None, lang),
        None => builtin(lang),
    }
}

fn load_with(read: impl Fn(&str) -> Option<String>, dir: Option<PathBuf>, lang: Lang) -> Pack {
    let (ids, hidden) = read("list.tsv").map(|t| parse_list(&t)).unwrap_or_default();
    let mut names = BTreeMap::new();
    if lang == Lang::Uk && read("names.uk.tsv").is_none() {
        names = builtin(lang).names; // the pack has no Ukrainian: the mod's own Ukrainian names come first
    }
    let mut order: Vec<String> = vec![lang.tag().into(), "en".into(), "ru".into()];
    order.extend(crate::i18n::ALL.iter().map(|l| l.tag().to_string()));
    let mut done = BTreeSet::new();
    for tag in order {
        if !done.insert(tag.clone()) {
            continue;
        }
        if let Some(t) = read(&format!("names.{tag}.tsv")) {
            for (id, n) in parse_names(&t) {
                names.entry(id).or_insert(n);
            }
        }
    }
    let label = read("pack.ini")
        .and_then(|t| t.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == "name").map(|(_, v)| v.trim().to_string())))
        .unwrap_or_default();
    Pack { dir, ids, hidden, names, label }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_names_without_a_pack() {
        let p = builtin(Lang::Ru);
        assert!(p.dir.is_none());
        assert_eq!(p.ids.len(), 54);
        assert_eq!(p.name(3), Some("Глава 2 пройдена"));
        assert_eq!(builtin(Lang::De).name(3), Some("Chapter 2 Done"));
        assert_eq!(builtin(Lang::Uk).description(54), Some("Зареєструвати 10 машин через застосунок Scooter Bros"));
    }

    #[test]
    fn the_pack_inside_the_dll() {
        let p = load(None, Lang::En);
        assert!(p.dir.is_none() && !p.label.is_empty());
        assert_eq!(p.ids.len(), 54);
        assert!(p.name(3).is_some() && p.description(3).is_some());
        assert_eq!(load(None, Lang::Uk).name(2), Some("Втрачений рай"));
        assert_eq!(load(None, Lang::Tr).description(2), Some("1. bölümü tamamla."));
        assert_eq!(load(None, Lang::ZhTw).name(2), Some("失樂園"));
    }

    #[test]
    fn list_and_names() {
        let (ids, hidden) = parse_list("# id\thidden\n1\t1\n2\t0\n\n2\t1\nx\t1\n13\n0\t1\n");
        assert_eq!(ids, vec![1, 2, 13]);
        assert_eq!(hidden.into_iter().collect::<Vec<_>>(), vec![1]);
        let n = parse_names("\u{feff}1\tJust Like Paradise\tFinish the opening mission.\r\n2\t\tno name\n3\tOnly a name\n");
        assert_eq!(n[&1].0, "Just Like Paradise");
        assert!(!n.contains_key(&2));
        assert_eq!(n[&3].1, "");
    }

    #[test]
    fn loads_a_pack_with_language_fallback() {
        let dir = std::env::temp_dir().join(format!("ach-pack-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("icons")).unwrap();
        std::fs::write(dir.join("list.tsv"), "1\t1\n2\t0\n").unwrap();
        std::fs::write(dir.join("names.en.tsv"), "1\tOne\tFirst\n2\tTwo\tSecond\n").unwrap();
        // UTF-16 file, as Notepad saves "Unicode"
        let mut uk = vec![0xff, 0xfe];
        uk.extend("1\tОдин\tПерше\n".encode_utf16().flat_map(u16::to_le_bytes));
        std::fs::write(dir.join("names.uk.tsv"), uk).unwrap();
        std::fs::write(dir.join("pack.ini"), "name = Test pack\n").unwrap();
        std::fs::write(dir.join("icons").join("2.png"), b"x").unwrap();
        assert_eq!(find(&[dir.join("nope"), dir.clone()]), Some(dir.clone()));

        let p = load(Some(&dir), Lang::Uk);
        assert_eq!(p.ids, vec![1, 2]);
        assert!(p.is_hidden(1) && !p.is_hidden(2));
        assert_eq!(p.name(1), Some("Один"));
        assert_eq!(p.name(2), Some("Two"));
        assert_eq!(p.label, "Test pack");
        assert_eq!(p.all_ids([2, 7, 5, 7].into_iter()), vec![1, 2, 5, 7]);
        assert!(p.icon_path(&dir.join("own"), 2).is_some());
        assert!(p.icon_path(&dir.join("own"), 1).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn no_pack() {
        let p = Pack::default();
        assert!(p.ids.is_empty() && p.name(1).is_none());
        assert_eq!(p.all_ids([3, 1].into_iter()), vec![1, 3]);
        // ids the built-in list does not know still show, after it
        assert_eq!(load(None, Lang::Ru).all_ids([60].into_iter()).last(), Some(&60));
    }
}
