// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! While the list is open, the game sees no keys and an idle pad, so browsing the list does not
//! also drive the game. The port reads input through `XInputGetState` and `GetAsyncKeyState`;
//! the mod puts a jump at the start of Windows' own `GetAsyncKeyState` and `XInputGetState`
//! (xinput1_4), so every caller goes through it, also hooks other mods put in the import slots
//! later (CptnTrainer does). The mod's own thread still gets the real state. Where a function
//! does not start as expected (someone patched it already), the import slots of every module
//! that imports it by name are taken instead.
use crate::hook::{modules, swap};
use crate::win::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::ffi::c_void;
use std::time::Duration;

static ON: AtomicBool = AtomicBool::new(false);
static NEXT_XINPUT: AtomicUsize = AtomicUsize::new(0);
static NEXT_KEYS: AtomicUsize = AtomicUsize::new(0);
/// What the jumps call for the real state: win32u's NtUserGetAsyncKeyState, xinput1_4's XInputGetStateEx.
static NT_KEYS: AtomicUsize = AtomicUsize::new(0);
static PAD_EX: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static OWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Marks the calling thread as the mod's: its reads are never held.
pub fn own_thread() {
    OWN.with(|o| o.set(true));
}

fn held() -> bool {
    ON.load(Ordering::Relaxed) && !OWN.with(|o| o.get())
}

/// Turns the block on (list open) or off.
pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

unsafe extern "system" fn keys_jump(vk: i32) -> i16 {
    let real: unsafe extern "system" fn(i32) -> i16 = std::mem::transmute(NT_KEYS.load(Ordering::Acquire));
    let r = real(vk);
    if held() { 0 } else { r }
}

unsafe extern "system" fn pad_jump(slot: u32, s: *mut XINPUT_STATE) -> u32 {
    let real: unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32 = std::mem::transmute(PAD_EX.load(Ordering::Acquire));
    let r = real(slot, s);
    if r == 0 && !s.is_null() {
        // XInputGetState never reports the Guide button, the Ex one does
        (*s).buttons &= !0x0400;
        if held() {
            let packet = (*s).packet;
            *s = XINPUT_STATE { packet, ..Default::default() };
        }
    }
    r
}

/// Writes `mov rax, to; jmp rax` over the start of `at` if it starts as Windows ships it
/// (`mov [rsp+8], rbx`); false when it does not or the page cannot be written.
unsafe fn jump(at: usize, to: usize) -> bool {
    let p = at as *mut u8;
    if at == 0 || !executable(at) || std::slice::from_raw_parts(p, 5) != [0x48, 0x89, 0x5c, 0x24, 0x08] {
        return false;
    }
    let mut code = [0x48u8, 0xB8, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xE0];
    code[2..10].copy_from_slice(&to.to_le_bytes());
    let mut old = 0u32;
    if VirtualProtect(p.cast(), code.len(), 0x40, &mut old) == 0 {
        return false;
    }
    // a thread arriving meanwhile waits on a jump to itself until the rest is written
    (p as *mut u16).write_volatile(0xFEEB);
    std::ptr::copy_nonoverlapping(code.as_ptr().add(2), p.add(2), code.len() - 2);
    (p as *mut u16).write_volatile(u16::from_le_bytes([code[0], code[1]]));
    VirtualProtect(p.cast(), code.len(), old, &mut old);
    FlushInstructionCache(GetCurrentProcess(), p.cast(), code.len());
    true
}

/// Puts the jumps in; which functions still need the import slots.
fn jumps(log: &dyn Fn(&str)) -> (bool, bool) {
    unsafe {
        let proc = |dll: &str, name: &std::ffi::CStr| {
            let m = LoadLibraryW(wide(dll).as_ptr());
            if m.is_null() { 0 } else { GetProcAddress(m, name.as_ptr().cast()) as usize }
        };
        NT_KEYS.store(proc("win32u.dll", c"NtUserGetAsyncKeyState"), Ordering::Release);
        // Windows' own copy by its full path: a loader of another mod (ViceHook's) can sit beside the
        // port under the same name, and what hooks that copy may read the pad from Windows' one
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()) + "\\System32\\xinput1_4.dll";
        let x = LoadLibraryW(wide(&system).as_ptr());
        // ordinal 100: XInputGetStateEx
        PAD_EX.store(if x.is_null() { 0 } else { GetProcAddress(x, 100 as *const u8) as usize }, Ordering::Release);
        let keys = NT_KEYS.load(Ordering::Acquire) != 0
            && jump(proc("user32.dll", c"GetAsyncKeyState"), keys_jump as *const () as usize);
        let windows_pad = if x.is_null() { 0 } else { GetProcAddress(x, c"XInputGetState".as_ptr().cast()) as usize };
        let named_pad = proc("xinput1_4.dll", c"XInputGetState");
        let pad = PAD_EX.load(Ordering::Acquire) != 0 && {
            let on_windows = jump(windows_pad, pad_jump as *const () as usize);
            // the copy the port imports, when it is not Windows' own
            let on_named = named_pad != windows_pad && jump(named_pad, pad_jump as *const () as usize);
            on_windows || on_named
        };
        let named = |on: bool, n: &'static str| on.then_some(n);
        let on: Vec<&str> = [named(keys, "GetAsyncKeyState"), named(pad, "XInputGetState (xinput1_4)")].into_iter().flatten().collect();
        if !on.is_empty() {
            log(&format!("game input held while the list is open: {} at the start", on.join(", ")));
        }
        (!keys, !pad)
    }
}

unsafe extern "system" fn xinput_get_state(slot: u32, s: *mut XINPUT_STATE) -> u32 {
    let next: unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32 = std::mem::transmute(NEXT_XINPUT.load(Ordering::Acquire));
    let r = next(slot, s);
    if r == 0 && ON.load(Ordering::Relaxed) && !s.is_null() {
        // still connected, nothing held: the game does not pause for a lost pad
        let packet = (*s).packet;
        *s = XINPUT_STATE { packet, ..Default::default() };
    }
    r
}

unsafe extern "system" fn get_async_key_state(vk: i32) -> i16 {
    let next: unsafe extern "system" fn(i32) -> i16 = std::mem::transmute(NEXT_KEYS.load(Ordering::Acquire));
    let r = next(vk);
    if ON.load(Ordering::Relaxed) {
        0
    } else {
        r
    }
}

// SDL3 (the pads on Vodka, Xbox ones too): what its table held before, so the jumps go on
static SDL_BUTTON: AtomicUsize = AtomicUsize::new(0);
static SDL_AXIS: AtomicUsize = AtomicUsize::new(0);

// An SDL dispatch stub can jump back through its own slot. Never recurse through
// it, even when a port rebuilds the dispatch table while we are reading it.
fn sdl_read<T: Default>(call: impl FnOnce() -> T) -> T {
    thread_local! {
        static READING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    READING.with(|reading| {
        if reading.replace(true) {
            return T::default();
        }
        let result = call();
        reading.set(false);
        result
    })
}

unsafe extern "C" fn sdl_button(pad: *mut c_void, button: i32) -> bool {
    let real: unsafe extern "C" fn(*mut c_void, i32) -> bool = std::mem::transmute(SDL_BUTTON.load(Ordering::Acquire));
    let r = sdl_read(|| real(pad, button));
    r && !held()
}

unsafe extern "C" fn sdl_axis(pad: *mut c_void, axis: i32) -> i16 {
    let real: unsafe extern "C" fn(*mut c_void, i32) -> i16 = std::mem::transmute(SDL_AXIS.load(Ordering::Acquire));
    let r = sdl_read(|| real(pad, axis));
    if held() { 0 } else { r }
}

/// The table slot an SDL3 export jumps through. Each export is a `jmp [rip+x]` 16 bytes after the
/// one before, into a table of one slot each in the same order; one another mod hooked (ViceHook
/// hooks these two) is found from both its neighbours, which must agree.
fn sdl_slot(f: usize) -> Option<usize> {
    let at = |p: usize| {
        read_memory(p, 7)
            .filter(|b| b[..3] == [0x48, 0xFF, 0x25])
            .map(|b| (p + 7).wrapping_add_signed(i32::from_le_bytes([b[3], b[4], b[5], b[6]]) as isize))
    };
    at(f).or_else(|| match (at(f + 16), at(f - 16)) {
        (Some(next), Some(prev)) if next.wrapping_sub(8) == prev + 8 => Some(prev + 8),
        _ => None,
    })
}

/// Puts the SDL3 pad reads behind the block, once SDL gamepads are ready; called again every few
/// seconds. A slot that points into SDL3 itself is taken (again, should SDL fill its table anew);
/// one pointing elsewhere is ours or another mod's and is left alone.
pub fn sdl(log: &dyn Fn(&str)) {
    unsafe {
        let m = GetModuleHandleW(wide("SDL3.dll").as_ptr());
        if m.is_null() {
            return;
        }
        // Before SDL_Init the slots can still contain lazy dispatch stubs.
        let proc = GetProcAddress(m, c"SDL_WasInit".as_ptr().cast());
        if proc.is_null() {
            return;
        }
        let was_init: unsafe extern "C" fn(u32) -> u32 = std::mem::transmute(proc);
        const SDL_INIT_GAMEPAD: u32 = 0x2000;
        if was_init(SDL_INIT_GAMEPAD) & SDL_INIT_GAMEPAD == 0 {
            return;
        }
        let mut took = Vec::new();
        for (name, hook, next) in [
            (c"SDL_GetGamepadButton", sdl_button as *const () as usize, &SDL_BUTTON),
            (c"SDL_GetGamepadAxis", sdl_axis as *const () as usize, &SDL_AXIS),
        ] {
            let Some(slot) = sdl_slot(GetProcAddress(m, name.as_ptr().cast()) as usize).filter(|s| *s != 0) else { continue };
            let Some(cur) = read_memory(slot, 8).map(|b| usize::from_le_bytes(b.try_into().unwrap())) else { continue };
            let mut owner: HANDLE = std::ptr::null_mut();
            GetModuleHandleExW(0x4 | 0x2, cur as *const u16, &mut owner);
            if cur == hook || owner != m || !executable(cur) {
                continue;
            }
            next.store(cur, Ordering::Release);
            if swap(slot, hook).is_some() {
                took.push(name.to_str().unwrap_or("?"));
            }
        }
        if !took.is_empty() {
            log(&format!("game input held while the list is open: {} in SDL3.dll", took.join(", ")));
        }
    }
}

const XINPUT: [&str; 3] = ["xinput1_4.dll", "xinput1_3.dll", "xinput9_1_0.dll"];

/// Takes the slots in the modules loaded so far, and again a few times while the port loads.
pub fn install(log: &dyn Fn(&str)) {
    let own = own_base();
    let (keys_slots, pad14_slots) = jumps(log);
    let mut done = std::collections::HashSet::new();
    for round in 0..30 {
        for m in modules() {
            let system = m.path.to_string_lossy().to_ascii_lowercase().contains("\\windows\\");
            if m.base == own || system || done.contains(&m.base) {
                continue;
            }
            let base = m.base;
            let mem = move |rva: u32, len: usize| read_memory(base + rva as usize, len);
            let mut took = Vec::new();
            let wanted = XINPUT.iter().filter(|d| pad14_slots || **d != "xinput1_4.dll").map(|d| (*d, "XInputGetState", xinput_get_state as *const () as usize, &NEXT_XINPUT))
                .chain(keys_slots.then_some(("user32.dll", "GetAsyncKeyState", get_async_key_state as *const () as usize, &NEXT_KEYS)));
            for (dll, name, hook, next) in wanted {
                let Some(Some(rva)) = crate::pe::import_slots(&mem, dll, &[name]).map(|s| s[0]) else { continue };
                let slot = base + rva as usize;
                let cur = unsafe { (slot as *const usize).read_volatile() };
                // not bound yet, already ours, or another mod's: left alone
                if !executable(cur) || cur == hook || !crate::hook::target_is_export(cur, name) {
                    continue;
                }
                // Windows' own function, the same from every module: the first one found is called
                let _ = next.compare_exchange(0, cur, Ordering::AcqRel, Ordering::Acquire);
                if unsafe { swap(slot, hook) }.is_some() {
                    took.push(name);
                }
            }
            if !took.is_empty() {
                log(&format!("game input held while the list is open: {} in {}", took.join(", "), m.name));
                done.insert(m.base);
            }
        }
        std::thread::sleep(Duration::from_secs(if round < 10 { 1 } else { 10 }));
    }
}

fn own_base() -> usize {
    let mut m: HANDLE = std::ptr::null_mut();
    unsafe { GetModuleHandleExW(0x4 | 0x2, own_base as *const () as *const u16, &mut m) };
    m as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdl_reentry_returns_neutral_and_allows_the_next_read() {
        assert!(!sdl_read(|| sdl_read(|| true)));
        assert_eq!(sdl_read(|| sdl_read(|| 42i16)), 0);
        assert_eq!(sdl_read(|| -123i16), -123);
        assert!(sdl_read(|| true));
    }

    #[test]
    fn finds_an_sdl_slot_also_behind_a_hook() {
        // three thunks, the middle one hooked (jmp rel32), then their table
        let mut buf = [0xCCu8; 72];
        let base = buf.as_ptr() as usize;
        for i in [0usize, 2] {
            let p = i * 16;
            let disp = (base + 48 + i * 8) as i64 - (base + p + 7) as i64;
            buf[p..p + 3].copy_from_slice(&[0x48, 0xFF, 0x25]);
            buf[p + 3..p + 7].copy_from_slice(&(disp as i32).to_le_bytes());
        }
        buf[16] = 0xE9;
        let base = buf.as_ptr() as usize;
        assert_eq!(sdl_slot(base), Some(base + 48));
        assert_eq!(sdl_slot(base + 16), Some(base + 56));
        assert_eq!(sdl_slot(base + 32), Some(base + 64));
    }
}
