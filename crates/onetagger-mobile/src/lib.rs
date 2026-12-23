//! Built-in engine library for the XTagger mobile app.
//!
//! It starts the normal XTagger web and WebSocket server on 127.0.0.1 inside
//! the app process. The app then works like it does against an XTagger server
//! on the local network, but without a computer: standalone mode.
//!
//! Android calls `xtagger_engine_start` through JNI (see XTaggerEnginePlugin.java).
//! iOS calls the C function `xtagger_engine_start` (see SceneDelegate.swift).

#[macro_use] extern crate log;

use std::ffi::CStr;
use std::os::raw::{c_char, c_int};
use std::sync::Mutex;
use onetagger_ui::StartContext;

/// Port of the running engine, or None before the first start.
static ENGINE: Mutex<Option<u16>> = Mutex::new(None);

/// Start the engine once and return the local port. Later calls return the same port.
fn start_engine(data_dir: &str, music_dir: &str) -> Result<u16, String> {
    let mut guard = ENGINE.lock().map_err(|_| "Engine lock failed".to_string())?;
    if let Some(port) = *guard {
        return Ok(port);
    }

    // Settings and log file live in the app's private data folder
    if !data_dir.is_empty() {
        std::fs::create_dir_all(data_dir).map_err(|e| format!("Cannot create the data folder: {e}"))?;
        std::env::set_var("XTAGGER_DATA_DIR", data_dir);
    }

    // Music files live in the folder the native app passes in
    if !music_dir.is_empty() {
        // Not readable before the user grants file access on Android. Keep the path.
        std::fs::create_dir_all(music_dir).ok();
        // Relative paths from file show as paths inside the music folder
        let _ = std::env::set_current_dir(music_dir);
    }

    // Logging for the engine
    onetagger_shared::setup();

    let context = StartContext {
        server_mode: true,
        start_path: if music_dir.is_empty() { None } else { Some(music_dir.to_string()) },
        expose: false,
        browser: false,
    };

    // Port 0 lets the OS pick a free port on 127.0.0.1
    let port = onetagger_ui::start_in_background(context, 0)
        .map_err(|e| format!("Cannot start the engine server: {e}"))?;
    info!("XTagger engine started on 127.0.0.1:{port}");
    *guard = Some(port);
    Ok(port)
}

/// Start the engine. Returns the local port, or a negative value on error.
///
/// # Safety
/// `data_dir` and `music_dir` must be null or point to valid null-terminated strings.
#[no_mangle]
pub unsafe extern "C" fn xtagger_engine_start(data_dir: *const c_char, music_dir: *const c_char) -> c_int {
    let data = if data_dir.is_null() { "" } else { CStr::from_ptr(data_dir).to_str().unwrap_or("") };
    let music = if music_dir.is_null() { "" } else { CStr::from_ptr(music_dir).to_str().unwrap_or("") };
    match start_engine(data, music) {
        Ok(port) => port as c_int,
        Err(e) => {
            log::error!("{e}");
            -1
        }
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::start_engine;
    use jni::objects::{JObject, JString};
    use jni::sys::jint;
    use jni::JNIEnv;

    /// JNI entry point for XTaggerEnginePlugin.nativeStart in the Android app.
    #[no_mangle]
    pub extern "system" fn Java_io_github_shido275_xtagger_XTaggerEnginePlugin_nativeStart<'local>(
        mut env: JNIEnv<'local>,
        _this: JObject<'local>,
        data_dir: JString<'local>,
        music_dir: JString<'local>,
    ) -> jint {
        let data: String = match env.get_string(&data_dir) {
            Ok(s) => s.into(),
            Err(_) => return -2,
        };
        let music: String = match env.get_string(&music_dir) {
            Ok(s) => s.into(),
            Err(_) => return -3,
        };
        match start_engine(&data, &music) {
            Ok(port) => port as jint,
            Err(e) => {
                log::error!("{e}");
                -1
            }
        }
    }
}
