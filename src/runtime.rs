// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! In the game: paths, settings, the hook, larp's own record, and the windows over the game.
use crate::config::{self, Config, Theme};
use crate::settings;
use crate::skin;
use crate::gfx::{Canvas, Image};
use crate::i18n::{self, Lang};
use crate::input::{self, Device, Pads, DOWN, LB, LEFT, RB, RIGHT, UP};
use crate::pack::{self, Pack};
use crate::progress::{self, Progress};
use crate::ui::{self, Filter, ListState};
use crate::win::*;
use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
static TX: OnceLock<Mutex<Sender<(u32, u32)>>> = OnceLock::new();

pub fn log(line: &str) {
    if let Ok(mut g) = LOG.lock() {
        if let Some(f) = g.as_mut() {
            let _ = writeln!(f, "[{}] {line}", now());
        }
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn local() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into()))
}

/// A path variable read the way larp reads `LARP_DATA_DIR`: spaces, then quotes, then spaces trimmed;
/// empty means unset; a relative path is kept as it is.
fn env_path(v: Option<&str>) -> Option<PathBuf> {
    let v = v?.trim().trim_matches('"').trim();
    (!v.is_empty()).then(|| PathBuf::from(v))
}

/// Where the data lives and why: `ACH_DIR` (tests), else beside larp's own saves in `LARP_DATA_DIR`,
/// else `%LOCALAPPDATA%\larp\achievements` (where larp itself falls back to when it is unset).
fn pick_dir(ach: Option<&str>, larp_data: Option<&str>, local: &Path) -> (PathBuf, &'static str) {
    if let Some(d) = ach {
        return (PathBuf::from(d), "ACH_DIR");
    }
    match env_path(larp_data) {
        Some(d) => (d.join("achievements"), "LARP_DATA_DIR"),
        None => (local.join("larp").join("achievements"), "LARP_DATA_DIR not set"),
    }
}

/// Where the game keeps its saves: larp's data folder, then the default ones of larp and VIctory.
fn save_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = ["LARP_DATA_DIR", "BOGDY_DATA_DIR", "DARNER_DATA_DIR", "VICTORY_DATA_DIR", "JAXE_DATA_DIR", "SUSPECT_DATA_DIR", "SUSPECT_NATIVE_DATA_DIR"].iter().filter_map(|k| env_path(std::env::var(k).ok().as_deref())).collect();
    // where larp, Vodka, bogdy and JustCity keep data when no variable is set
    roots.extend([local().join("larp").join("data"), local().join("bogdy").join("data"), local().join("JustCity").join("data"), local().join("victory"),
        local().join("Suspect").join("data"), local().join("suspect-native").join("data"), local().join("darner").join("data")]);
    roots.extend(["SUSPECT_NATIVE_HOME", "BOGDY_HOME", "DARNER_HOME"].iter().filter_map(|k| env_path(std::env::var(k).ok().as_deref())).map(|d| d.join("data")));
    roots.into_iter().map(|d| d.join("7952987A").join("saves")).collect()
}

pub fn data_dir() -> PathBuf {
    let var = |k| std::env::var(k).ok();
    pick_dir(var("ACH_DIR").as_deref(), var("LARP_DATA_DIR").as_deref(), &local()).0
}

/// Moves data over once into a folder that has no progress yet, from the first older folder that has:
/// 2.0's `%LOCALAPPDATA%\larp\achievements`, then v1's `%LOCALAPPDATA%\victory\Achievements`.
/// Copies `progress.txt`, `config.ini` and own icons; the old folder stays as it was.
fn migrate(dir: &Path, local: &Path) -> Option<PathBuf> {
    if dir.join("progress.txt").exists() {
        return None;
    }
    let olds = [local.join("larp").join("achievements"), local.join("victory").join("Achievements")];
    let old = olds.into_iter().find(|o| o != dir && o.join("progress.txt").exists())?;
    let _ = std::fs::create_dir_all(dir.join("icons"));
    for f in ["config.ini", "progress.txt"] {
        if old.join(f).exists() && !dir.join(f).exists() {
            let _ = std::fs::copy(old.join(f), dir.join(f));
        }
    }
    for e in std::fs::read_dir(old.join("icons")).into_iter().flatten().flatten() {
        let _ = std::fs::copy(e.path(), dir.join("icons").join(e.file_name()));
    }
    Some(old)
}

fn read_text(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    if b.starts_with(&[0xff, 0xfe]) {
        let u: Vec<u16> = b[2..].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        return String::from_utf16(&u).ok();
    }
    Some(String::from_utf8_lossy(&b).into_owned())
}

fn language(cfg: &Config) -> Lang {
    i18n::choose(Some(&cfg.language), &ui_languages())
}

// ---- windows over the game ----

static mut OURS: [usize; 2] = [0; 2];

/// Set only while the mod itself places its windows.
static MOVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

unsafe extern "system" fn wndproc(h: HANDLE, m: u32, w: usize, l: isize) -> isize {
    // WM_WINDOWPOSCHANGING: some ports (bogdy with stretch) move every window of the game to the corner;
    // ours refuse any move but their own (SWP_NOMOVE in WINDOWPOS.flags, at +32 on x64)
    if m == 0x46 && l != 0 && !MOVING.load(std::sync::atomic::Ordering::Relaxed) {
        *((l as *mut u8).add(32) as *mut u32) |= 0x2;
    }
    DefWindowProcW(h, m, w, l)
}

const GWL_EXSTYLE: i32 = -20;

/// Another mod's overlay over the game (ViceHook's, for one): click-through or a tool window, as
/// big as the game and above it, so it would win the size contest and the game would never seem
/// focused.
fn overlay(ex_style: u32) -> bool {
    const WS_EX_TRANSPARENT: u32 = 0x20;
    const WS_EX_TOOLWINDOW: u32 = 0x80;
    ex_style & (WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW) != 0
}

unsafe extern "system" fn pick(h: HANDLE, best: isize) -> i32 {
    let best = &mut *(best as *mut (HANDLE, i64));
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid != GetCurrentProcessId()
        || IsWindowVisible(h) == 0
        || (*std::ptr::addr_of!(OURS)).contains(&(h as usize))
        || overlay(GetWindowLongW(h, GWL_EXSTYLE) as u32)
    {
        return 1;
    }
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
    if area > best.1 {
        *best = (h, area);
    }
    1
}

fn game_window() -> HANDLE {
    let mut best: (HANDLE, i64) = (std::ptr::null_mut(), 0);
    unsafe { EnumWindows(pick, &mut best as *mut _ as isize) };
    best.0
}

unsafe extern "system" fn collect(h: HANDLE, out: isize) -> i32 {
    let out = &mut *(out as *mut Vec<HANDLE>);
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid == GetCurrentProcessId()
        && IsWindowVisible(h) != 0
        && !(*std::ptr::addr_of!(OURS)).contains(&(h as usize))
        && overlay(GetWindowLongW(h, GWL_EXSTYLE) as u32)
    {
        out.push(h);
    }
    1
}

/// Other mods' overlays shown over the game now (ViceHook's, with Kerosene's crosshair on).
fn overlays() -> Vec<HANDLE> {
    let mut out = Vec::new();
    unsafe { EnumWindows(collect, &mut out as *mut _ as isize) };
    out
}

/// While the list is open, other mods' overlays are put away: two windows that both stay on top
/// take turns, and the crosshair blinks over the list. Async, as their threads may not answer.
/// ViceHook shows its overlay again only after hiding it itself, so it stays away until put back.
fn hide(windows: &[HANDLE]) {
    for h in windows {
        unsafe { ShowWindowAsync(*h, 0) };
    }
}

fn put_back(windows: &mut Vec<HANDLE>) {
    for h in windows.drain(..) {
        if unsafe { IsWindow(h) } != 0 {
            // shown, not activated
            unsafe { ShowWindowAsync(h, 8) };
        }
    }
}

/// The game window's client area in screen pixels.
fn client(h: HANDLE) -> Option<RECT> {
    unsafe {
        if h.is_null() || IsIconic(h) != 0 {
            return None;
        }
        let mut r = RECT::default();
        GetClientRect(h, &mut r);
        let mut p = POINT::default();
        ClientToScreen(h, &mut p);
        (r.bottom > 100 && r.right > 100).then(|| RECT { left: p.x, top: p.y, right: p.x + r.right, bottom: p.y + r.bottom })
    }
}

const TOPMOST: HANDLE = -1isize as HANDLE;

/// Shows `c` in the layered window `win` at (x, y) with opacity `alpha`.
fn present(win: HANDLE, after: HANDLE, c: &[u32], cw: usize, ch: usize, (x, y): (i32, i32), alpha: u8) {
    unsafe {
        MOVING.store(true, std::sync::atomic::Ordering::Relaxed);
        let bi = BITMAPINFOHEADER { size: 40, width: cw as i32, height: -(ch as i32), planes: 1, bit_count: 32, compression: 0,
            size_image: 0, xppm: 0, yppm: 0, clr_used: 0, clr_important: 0 };
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bi, 0, &mut bits, std::ptr::null_mut(), 0);
        if !bmp.is_null() && !bits.is_null() {
            std::ptr::copy_nonoverlapping(c.as_ptr(), bits as *mut u32, cw * ch);
            let old = SelectObject(dc, bmp);
            let blend = BLENDFUNCTION { op: 0, flags: 0, alpha, format: 1 };
            let pos = POINT { x, y };
            let size = SIZE { cx: cw as i32, cy: ch as i32 };
            let src = POINT::default();
            UpdateLayeredWindow(win, std::ptr::null_mut(), &pos, &size, dc, &src, 0, &blend, 2);
            // on top of the topmost windows (the toast is shown after the list, so it stays over it), no move/size/activate, show
            SetWindowPos(win, after, 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40);
            SelectObject(dc, old);
            DeleteObject(bmp);
        }
        DeleteDC(dc);
        MOVING.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

fn new_window(class: &[u16]) -> HANDLE {
    // layered | transparent (clicks pass through) | topmost | tool window | no activate
    unsafe {
        CreateWindowExW(0x80000 | 0x20 | 0x8 | 0x80 | 0x0800_0000, class.as_ptr(), class.as_ptr(), 0x8000_0000, 0, 0, 1, 1,
            std::ptr::null_mut(), std::ptr::null_mut(), GetModuleHandleW(std::ptr::null()), std::ptr::null_mut())
    }
}

/// The unlock sound of `theme` at `volume` (0 to 100), synthesised, as an in-memory WAV:
/// the mod's own rising bell notes, a soft low two-note pop for the Xbox theme, a bright single
/// ping for the PlayStation theme.
fn chime(theme: Theme, volume: u8) -> Vec<u16> {
    let rate = 44100u32;
    let n = (rate as f32 * 1.2) as usize;
    let gain = volume as f32 / 100.0;
    let mut pcm = Vec::with_capacity(n * 2);
    for i in 0..n {
        let t = i as f32 / rate as f32;
        let note = |start: f32, f: f32| {
            if t < start {
                return 0.0;
            }
            let u = t - start;
            let tau = std::f32::consts::TAU;
            match theme {
                Theme::Own => {
                    let env = (u / 0.005).min(1.0) * (-u / 0.32).exp();
                    env * ((tau * f * u).sin() + 0.35 * (tau * 2.0 * f * u).sin() + 0.12 * (tau * 3.01 * f * u).sin())
                }
                // round and short: a sine sliding up a little, with a soft body under it
                Theme::Xbox => {
                    let env = (u / 0.008).min(1.0) * (-u / 0.16).exp();
                    let glide = f * (1.0 + 0.06 * (1.0 - (-u / 0.03).exp()));
                    env * ((tau * glide * u).sin() + 0.25 * (tau * 0.5 * glide * u).sin())
                }
                // glassy and long
                Theme::PlayStation => {
                    let env = (u / 0.003).min(1.0) * (-u / 0.5).exp();
                    env * ((tau * f * u).sin() + 0.22 * (tau * 2.76 * f * u).sin() * (-u / 0.12).exp() + 0.1 * (tau * 5.4 * f * u).sin() * (-u / 0.05).exp())
                }
            }
        };
        let v = gain * match theme {
            Theme::Own => 0.2 * (note(0.0, 880.0) + note(0.12, 1318.5) + 0.6 * note(0.24, 1760.0)),
            Theme::Xbox => 0.3 * (note(0.0, 466.2) + 0.9 * note(0.085, 698.5)),
            Theme::PlayStation => 0.22 * (note(0.0, 1567.98) + 0.45 * note(0.06, 2349.3)),
        };
        pcm.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + pcm.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    for v in [1u16, 1u16] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * 2).to_le_bytes());
    for v in [2u16, 16u16] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    w.extend_from_slice(&pcm);
    w.chunks(2).map(|c| u16::from_le_bytes([c[0], *c.get(1).unwrap_or(&0)])).collect()
}

const TOAST_OUT: f32 = 0.45;

struct Icons {
    own: PathBuf,
    cache: HashMap<u32, Option<Image>>,
}

impl Icons {
    fn get(&mut self, pack: &Pack, id: u32) -> Option<&Image> {
        if !self.cache.contains_key(&id) {
            let img = pack.icon_path(&self.own, id).and_then(|p| crate::icons::load(&p));
            let img = img.or_else(|| crate::embedded::icon(id).and_then(crate::icons::load_bytes));
            self.cache.insert(id, img);
        }
        self.cache.get(&id).and_then(Option::as_ref)
    }
}

/// A toast on screen: what it shows, when it started, its scale; `px` is the last drawing.
struct Toast {
    sample: bool,
    sounded: bool,
    last_present: Option<(i32, i32, u8)>,
    id: u32,
    name: String,
    got: usize,
    total: usize,
    t0: Instant,
    s: f32,
    px: (Vec<u32>, usize, usize),
}

/// Where the toast goes in the game's client area `r`: its corner, `w` by `h`.
fn toast_xy(r: &RECT, w: usize, h: usize, cfg: &Config) -> (i32, i32) {
    let (col, row) = cfg.place.grid(cfg.theme);
    let (cw, ch) = (r.right - r.left, r.bottom - r.top);
    let mx = (cw as f32 * 0.025) as i32;
    let my = (ch as f32 * if row == 0 { 0.035 } else { 0.06 }) as i32;
    let x = match col {
        0 => r.left + mx,
        1 => r.left + (cw - w as i32) / 2,
        _ => r.right - w as i32 - mx,
    };
    let y = if row == 0 { r.top + my } else { r.bottom - h as i32 - my };
    (x, y)
}

/// The newest copy made by a reset, if any.
fn last_backup(dir: &Path) -> Option<PathBuf> {
    let mut b: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("progress.backup-") && n.ends_with(".txt")))
        .collect();
    b.sort();
    b.pop()
}

// Check the folder as well as loaded modules. A port can load Achievements first.
fn worldsmith_present() -> bool {
    let dir = own_dir();
    let bin = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from));
    ["worldsmith.dll", "worldsmith.asi", "worldsmith_core.dll"].iter().any(|name| {
        dir.as_ref().is_some_and(|d| d.join(name).is_file())
            || bin.as_ref().is_some_and(|d| d.join("mods").join(name).is_file() || d.join("plugins").join(name).is_file())
            || !unsafe { GetModuleHandleW(wide(name).as_ptr()) }.is_null()
    })
}

fn lmb_build(bin: &Path) -> bool {
    bin.parent().is_some_and(|root| root.join("lmb.toml").is_file())
        || read_text(&bin.join("BUILD.txt")).is_some_and(|s| s.starts_with("LarpMoreBetter "))
}

/// LMB mirrors its 54 base achievements as tab-separated id and percent.
/// Merge once, before live reports, without inventing unlock dates or touching the port's files.
fn import_lmb(progress: &mut Progress, text: &str) -> usize {
    let mut count = 0;
    for line in text.lines() {
        let Some((id, pct)) = line.split_once('\t') else { continue };
        let (Ok(id @ 1..=54), Ok(pct @ 1..=100)) = (id.parse::<u32>(), pct.parse::<u32>()) else { continue };
        if pct > progress.get(id).pct as u32 {
            progress.apply(id, pct, 1);
            count += 1;
        }
    }
    count
}

// The idle loop polls every 40 ms. The low bit can catch a shorter tap if another
// reader has not consumed it. Ignore stale taps on focus changes and never build
// a chord out of keys that were pressed at different times.
fn toggle_key(keys: config::Keys, same_focus: bool, read: impl Fn(u8) -> u16) -> bool {
    match keys {
        [vk, 0, 0] if vk != 0 => read(vk) & (if same_focus { 0x8001 } else { 0x8000 }) != 0,
        [0, 0, 0] => false,
        _ => keys.into_iter().filter(|k| *k != 0).all(|k| read(k) & 0x8000 != 0),
    }
}

fn ui(rx: Receiver<(u32, u32)>, dir: PathBuf, hook: bool, new_profile: bool, native: bool, kept: Option<Progress>) {
    crate::block::own_thread();
    let class = wide("LarpAchievements");
    let wc = WNDCLASSW { style: 0, wndproc, cls_extra: 0, wnd_extra: 0, instance: unsafe { GetModuleHandleW(std::ptr::null()) },
        icon: std::ptr::null_mut(), cursor: std::ptr::null_mut(), background: std::ptr::null_mut(), menu_name: std::ptr::null(),
        class_name: class.as_ptr() };
    unsafe { RegisterClassW(&wc) };
    let toast_win = new_window(&class);
    let list_win = new_window(&class);
    unsafe { OURS = [toast_win as usize, list_win as usize] };

    // settings
    let cfg_path = dir.join("config.ini");
    let mut cfg = read_text(&cfg_path).map(|t| config::parse(&t)).unwrap_or_default();
    let lmb = hook && std::env::current_exe().is_ok_and(|p| p.parent().is_some_and(lmb_build));
    if lmb {
        // LMB uses F11 for screenshots. Keep existing bindings on updates.
        if !cfg_path.exists() {
            cfg.key = [0x72, 0, 0]; // F3
        }
        log(&format!("LarpMoreBetter detected, list key: {}", config::key_name(cfg.key)));
    }
    let hold = hook && cfg.input_hold.unwrap_or_else(|| !native && !worldsmith_present());
    if hold {
        std::thread::spawn(|| crate::block::install(&log));
    } else if hook {
        log(if cfg.input_hold.is_none() && native {
            "native port: input hold off (auto), no input hooks installed"
        } else if cfg.input_hold.is_none() {
            "WorldSmith detected: input hold off (auto), no input hooks installed"
        } else {
            "input_hold = off: no input hooks installed"
        });
    }
    // written back so a file from an older version shows the new settings too
    let _ = std::fs::write(&cfg_path, config::to_text(&cfg));
    let mut lang = language(&cfg);
    let pack_dirs: Vec<PathBuf> =
        own_dir().map(|d| vec![d.join("achievements"), dir.join("pack")]).unwrap_or_else(|| vec![dir.join("pack")]);
    let pack_dir = pack::find(&pack_dirs);
    let mut pack = pack::load(pack_dir.as_deref(), lang);
    log(&format!(
        "language {}, theme {}, pack {}",
        lang.tag(),
        cfg.theme.tag(),
        pack_dir.as_ref().map_or_else(|| format!("built in ({} achievements)", pack.ids.len()), |d| format!("{} ({} achievements)", d.display(), pack.ids.len()))
    ));
    let mut icons = Icons { own: dir.join("icons"), cache: HashMap::new() };

    // progress
    let path = dir.join("progress.txt");
    let mut first_run = !path.exists();
    let mut progress = read_text(&path).map(|t| Progress::from_text(&t)).unwrap_or_default();
    if lmb && new_profile {
        let root = env_path(std::env::var("LARP_DATA_DIR").ok().as_deref())
            .unwrap_or_else(|| local().join("larp").join("data"));
        if let Some(text) = read_text(&root.join("7952987A").join("achievements.txt")) {
            let count = import_lmb(&mut progress, &text);
            if count > 0 {
                log(&format!("imported {count} entries from LarpMoreBetter"));
                if let Err(e) = progress::save(&path, &progress) {
                    log(&format!("could not save progress: {e}"));
                }
            }
        }
    }
    // what a native port has kept: taken in quietly, with its dates
    if let Some(kept) = kept {
        let before = progress.clone();
        progress.merge(&kept);
        if progress != before {
            if let Err(e) = progress::save(&path, &progress) {
                log(&format!("could not save progress: {e}"));
            }
        }
        first_run = false;
    }
    log(&format!("{} unlocked so far{}", progress.unlocked_among(&[]), if first_run { " (first run: importing quietly)" } else { "" }));
    let mut quiet_until: Option<Instant> = None;
    let mut sound = chime(cfg.theme, cfg.volume);

    let mut pads = Pads::start();
    let mut game: HANDLE = std::ptr::null_mut();
    let mut last_find = Instant::now() - Duration::from_secs(10);
    // achievements waiting for their toast; `None` is a sample shown after a setting changed
    let mut queue: VecDeque<Option<u32>> = VecDeque::new();
    let mut toast: Option<Toast> = None;
    let mut st = ListState {
        filter: Filter::All,
        page: 0,
        cursor: 0,
        reveal_hidden: cfg.reveal_hidden,
        key: config::key_name(cfg.key),
        device: Device::Keys,
        settings: Default::default(),
        hundred: Default::default(),
        motion: Default::default(),
    };
    let mut opened = Instant::now();
    let mut sel = 0usize;
    let mut note = String::new();
    let mut armed: Option<(settings::Item, Instant)> = None;
    // recording a new list key: what was pressed so far, whether the press that started it
    // was let go, when it started
    let mut capture: Option<(Vec<u8>, bool, Instant)> = None;
    // the same for the pad buttons: bits so far, let go, started
    let mut pad_capture: Option<(u16, bool, Instant)> = None;
    let mut list_open = false;
    // the list is up, and the other mods' overlays put away meanwhile
    let mut list_shown = false;
    let trace_ui = std::env::var("ACH_TRACE_UI").as_deref() == Ok("1");
    let mut last_rect = None;
    let mut list_at = (0, 0);
    let mut hidden: Vec<HANDLE> = Vec::new();
    // after closing, the game keeps seeing nothing until the closing press is let go
    let mut release_guard = false;
    let mut dirty = false;
    // toggle, close, PgUp, PgDn, Tab, left, up, right, down, Enter, Shift
    const VKS: [i32; 11] = [0, 0x1B, 0x21, 0x22, 0x09, 0x25, 0x26, 0x27, 0x28, 0x0D, 0x10];
    let mut prev_keys = [false; 11];
    let mut was_focused = false;
    let (mut prev_xbox, mut prev_ps) = (0u16, 0u16);
    // the checklist from the game's stats (`stats::live`) and when it was last asked for
    let mut live: HashMap<u32, f32> = HashMap::new();
    let mut live_read = Instant::now() - Duration::from_secs(10);

    loop {
        let frame = Instant::now();
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        if game.is_null() || last_find.elapsed() > Duration::from_secs(3) {
            game = game_window();
            last_find = Instant::now();
            if hold && !game.is_null() {
                crate::block::sdl(&log);
            }
            // one shown since (ViceHook's, when a plugin starts drawing) is put away too
            if hold && list_shown {
                let more: Vec<HANDLE> = overlays();
                hide(&more);
                hidden.extend(more);
            }
        }

        let mut changed = false;
        // what the game reported
        while let Ok((id, pct)) = rx.try_recv() {
            if first_run && quiet_until.is_none() {
                quiet_until = Some(Instant::now() + Duration::from_secs(90));
            }
            let before = progress.get(id);
            let newly = progress.apply(id, pct, now());
            changed |= progress.get(id) != before;
            let quiet = quiet_until.is_some_and(|t| Instant::now() < t);
            if newly {
                log(&format!("unlocked {id}{}", if quiet { " (import)" } else { "" }));
                if !quiet {
                    queue.push_back(Some(id));
                }
            }
        }
        if changed {
            if let Err(e) = progress::save(&path, &progress) {
                log(&format!("could not save progress: {e}"));
            }
            dirty = true;
        }

        if let Some(s) = crate::stats::live::take() {
            if !s.shares.is_empty() || !live.is_empty() {
                log(&format!("checklist from the game's stats: {} lines", s.shares.len()));
            }
            dirty |= live != s.shares || st.hundred.time != s.time;
            live = s.shares;
            st.hundred.time = s.time;
        }

        let rect = client(game);
        let bounds = rect.map(|r| (r.left, r.top, r.right, r.bottom));
        dirty |= last_rect != bounds;
        last_rect = bounds;
        let focused = !game.is_null() && unsafe { GetForegroundWindow() } == game;

        // input: the config key or pad buttons (LB+RB+down at first) open and close the list (L3+R3 is the game's,
        // LB+RB+View larp's menu). While it is open the game sees neither keys nor pad, so plain
        // buttons work: B / Esc close, LB RB / Tab change the tab, the d-pad and arrows move.
        let key = |vk: i32| unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000 != 0;
        let mut keys = [false; 11];
        for (i, vk) in VKS.iter().enumerate() {
            keys[i] = focused && if i == 0 {
                toggle_key(cfg.key, was_focused, |k| unsafe { GetAsyncKeyState(k as i32) } as u16)
            } else { key(*vk) };
        }
        was_focused = focused;
        let pressed = |i: usize| keys[i] && !prev_keys[i];
        let (xbox, ps) = if focused { pads.buttons() } else { (0, 0) };
        let b = xbox | ps;
        let prev_pad = prev_xbox | prev_ps;
        let down = |mask: u16| b & mask == mask && prev_pad & mask != mask;
        let combo = down(cfg.pad);
        let asked = TOGGLE.swap(false, std::sync::atomic::Ordering::Relaxed);
        let mut toggled = false;
        if let Some((got, armed_pad, t0)) = &mut pad_capture {
            let w = i18n::settings_words(lang);
            let ps = st.device == Device::PlayStation;
            let timed_out = t0.elapsed() > Duration::from_secs(10);
            if !*armed_pad {
                *armed_pad = b == 0;
            } else {
                let before = *got;
                for bit in (0..16).map(|i| 1u16 << i) {
                    if b & bit != 0 && got.count_ones() < 3 {
                        *got |= bit;
                    }
                }
                if *got != before {
                    note = format!("{}   {}", w.pad_press, config::pad_name(*got, ps));
                    dirty = true;
                }
                if b == 0 && *got != 0 {
                    if config::pad_taken(*got) {
                        note = w.pad_taken.to_string();
                    } else {
                        cfg.pad = *got;
                        let _ = std::fs::write(&cfg_path, config::to_text(&cfg));
                        log(&format!("pad buttons set to {}", config::pad_name(cfg.pad, false)));
                        note.clear();
                    }
                    pad_capture = None;
                    dirty = true;
                }
            }
            if pad_capture.is_some() && (timed_out || pressed(1)) {
                pad_capture = None;
                note.clear();
                dirty = true;
            }
            // the buttons being recorded do nothing else
            toggled = true;
        } else if let Some((got, armed_keys, _)) = &mut capture {
            let w = i18n::settings_words(lang);
            // every key but mouse buttons, IME keys, Win and the left/right copies of Ctrl Shift Alt
            let usable = |v: u8| !matches!(v, 0x01..=0x07 | 0x15..=0x1A | 0x5B | 0x5C | 0xA0..=0xA5 | 0xE5 | 0xE7 | 0xFF);
            let held: Vec<u8> = (0x08u8..=0xFE).filter(|v| usable(*v) && focused && key(*v as i32)).collect();
            if !*armed_keys {
                *armed_keys = held.is_empty();
            } else {
                let before = got.len();
                for v in held.iter() {
                    if !got.contains(v) && got.len() < 3 {
                        got.push(*v);
                    }
                }
                let mut k = [0u8; 3];
                k[..got.len()].copy_from_slice(got);
                let k = config::order(k);
                if got.len() != before {
                    note = format!("{}   {}", w.key_press, config::key_name(k));
                    dirty = true;
                }
                if held.is_empty() && !got.is_empty() {
                    if got.as_slice() == [0x1B] {
                        note.clear();
                    } else if config::key_taken(k) {
                        note = w.key_taken.to_string();
                    } else {
                        cfg.key = k;
                        let _ = std::fs::write(&cfg_path, config::to_text(&cfg));
                        st.key = config::key_name(k);
                        log(&format!("list key set to {}", st.key));
                        note.clear();
                    }
                    capture = None;
                    dirty = true;
                }
            }
            if capture.as_ref().is_some_and(|c| c.2.elapsed() > Duration::from_secs(10)) || down(input::B) {
                capture = None;
                note.clear();
                dirty = true;
            }
            // the keys being recorded do nothing else
            toggled = true;
        } else if pressed(0) || combo || asked || (list_open && (pressed(1) || down(input::B))) {
            list_open = !list_open;
            release_guard = !list_open;
            if list_open {
                opened = Instant::now();
                st.motion = Default::default();
            }
            toggled = true;
            armed = None;
            note.clear();
            dirty = true;
        }
        if list_open && !toggled {
            let lone = |m: u16, other: u16| down(m) && b & other == 0;
            let tab_dir = if (pressed(4) && keys[10]) || lone(LB, RB) {
                -1
            } else if pressed(4) || lone(RB, LB) {
                1
            } else {
                0
            };
            if tab_dir != 0 {
                st.filter = if tab_dir < 0 { st.filter.prev() } else { st.filter.next() };
                st.page = 0;
                st.cursor = 0;
                armed = None;
                note.clear();
                dirty = true;
            }
            let (left, right) = (pressed(5) || down(LEFT), pressed(7) || down(RIGHT));
            if st.filter == Filter::Settings {
                let (up, dn) = (pressed(6) || down(UP), pressed(8) || down(DOWN));
                let n = settings::ITEMS.len();
                if up || dn {
                    sel = if up { (sel + n - 1) % n } else { (sel + 1) % n };
                    armed = None;
                    note.clear();
                    dirty = true;
                }
                let item = settings::ITEMS[sel];
                // Enter / A flips a switch like a button
                let flip = matches!(item, settings::Item::Hidden | settings::Item::Sound) && (pressed(9) || down(input::A));
                if (left || right || flip) && settings::change(&mut cfg, item, if left { -1 } else { 1 }) {
                    let _ = std::fs::write(&cfg_path, config::to_text(&cfg));
                    log(&format!("setting changed: {item:?}"));
                    lang = language(&cfg);
                    if item == settings::Item::Language {
                        pack = pack::load(pack_dir.as_deref(), lang);
                    }
                    sound = chime(cfg.theme, cfg.volume);
                    st.reveal_hidden = cfg.reveal_hidden;
                    st.key = config::key_name(cfg.key);
                    if matches!(item, settings::Item::Theme | settings::Item::Place | settings::Item::Time | settings::Item::Size
                        | settings::Item::Sound | settings::Item::Volume)
                    {
                        // a sample, so the change shows (and sounds) at once
                        queue.retain(Option::is_some);
                        queue.push_front(None);
                        toast = None;
                    }
                    dirty = true;
                }
                if pressed(9) || down(input::A) {
                    let w = i18n::settings_words(lang);
                    match item {
                        settings::Item::TestNotification => {
                            // Restart a sample, but let an actual unlock finish first.
                            queue.retain(Option::is_some);
                            queue.push_front(None);
                            if toast.as_ref().is_some_and(|t| t.sample) {
                                toast = None;
                            }
                        }
                        settings::Item::Reset if armed.is_some_and(|(i, t)| i == item && t.elapsed() < Duration::from_secs(5)) => {
                            let stamp = now();
                            let copy = dir.join(format!("progress.backup-{stamp}.txt"));
                            // no copy, no reset
                            let copied = if path.exists() { std::fs::copy(&path, &copy).map(|_| ()) } else { Ok(()) };
                            if let Err(e) = copied {
                                log(&format!("could not copy progress, nothing reset: {e}"));
                                note = format!("{}: {e}", copy.display());
                            } else {
                                progress = Progress::new();
                                let _ = progress::save(&path, &progress);
                                // what the game sends next is the save's own progress: taken quietly
                                first_run = true;
                                quiet_until = None;
                                log(&format!("progress reset, copy in {}", copy.display()));
                                note = w.reset_done.to_string();
                            }
                            armed = None;
                        }
                        settings::Item::Reset => {
                            armed = Some((item, Instant::now()));
                            note = w.reset_ask.to_string();
                        }
                        settings::Item::Pad => {
                            pad_capture = Some((0, false, Instant::now()));
                            note = w.pad_press.to_string();
                        }
                        settings::Item::Key => {
                            capture = Some((Vec::new(), false, Instant::now()));
                            note = w.key_press.to_string();
                        }
                        settings::Item::Restore => {
                            match last_backup(&dir).and_then(|p| read_text(&p).map(|t| (p, t))) {
                                Some((p, t)) => {
                                    progress = Progress::from_text(&t);
                                    let _ = progress::save(&path, &progress);
                                    // what the game sends next and the copy lacks is old news: taken quietly
                                    first_run = true;
                                    quiet_until = None;
                                    log(&format!("progress brought back from {}", p.display()));
                                    note = w.restore_done.to_string();
                                }
                                None => note = w.restore_none.to_string(),
                            }
                            armed = None;
                        }
                        _ => {}
                    }
                    dirty = true;
                }
            } else {
                let count = ui::visible(&progress, &pack, st.filter).len();
                let dx = right as isize - left as isize;
                let dy = (pressed(8) || down(DOWN)) as isize - (pressed(6) || down(UP)) as isize;
                let pg = pressed(3) as isize - pressed(2) as isize;
                let per = skin::per_page(cfg.theme);
                let (count, delta) = if cfg.theme == Theme::Own {
                    let got = progress.items.values().filter(|e| e.unlocked()).count();
                    (count + ui::history_slots(st.filter, got), 0)
                } else {
                    (count, dy)
                };
                let pages = pg + dx;
                let (page, cursor) = ui::navigate(st.page, st.cursor, count, per, delta, pages);
                dirty |= (st.page, st.cursor) != (page, cursor);
                (st.page, st.cursor) = (page, cursor);
            }
        }
        // the footer follows the device used last
        let now_on = input::pressed_on(xbox & !prev_xbox, ps & !prev_ps)
            .or((0..10).any(pressed).then_some(Device::Keys))
            .unwrap_or(st.device);
        if now_on != st.device {
            st.device = now_on;
            dirty |= list_open;
        }
        if !list_open {
            capture = None;
            pad_capture = None;
        }
        prev_keys = keys;
        (prev_xbox, prev_ps) = (xbox, ps);

        // what the themes animate from
        let shown = (Some(st.filter), st.page, if st.filter == Filter::Settings { sel } else { st.cursor });
        let now = opened.elapsed().as_secs_f32();
        if list_open && shown != (st.motion.from_filter, st.motion.from_page, st.motion.from_sel) {
            if st.motion.from_filter.is_some() {
                // from this frame on, not the last one: else the first frame already shows half the move
                st.motion.changed_at = now;
            }
            (st.motion.from_filter, st.motion.from_page, st.motion.from_sel) = shown;
        }
        st.motion.clock = now;

        release_guard &= b != 0 || keys.iter().any(|k| *k);
        crate::block::set(hold && (list_open || release_guard) && focused);
        if hold && list_open && focused && !list_shown {
            hidden = overlays();
            hide(&hidden);
        } else if !(list_open && focused) && list_shown {
            put_back(&mut hidden);
        }
        list_shown = list_open && focused;

        // list
        match (list_open && focused, rect) {
            (true, Some(r)) if dirty || skin::list_animating(cfg.theme, &st) => {
                if dirty && live_read.elapsed() >= Duration::from_secs(2) {
                    crate::stats::live::request(&crate::saves::QUALIFIERS);
                    live_read = Instant::now();
                }
                if dirty && st.filter == Filter::Hundred {
                    let time = st.hundred.time;
                    st.hundred = match crate::saves::newest(&save_roots()) {
                        Some((p, title, t)) => ui::HundredView {
                            time, percent: Some(p),
                            live: false,
                            save: title,
                            when: i18n::date(lang, t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())),
                            goals: vec![],
                        },
                        None => ui::HundredView { time, ..Default::default() },
                    };
                    st.hundred.goals = crate::saves::checklist(&progress, lang, &live);
                    // the game's own total (qualifier 0) beats the newest save, which may not be the loaded one
                    if let Some(p) = live.get(&0) {
                        (st.hundred.percent, st.hundred.live) = (Some(*p), true);
                    }
                }
                let chh = (r.bottom - r.top) as f32;
                let s = skin::list_scale(cfg.theme, (r.right - r.left) as f32, chh, cfg.scale);
                st.settings = settings::view(&cfg, lang, sel, &note, st.device == Device::PlayStation);
                // icons first: the drawing borrows them
                for id in pack.all_ids(progress.items.keys().copied()) {
                    icons.get(&pack, id);
                }
                let cache = &icons.cache;
                let t_draw = Instant::now();
                let c: Canvas = skin::list(cfg.theme, lang, &pack, &progress, &|id| cache.get(&id).and_then(Option::as_ref), &st, s);
                let x = r.left + (r.right - r.left - c.w as i32) / 2;
                let y = r.top + (r.bottom - r.top - c.h as i32) / 2;
                // right under a toast on screen, so the list never covers it for a frame (it blinked)
                present(list_win, if toast.is_some() { toast_win } else { TOPMOST }, &c.bgra(), c.w, c.h, (x, y), 255);
                list_at = (x, y);
                if trace_ui && dirty {
                    let mut actual = RECT::default();
                    if unsafe { IsWindowVisible(list_win) != 0 && GetWindowRect(list_win, &mut actual) != 0 } {
                        log(&format!("list {:?} {}x{} at {},{} (target {x},{y})", st.filter,
                            actual.right - actual.left, actual.bottom - actual.top, actual.left, actual.top));
                    }
                }
                if let Some(tt) = &mut toast { tt.last_present = None; }
                // a new tab or page is drawn whole first (up to 0.2 s): its move starts once it shows
                if toggled {
                    opened = Instant::now();
                } else if st.motion.changed_at == now {
                    st.motion.changed_at += t_draw.elapsed().as_secs_f32();
                }
                dirty = false;
            }
            (true, Some(_)) => {
                // some ports (bogdy with stretch) move every window of the game to the corner: put the list back
                let mut w = RECT::default();
                if unsafe { GetWindowRect(list_win, &mut w) } != 0 && (w.left, w.top) != list_at {
                    MOVING.store(true, std::sync::atomic::Ordering::Relaxed);
                    unsafe { SetWindowPos(list_win, std::ptr::null_mut(), list_at.0, list_at.1, 0, 0, 0x1 | 0x4 | 0x10) };
                    MOVING.store(false, std::sync::atomic::Ordering::Relaxed);
                }
            }
            _ => {
                if list_open && !focused {
                    list_open = false;
                }
                unsafe { ShowWindow(list_win, 0) };
                dirty = true;
            }
        }

        // toast
        if toast.is_none() {
            if let (Some(next), Some(r)) = (queue.front().copied(), rect) {
                queue.pop_front();
                let all = pack.all_ids(progress.items.keys().copied());
                // the sample shows the last achievement unlocked, or the first one
                let id = next.or_else(|| progress.items.iter().filter(|(_, e)| e.unlocked()).max_by_key(|(_, e)| e.unlocked_at).map(|(id, _)| *id))
                    .or_else(|| all.iter().copied().find(|&id| !pack.is_hidden(id)))
                    .or_else(|| all.first().copied())
                    .unwrap_or(1);
                let s = (((r.bottom - r.top) as f32 / 1080.0) * cfg.scale).clamp(0.6, 2.0);
                let w = i18n::words(lang);
                let (name, _, _) = ui::label(w, &pack, &progress, id, next.is_some());
                let got = progress.unlocked_among(&all);
                toast = Some(Toast {
                    sounded: false, last_present: None, sample: next.is_none(), id, name, got,
                    total: all.len(), t0: Instant::now(), s, px: (Vec::new(), 0, 0),
                });
            }
        }
        let mut toast_moving = false;
        if let Some(tt) = &mut toast {
            let t = tt.t0.elapsed().as_secs_f32();
            let tin = skin::toast_in(cfg.theme);
            let hold = cfg.toast_seconds;
            // themes that unfold are drawn again while they come in
            toast_moving = tt.px.1 == 0 || skin::toast_live(cfg.theme, t / tin);
            if toast_moving {
                // A sample must keep both the artwork and title of an unearned secret private.
                let hidden = pack.is_hidden(tt.id);
                let masked = tt.sample && hidden && !progress.get(tt.id).unlocked();
                let icon = if masked { None } else { icons.get(&pack, tt.id) };
                let unlock = skin::Unlock { id: tt.id, hidden };
                let c = skin::toast(cfg.theme, lang, unlock, &tt.name, icon, tt.got, tt.total, tt.s, t / tin);
                tt.px = (c.bgra(), c.w, c.h);
            }
            toast_moving |= t >= tin + hold;
            let a = if t < tin {
                if cfg.theme == Theme::Xbox { 1.0 } else { t / tin }
            } else if t < tin + hold {
                1.0
            } else {
                1.0 - (t - tin - hold) / TOAST_OUT
            };
            match rect {
                Some(r) if t < tin + hold + TOAST_OUT => {
                    let (px, w, h) = (&tt.px.0, tt.px.1, tt.px.2);
                    let (mut x, mut y) = toast_xy(&r, w, h, &cfg);
                    let e = 1.0 - (1.0 - (t / tin).min(1.0)).powi(3);
                    match cfg.theme {
                        // rises in from below (or drops in at the top)
                        Theme::Own => {
                            let off = ((1.0 - e) * 26.0 * tt.s) as i32;
                            y += if cfg.place.grid(cfg.theme).1 == 0 { -off } else { off };
                        }
                        // slides in from the side it sits on
                        Theme::PlayStation => {
                            let off = ((1.0 - e) * 24.0 * tt.s) as i32;
                            x += if cfg.place.grid(cfg.theme).0 == 0 { -off } else { off };
                        }
                        Theme::Xbox => {}
                    }
                    let alpha = (a.clamp(0.0, 1.0) * 255.0) as u8;
                    if toast_moving || tt.last_present != Some((x, y, alpha)) {
                        present(toast_win, TOPMOST, px, w, h, (x, y), alpha);
                        tt.last_present = Some((x, y, alpha));
                    }
                    // Cue the synthesised notes on the flash, medal pop or sliding card.
                    let cue = match cfg.theme {
                        Theme::Own => 0.11,
                        Theme::Xbox => 0.065,
                        Theme::PlayStation => 0.09,
                    };
                    if !tt.sounded && t >= cue {
                        tt.sounded = true;
                        if trace_ui && unsafe { IsWindowVisible(toast_win) } != 0 {
                            log(if tt.sample { "test notification visible" } else { "unlock notification visible" });
                        }
                        if cfg.sound && cfg.volume > 0 {
                            unsafe { PlaySoundW(sound.as_ptr(), std::ptr::null_mut(), 0x4 | 0x1 | 0x2) };
                        }
                    }
                }
                _ => {
                    unsafe { ShowWindow(toast_win, 0) };
                    toast = None;
                }
            }
        }

        // 60 frames a second while something moves (drawing time counted in), otherwise 25
        let moving = toast_moving || (list_open && st.motion.moving());
        let frame_time = Duration::from_millis(if moving { 16 } else { 40 });
        std::thread::sleep(frame_time.saturating_sub(frame.elapsed()));
    }
}

/// Feeds a report as if the game had sent it (for trying the mod outside the game).
pub fn inject(id: u32, pct: u32) {
    if let Some(tx) = TX.get() {
        let _ = tx.lock().map(|t| t.send((id, pct)));
    }
}

/// Set by [`achievements_toggle_list`], taken by the window thread.
static TOGGLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// For other mods: opens the list, or closes it when it is open. Callable from any thread; returns at once.
#[no_mangle]
pub extern "system" fn achievements_toggle_list() {
    TOGGLE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Starts the mod: the hook in one thread, the windows in another.
pub fn start(hook: bool) {
    let var = |k| std::env::var(k).ok();
    let (dir, why) = pick_dir(var("ACH_DIR").as_deref(), var("LARP_DATA_DIR").as_deref(), &local());
    let _ = std::fs::create_dir_all(dir.join("icons"));
    *LOG.lock().unwrap() = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("achievements.log")).ok();
    log(&format!("Achievements {} by SumoNoir", env!("CARGO_PKG_VERSION")));
    log(&format!("data folder: {} ({why})", dir.display()));
    let new_profile = !dir.join("progress.txt").exists();
    if let Some(old) = migrate(&dir, &local()) {
        log(&format!("moved progress, settings and own icons over from {}", old.display()));
    }
    let (tx, rx) = channel();
    let _ = TX.set(Mutex::new(tx.clone()));
    let port = hook.then(|| crate::native::find(|k| env_path(std::env::var(k).ok().as_deref()), &local())).flatten();
    let native = port.is_some();
    let kept = port.as_ref().and_then(|p| p.read());
    if let Some(port) = port {
        log(&format!("native port ({}): reading achievements from its progress.txt, no hooks installed", port.library));
        let seen = kept.clone().unwrap_or_default();
        std::thread::spawn(move || port.watch(seen, tx));
    } else if hook {
        std::thread::spawn(move || crate::hook::install(tx, &log));
    }
    std::thread::spawn(move || ui(rx, dir, hook, new_profile, native, kept));
}

#[no_mangle]
extern "system" fn DllMain(_h: *mut c_void, reason: u32, _r: *mut c_void) -> i32 {
    if reason == 1 {
        start(true);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_taps_only_toggle_single_keys_while_focused() {
        let f11 = [0x7A, 0, 0];
        assert!(toggle_key(f11, true, |_| 1));
        assert!(!toggle_key(f11, false, |_| 1));
        assert!(toggle_key(f11, false, |_| 0x8000));
        let chord = [0x11, 0x7A, 0];
        assert!(!toggle_key(chord, true, |k| if k == 0x11 { 0x8000 } else { 1 }));
        assert!(toggle_key(chord, true, |_| 0x8000));
    }

    #[test]
    fn imports_only_valid_lmb_rows_and_keeps_existing_progress() {
        let mut p = Progress::from_text("2 100 1234\n3 65 0\n");
        let rows = "1\t100\r\n2\t100\n3\t20\n54\t42\n0\t1\n55\t100\n4\t101\n5\t0\n6\t1\t2\nbad";
        assert_eq!(import_lmb(&mut p, rows), 2);
        assert_eq!(import_lmb(&mut p, rows), 0);
        assert_eq!(p.to_text(), "# id percent unlocked_unix\n1 100 1\n2 100 1234\n3 65 0\n54 42 0\n");
        assert!(skin::status(Lang::En, &p, 1, false).is_empty());
    }

    #[test]
    fn reads_larp_data_dir_like_larp() {
        assert_eq!(env_path(None), None);
        for empty in ["", "   ", "\"\"", "\"  \"", " \" \" "] {
            assert_eq!(env_path(Some(empty)), None, "{empty:?}");
        }
        assert_eq!(env_path(Some(r#" "D:\Larp\data" "#)), Some(PathBuf::from(r"D:\Larp\data")));
        assert_eq!(env_path(Some(r"..\data")), Some(PathBuf::from(r"..\data")));
    }

    #[test]
    fn skips_overlays_when_looking_for_the_game() {
        // a plain game window (WS_OVERLAPPEDWINDOW's extended styles), a click-through layered overlay, a tool window
        assert!(!overlay(0x100));
        assert!(overlay(0x8_0000 | 0x20 | 0x8));
        assert!(overlay(0x80));
    }

    #[test]
    fn picks_the_folder() {
        let local = Path::new(r"C:\Users\u\AppData\Local");
        assert_eq!(pick_dir(Some(r"C:\t"), Some(r"D:\Larp\data"), local), (PathBuf::from(r"C:\t"), "ACH_DIR"));
        assert_eq!(pick_dir(None, Some(r"D:\Larp\data"), local), (PathBuf::from(r"D:\Larp\data\achievements"), "LARP_DATA_DIR"));
        assert_eq!(pick_dir(None, Some(" \" \" "), local), (local.join(r"larp\achievements"), "LARP_DATA_DIR not set"));
        assert_eq!(pick_dir(None, None, local), (local.join(r"larp\achievements"), "LARP_DATA_DIR not set"));
    }

    #[test]
    fn moves_data_over_once() {
        let root = std::env::temp_dir().join(format!("ach-migrate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (app, v1, new) = (root.join(r"larp\achievements"), root.join(r"victory\Achievements"), root.join(r"Larp\data\achievements"));
        let put = |d: &Path, f: &str, t: &str| {
            std::fs::create_dir_all(d.join("icons")).unwrap();
            std::fs::write(d.join(f), t).unwrap();
        };
        // v1 only: it moves into the new folder
        put(&v1, "progress.txt", "v1");
        assert_eq!(migrate(&new, &root), Some(v1.clone()));
        assert_eq!(std::fs::read_to_string(new.join("progress.txt")).unwrap(), "v1");
        // the new folder has progress now: nothing moves again
        put(&app, "progress.txt", "2.0");
        assert_eq!(migrate(&new, &root), None);
        // 2.0's folder wins over v1, settings and icons come along, the old files stay
        std::fs::remove_dir_all(&new).unwrap();
        put(&app, "config.ini", "key = F11");
        put(&app, r"icons\5.png", "png");
        assert_eq!(migrate(&new, &root), Some(app.clone()));
        assert_eq!(std::fs::read_to_string(new.join("progress.txt")).unwrap(), "2.0");
        assert!(new.join("config.ini").exists() && new.join(r"icons\5.png").exists());
        assert!(app.join("progress.txt").exists());
        // the AppData folder itself never moves into itself
        assert_eq!(migrate(&app, &root), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
