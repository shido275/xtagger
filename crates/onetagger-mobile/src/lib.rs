//! Built-in engine core for the XTagger mobile app.
//!
//! It starts the normal XTagger web and WebSocket server on 127.0.0.1 inside
//! the app process. The app then works like it does against an XTagger server
//! on the local network, but without a computer: standalone mode.
//!
//! `onetagger-mobile-android` exposes this code through JNI and
//! `onetagger-mobile-ios` exposes it as a C function.

use std::sync::Mutex;
use onetagger_ui::StartContext;

/// Port of the running engine, or None before the first start.
static ENGINE: Mutex<Option<u16>> = Mutex::new(None);

/// Start the engine once and return the local port. Later calls return the same port.
pub fn start_engine(data_dir: &str, music_dir: &str) -> Result<u16, String> {
    // Music files live in the folder the native app passes in. Try on every
    // call: the first start can run before the user grants file access on Android.
    if !music_dir.is_empty() {
        std::fs::create_dir_all(music_dir).ok();
        // Relative paths from file show as paths inside the music folder
        let _ = std::env::set_current_dir(music_dir);
    }

    let mut guard = ENGINE.lock().map_err(|_| "Engine lock failed".to_string())?;
    if let Some(port) = *guard {
        return Ok(port);
    }

    // Settings and log file live in the app's private data folder
    if !data_dir.is_empty() {
        std::fs::create_dir_all(data_dir).map_err(|e| format!("Cannot create the data folder: {e}"))?;
        std::env::set_var("XTAGGER_DATA_DIR", data_dir);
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
    log::info!("XTagger engine started on 127.0.0.1:{port}");
    *guard = Some(port);
    Ok(port)
}
