// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! SumoNoir Achievements: shows the game's achievements, which the game itself reports, as
//! unlock toasts and a progress list over the game window.
pub mod builtin;
pub mod checklist_i18n;
pub mod config;
/// The names, descriptions and icons built into the DLL (see build.rs).
pub mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded.rs"));
}
pub mod gfx;
pub mod i18n;
pub mod icons;
pub mod input;
pub mod native;
pub mod pack;
pub mod pe;
pub mod progress;
pub mod saves;
pub mod settings;
pub mod ps;
pub mod skin;
pub mod stats;
pub mod text;
pub mod ui;
pub mod xbox;

#[cfg(windows)]
pub mod block;
#[cfg(windows)]
pub mod hook;
#[cfg(windows)]
pub mod runtime;
#[cfg(windows)]
pub mod win;
