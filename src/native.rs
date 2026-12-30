// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Ports that run the game as a PC program of its own (Darner Native and those built on it). There the
//! game's reports never reach libHttpClient: the port hears them in the engine and keeps them in its
//! `progress.txt`, the same format as ours. The mod only reads that file and patches nothing, since the
//! port fills the game's import slots itself while the mods are loading.
use crate::progress::Progress;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

/// The port's library, and where it keeps achievements: the variable that names its folder, and that
/// folder in `%LOCALAPPDATA%`. `None`: it keeps none the mod can read, but must not be patched either.
type Known = (&'static str, Option<(&'static str, &'static str)>);
const PORTS: [Known; 8] = [
    ("suspect_native.dll", Some(("SUSPECT_NATIVE_HOME", "suspect-native"))),
    ("bogdy_native.dll", Some(("BOGDY_HOME", "bogdy"))),
    ("darner_native.dll", Some(("DARNER_HOME", "darner"))),
    ("clancy_native.dll", Some(("CLANCY_HOME", "clancy"))),
    ("tequila_native.dll", None),
    ("hustler_game.dll", None),
    ("cointosser_native.dll", None),
    ("larpsandwich_native.dll", None),
];

#[derive(Clone)]
pub struct Port {
    pub library: &'static str,
    files: Vec<PathBuf>,
}

fn port(loaded: impl Fn(&str) -> bool, var: impl Fn(&str) -> Option<PathBuf>, local: &Path) -> Option<Port> {
    let (library, kept) = PORTS.into_iter().find(|p| loaded(p.0))?;
    let files = kept.map_or_else(Vec::new, |(home, folder)| {
        var(home).into_iter().chain([local.join(folder)]).map(|d| d.join("Achievements").join("progress.txt")).collect()
    });
    Some(Port { library, files })
}

/// The native port this process is, if it is one.
#[cfg(windows)]
pub fn find(var: impl Fn(&str) -> Option<PathBuf>, local: &Path) -> Option<Port> {
    use crate::win::{wide, GetModuleHandleW};
    port(|dll| !unsafe { GetModuleHandleW(wide(dll).as_ptr()) }.is_null(), var, local)
}

impl Port {
    /// What the log says of it at the start.
    pub fn about(&self) -> String {
        let what = if self.files.is_empty() {
            "it keeps no achievements the mod can read, so none will show"
        } else if self.read().is_none() {
            "no progress.txt yet; if it stays so, turn the port's own achievements on"
        } else {
            "reading achievements from its progress.txt"
        };
        format!("native port ({}): {what}; no hooks installed", self.library)
    }

    /// What the port has kept so far. Some versions ignore their folder variable, so the file written last counts.
    pub fn read(&self) -> Option<Progress> {
        let written = |p: &&PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let file = self.files.iter().filter(|p| written(p).is_some()).max_by_key(written)?;
        std::fs::read_to_string(file).ok().map(|t| Progress::from_text(&t))
    }

    /// Passes on what changes in the file from `seen` on, as the game's own reports are elsewhere.
    pub fn watch(&self, mut seen: Progress, tx: Sender<(u32, u32)>) {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let Some(now) = self.read() else { continue };
            for report in news(&seen, &now) {
                if tx.send(report).is_err() {
                    return;
                }
            }
            seen = now;
        }
    }
}

fn news(seen: &Progress, now: &Progress) -> Vec<(u32, u32)> {
    now.items.iter().filter(|(id, e)| e.pct > seen.get(**id).pct).map(|(id, e)| (*id, e.pct as u32)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_port_and_reads_the_file_written_last() {
        let root = std::env::temp_dir().join(format!("ach-native-{}", std::process::id()));
        let (home, local) = (root.join("home"), root.join("local"));
        assert!(port(|_| false, |_| None, &local).is_none());
        let p = port(|d| d == "bogdy_native.dll", |k| (k == "BOGDY_HOME").then(|| home.clone()), &local).unwrap();
        assert!(p.read().is_none());
        let write = |dir: &Path, text: &str| {
            let dir = dir.join("Achievements");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("progress.txt"), text).unwrap();
        };
        write(&local.join("bogdy"), "# id percent unlocked_unix\n1 100 1234\n");
        assert_eq!(p.read().unwrap().get(1).unlocked_at, 1234);
        std::thread::sleep(Duration::from_millis(50));
        write(&home, "2 40 0\n");
        assert_eq!(p.read().unwrap().get(2).pct, 40);
        assert_eq!(p.read().unwrap().get(1).pct, 0);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_port_without_achievements_is_known_but_read_nowhere() {
        let p = port(|d| d == "hustler_game.dll", |_| None, Path::new("nowhere")).unwrap();
        assert!(p.files.is_empty() && p.read().is_none());
        assert!(p.about().contains("none will show"));
    }

    #[test]
    fn passes_on_only_what_grew() {
        let seen = Progress::from_text("1 100 1234\n2 40 0\n");
        let now = Progress::from_text("1 100 1234\n2 100 1300\n3 5 0\n");
        assert_eq!(news(&seen, &now), [(2, 100), (3, 5)]);
        assert!(news(&now, &now).is_empty());
    }
}
