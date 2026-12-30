// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Achievement progress: what the game reported, kept per id, and the files it lives in.
//!
//! The game reports progress itself, in the body of each `progressUpdate` request it sends to
//! the achievements service: `{"action":"progressUpdate",...,"achievements":[{"id":"7","percentComplete":100}]}`.
//! Progress only goes up; an achievement is unlocked the first time it reaches 100 %.
use std::collections::BTreeMap;
use std::path::Path;

/// The highest id kept; a title has tens of achievements.
pub const MAX_ID: u32 = 4096;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Entry {
    pub pct: u8,
    /// Unix seconds of the unlock, 0 while locked.
    pub unlocked_at: u64,
}

impl Entry {
    pub fn unlocked(&self) -> bool {
        self.unlocked_at != 0
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Progress {
    pub items: BTreeMap<u32, Entry>,
}

impl Progress {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, id: u32) -> Entry {
        self.items.get(&id).copied().unwrap_or_default()
    }

    /// Applies one report; true when it unlocks the achievement for the first time.
    pub fn apply(&mut self, id: u32, pct: u32, now: u64) -> bool {
        if id == 0 || id > MAX_ID {
            return false;
        }
        let pct = pct.min(100) as u8;
        let e = self.items.entry(id).or_default();
        if pct > e.pct {
            e.pct = pct;
        }
        if pct == 100 && e.unlocked_at == 0 {
            e.unlocked_at = now.max(1);
            return true;
        }
        false
    }

    /// Takes over what another record has further, with its dates.
    pub fn merge(&mut self, other: &Progress) {
        for (id, o) in &other.items {
            let e = self.items.entry(*id).or_default();
            e.pct = e.pct.max(o.pct);
            if !e.unlocked() {
                e.unlocked_at = o.unlocked_at;
            }
        }
    }

    /// Unlocked count among `ids` (or among all kept ids when `ids` is empty).
    pub fn unlocked_among(&self, ids: &[u32]) -> usize {
        if ids.is_empty() {
            self.items.values().filter(|e| e.unlocked()).count()
        } else {
            ids.iter().filter(|id| self.get(**id).unlocked()).count()
        }
    }

    /// `id percent unlocked_unix`, one line per achievement with any progress.
    pub fn to_text(&self) -> String {
        let mut s = String::from("# id percent unlocked_unix\n");
        for (id, e) in &self.items {
            if e.pct > 0 || e.unlocked() {
                s += &format!("{id} {} {}\n", e.pct, e.unlocked_at);
            }
        }
        s
    }

    /// Reads [`to_text`]'s format (v1 files too: the format did not change). Lines it does not
    /// understand are skipped.
    pub fn from_text(t: &str) -> Self {
        let mut p = Progress::new();
        for line in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let v: Vec<u64> = line.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            let (id, pct, at) = match v[..] {
                [id, pct, at] => (id, pct, at),
                [id, pct] => (id, pct, 0),
                _ => continue,
            };
            if id == 0 || id > MAX_ID as u64 {
                continue;
            }
            let pct = pct.min(100) as u8;
            let at = if pct == 100 && at == 0 { 1 } else { at };
            p.items.insert(id as u32, Entry { pct, unlocked_at: at });
        }
        p
    }

}

/// The (id, percent) pairs of a `progressUpdate` body; empty for any other body.
pub fn parse_update(body: &[u8]) -> Vec<(u32, u32)> {
    let Ok(s) = std::str::from_utf8(body.strip_suffix(b"\0").unwrap_or(body)) else { return Vec::new() };
    if !s.contains("\"progressUpdate\"") {
        return Vec::new();
    }
    let Some(start) = s.find("\"achievements\"") else { return Vec::new() };
    let mut out = Vec::new();
    // each item is an object; read its own "id" and "percentComplete", in either order
    let mut rest = &s[start..];
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else { break };
        let item = &rest[open + 1..open + close];
        if let (Some(id), Some(pct)) = (number_of(item, "\"id\""), number_of(item, "\"percentComplete\"")) {
            if (1..=MAX_ID).contains(&id) {
                out.push((id, pct.min(100)));
            }
        }
        rest = &rest[open + close + 1..];
    }
    out
}

/// The number after `key` in a flat JSON object's text: `"key": 12` or `"key":"12"`.
fn number_of(item: &str, key: &str) -> Option<u32> {
    let at = item.find(key)? + key.len();
    let s = item[at..].trim_start();
    let s = s.strip_prefix(':')?.trim_start();
    let s = s.strip_prefix('"').unwrap_or(s);
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    s[..end].parse().ok()
}

/// Writes beside, then renames over, so a crash never leaves half a file.
pub fn save(path: &Path, p: &Progress) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, p.to_text())?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_body_the_game_sends() {
        let b = br#"{"action":"progressUpdate","serviceConfigId":"x","titleId":1,"userId":"2","achievements":[{"id":"34","percentComplete":74}]}"#;
        assert_eq!(parse_update(b), vec![(34, 74)]);
        let two = br#"{"action":"progressUpdate","achievements":[{"id":"1","percentComplete":100},{"percentComplete": 3, "id": 50}]}"#;
        assert_eq!(parse_update(two), vec![(1, 100), (50, 3)]);
        assert_eq!(parse_update(b"{\"action\":\"progressUpdate\",\"achievements\":[{\"id\":\"2\",\"percentComplete\":250}]}\0"), vec![(2, 100)]);
    }

    #[test]
    fn ignores_other_bodies() {
        assert!(parse_update(br#"{"id":"1","percentComplete":100}"#).is_empty());
        assert!(parse_update(br#"{"action":"other","achievements":[{"id":"1","percentComplete":100}]}"#).is_empty());
        assert!(parse_update(&[0xff, 0xfe, 0x00]).is_empty());
        assert!(parse_update(br#"{"action":"progressUpdate","achievements":[{"id":"0","percentComplete":100},{"id":"x"}]}"#).is_empty());
    }

    #[test]
    fn unlocks_once_and_keeps_the_highest() {
        let mut p = Progress::new();
        assert!(!p.apply(34, 73, 5));
        assert!(!p.apply(34, 10, 6));
        assert_eq!(p.get(34).pct, 73);
        assert!(p.apply(50, 100, 7));
        assert!(!p.apply(50, 100, 8));
        assert_eq!(p.get(50).unlocked_at, 7);
        assert!(!p.apply(0, 100, 8));
        assert_eq!(p.unlocked_among(&[]), 1);
        assert_eq!(p.unlocked_among(&[34, 50, 51]), 1);
    }

    #[test]
    fn file_round_trip_and_v1_files() {
        let mut p = Progress::new();
        p.apply(3, 40, 1);
        p.apply(9, 100, 1_765_000_000);
        assert_eq!(Progress::from_text(&p.to_text()), p);
        // v1 wrote the same three columns; a hand-written line with two still reads
        let v1 = "# id percent unlocked_unix\n1 100 1765000000\n13 27 0\n\nrubbish\n7 100\n";
        let q = Progress::from_text(v1);
        assert_eq!(q.get(1), Entry { pct: 100, unlocked_at: 1_765_000_000 });
        assert_eq!(q.get(13).pct, 27);
        assert!(q.get(7).unlocked());
    }

    #[test]
    fn saves_atomically() {
        let dir = std::env::temp_dir().join(format!("ach-save-{}", std::process::id()));
        let path = dir.join("progress.txt");
        let mut p = Progress::new();
        p.apply(5, 100, 42);
        save(&path, &p).unwrap();
        assert_eq!(Progress::from_text(&std::fs::read_to_string(&path).unwrap()), p);
        assert!(!path.with_extension("tmp").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
