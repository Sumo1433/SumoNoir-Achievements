// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Reading what the game reports: the two libHttpClient calls that set a request's body pass
//! through the mod on their way to libHttpClient, unchanged.
//!
//! The slots are found by name in the game's import table, so the mod is not tied to one build
//! of the game. The mod works only straight with libHttpClient: when a slot already leads
//! somewhere else (another mod), it stays off and says so in its log.
use crate::pe;
use crate::progress::parse_update;
use crate::win::*;
use std::ffi::{c_char, c_void};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const DLL: &str = "libHttpClient.GDK.dll";
pub const NAMES: [&str; 2] = ["HCHttpCallRequestSetRequestBodyBytes", "HCHttpCallRequestSetRequestBodyString"];
const MAX_BODY: usize = 64 * 1024;

static NEXT_BYTES: AtomicUsize = AtomicUsize::new(0);
static NEXT_STRING: AtomicUsize = AtomicUsize::new(0);
static SINK: OnceLock<Mutex<Sender<(u32, u32)>>> = OnceLock::new();

fn observe(body: &[u8]) {
    if body.len() > MAX_BODY || !body.windows(14).any(|w| w == b"progressUpdate") {
        return;
    }
    if let Some(tx) = SINK.get() {
        if let Ok(tx) = tx.lock() {
            for u in parse_update(body) {
                let _ = tx.send(u);
            }
        }
    }
}

unsafe extern "system" fn set_body_bytes(call: *mut c_void, body: *const u8, size: u32) -> i32 {
    if !body.is_null() && size > 0 && size as usize <= MAX_BODY {
        observe(std::slice::from_raw_parts(body, size as usize));
    }
    let next: unsafe extern "system" fn(*mut c_void, *const u8, u32) -> i32 = std::mem::transmute(NEXT_BYTES.load(Ordering::Acquire));
    next(call, body, size)
}

unsafe extern "system" fn set_body_string(call: *mut c_void, body: *const c_char) -> i32 {
    if !body.is_null() {
        let p = body as *const u8;
        // bounded: a body longer than MAX_BODY is not an achievements update
        if let Some(len) = (0..=MAX_BODY).find(|&i| *p.add(i) == 0) {
            observe(std::slice::from_raw_parts(p, len));
        }
    }
    let next: unsafe extern "system" fn(*mut c_void, *const c_char) -> i32 = std::mem::transmute(NEXT_STRING.load(Ordering::Acquire));
    next(call, body)
}

pub(crate) struct Module {
    pub base: usize,
    pub name: String,
    pub path: PathBuf,
}

pub(crate) fn modules() -> Vec<Module> {
    let mut handles = vec![std::ptr::null_mut::<c_void>(); 2048];
    let mut needed = 0u32;
    let mut out = Vec::new();
    unsafe {
        let me = GetCurrentProcess();
        if K32EnumProcessModules(me, handles.as_mut_ptr(), (handles.len() * 8) as u32, &mut needed) == 0 {
            return out;
        }
        for &h in &handles[..(needed as usize / 8).min(handles.len())] {
            let mut name = [0u16; 260];
            let n = K32GetModuleBaseNameW(me, h, name.as_mut_ptr(), 260) as usize;
            let mut path = vec![0u16; 1024];
            let pn = GetModuleFileNameW(h, path.as_mut_ptr(), 1024) as usize;
            out.push(Module {
                base: h as usize,
                name: String::from_utf16_lossy(&name[..n]),
                path: PathBuf::from(String::from_utf16_lossy(&path[..pn])),
            });
        }
    }
    out
}

/// The game module and its two slots: larp's mapped image first, then any module that
/// imports libHttpClient by these names.
/// `checked` holds files already read from disk without a match, so the wait loop reads each once.
fn find_slots(log: &dyn Fn(&str), checked: &mut HashSet<PathBuf>) -> Option<(Module, [usize; 2])> {
    let mut mods = modules();
    let rank = |m: &Module| {
        let n = m.name.to_ascii_lowercase();
        let system = m.path.to_string_lossy().to_ascii_lowercase().contains("\\windows\\");
        // larp and its forks map the game as larp-image-…, bogdy as bogdy-image-…
        if n.contains("-image-") {
            0
        } else if n.starts_with("game_") || n.ends_with(".exe") {
            1
        } else if system {
            3
        } else {
            2
        }
    };
    mods.sort_by_key(rank);
    for m in mods {
        let lower = m.name.to_ascii_lowercase();
        if lower.starts_with("libhttpclient") || rank(&m) == 3 {
            continue;
        }
        let base = m.base;
        let mem = move |rva: u32, len: usize| read_memory(base + rva as usize, len);
        let slots = pe::import_slots(&mem, DLL, &NAMES).or_else(|| {
            if checked.contains(&m.path) {
                return None;
            }
            let bytes = std::fs::read(&m.path).ok()?;
            let found = pe::import_slots(&pe::file_reader(&bytes), DLL, &NAMES);
            if found.is_none() {
                checked.insert(m.path.clone());
            }
            found
        });
        if let Some([Some(a), Some(b)]) = slots.as_deref().map(|s| [s[0], s[1]]) {
            log(&format!("{} imports {DLL} (slots +{a:#x}, +{b:#x})", m.name));
            return Some((m, [base + a as usize, base + b as usize]));
        }
    }
    from_game_file(log, checked)
}

/// larp maps the game at its own RVAs: when the mapped image's headers cannot be read, the
/// game's executable on disk (in `LARP_GAME_DIR`, `BOGDY_GAME_DIR`, `VICTORY_GAME_DIR`, the command line or the current folder) gives the same slots.
fn from_game_file(log: &dyn Fn(&str), checked: &mut HashSet<PathBuf>) -> Option<(Module, [usize; 2])> {
    let image = modules().into_iter().find(|m| m.name.to_ascii_lowercase().contains("-image-"))?;
    let var = |k| std::env::var_os(k).map(PathBuf::from);
    // `run <game.exe>`: the folder of the game named on the command line, for launchers that set no variable
    let named = std::env::args_os().skip(1).map(PathBuf::from).find(|p| p.is_file()).and_then(|p| p.parent().map(PathBuf::from));
    let dirs = [var("LARP_GAME_DIR"), var("SUSPECT_GAME_DIR"), var("BOGDY_GAME_DIR"), var("VICTORY_GAME_DIR"), named, std::env::current_dir().ok()];
    for dir in dirs.into_iter().flatten() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = e.path();
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) || checked.contains(&p) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&p) else { continue };
            let reader = pe::file_reader(&bytes);
            let found = pe::import_slots(&reader, DLL, &NAMES);
            if found.is_none() {
                checked.insert(p.clone());
            }
            if let Some([Some(a), Some(b)]) = found.as_deref().map(|s| [s[0], s[1]]) {
                log(&format!("{} imports {DLL} (slots +{a:#x}, +{b:#x}), mapped as {}", p.display(), image.name));
                let base = image.base;
                return Some((image, [base + a as usize, base + b as usize]));
            }
        }
    }
    None
}

/// What a slot leads to: libHttpClient's own export, or something else (another mod).
pub(crate) fn target_is_export(addr: usize, name: &str) -> bool {
    let Some(r) = region(addr) else { return false };
    let base = r.allocation_base;
    let mem = move |rva: u32, len: usize| read_memory(base + rva as usize, len);
    pe::export_rva(&mem, name).is_some_and(|rva| base + rva as usize == addr)
}

pub(crate) unsafe fn swap(slot: usize, hook: usize) -> Option<usize> {
    let p = slot as *mut usize;
    let mut old = 0u32;
    if VirtualProtect(p.cast(), 8, 0x04, &mut old) == 0 {
        return None;
    }
    let prev = p.read_volatile();
    p.write_volatile(hook);
    VirtualProtect(p.cast(), 8, old, &mut old);
    FlushInstructionCache(GetCurrentProcess(), p.cast(), 8);
    Some(prev)
}

/// Waits for the game to load and its imports to be bound, then takes the two slots.
pub fn install(tx: Sender<(u32, u32)>, log: &dyn Fn(&str)) {
    let _ = SINK.set(Mutex::new(tx));
    let started = Instant::now();
    let mut tried = 0u32;
    let mut checked = HashSet::new();
    let (module, slots) = loop {
        if let Some(found) = find_slots(log, &mut checked) {
            break found;
        }
        tried += 1;
        if started.elapsed() > Duration::from_secs(600) {
            log(&format!("no module imports {DLL}: not a game this mod knows, nothing changed"));
            return;
        }
        std::thread::sleep(Duration::from_millis(if tried < 50 { 200 } else { 1000 }));
    };
    // bound: both slots lead to code outside the game module
    let bound = |a: usize| {
        let v = unsafe { (a as *const usize).read_volatile() };
        executable(v) && region(v).is_some_and(|r| r.allocation_base != module.base)
    };
    while !(bound(slots[0]) && bound(slots[1])) {
        if started.elapsed() > Duration::from_secs(600) {
            log("libHttpClient imports never bound: nothing changed");
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    for (slot, name) in slots.iter().zip(NAMES) {
        let v = unsafe { (*slot as *const usize).read_volatile() };
        if !target_is_export(v, name) {
            log(&format!(
                "{name} is already taken by another mod: Achievements stays off. \
                 Take the other achievements mod out of mods\\ to use this one."
            ));
            return;
        }
    }
    unsafe {
        let (a, b) = (set_body_bytes as *const () as usize, set_body_string as *const () as usize);
        // the next function is in place before the hook can be reached
        NEXT_BYTES.store((slots[0] as *const usize).read_volatile(), Ordering::Release);
        NEXT_STRING.store((slots[1] as *const usize).read_volatile(), Ordering::Release);
        match (swap(slots[0], a), swap(slots[1], b)) {
            (Some(pa), Some(pb)) => {
                NEXT_BYTES.store(pa, Ordering::Release);
                NEXT_STRING.store(pb, Ordering::Release);
                log(&format!("reading achievement reports from {} (base {:#x})", module.name, module.base));
            }
            _ => log("could not write the import slots; nothing changed"),
        }
    }
}
