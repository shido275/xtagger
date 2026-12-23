//! C entry point for the built-in XTagger engine on iOS.
//!
//! Builds to `libxtagger_engine.a`, linked into the app. SceneDelegate.swift
//! calls `xtagger_engine_start` (symbol `_xtagger_engine_start`).

use std::ffi::CStr;
use std::os::raw::{c_char, c_int};

/// Start the engine. Returns the local port, or a negative value on error.
///
/// # Safety
/// `data_dir` and `music_dir` must be null or point to valid null-terminated strings.
#[no_mangle]
pub unsafe extern "C" fn xtagger_engine_start(data_dir: *const c_char, music_dir: *const c_char) -> c_int {
    let data = if data_dir.is_null() { "" } else { CStr::from_ptr(data_dir).to_str().unwrap_or("") };
    let music = if music_dir.is_null() { "" } else { CStr::from_ptr(music_dir).to_str().unwrap_or("") };
    match onetagger_mobile::start_engine(data, music) {
        Ok(port) => port as c_int,
        Err(e) => {
            log::error!("{e}");
            -1
        }
    }
}
