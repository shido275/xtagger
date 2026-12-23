//! Android JNI entry point for the built-in XTagger engine.
//!
//! Builds to `libxtagger_engine.so`, loaded by XTaggerEnginePlugin.java.

#[cfg(target_os = "android")]
mod android {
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
        match onetagger_mobile::start_engine(&data, &music) {
            Ok(port) => port as jint,
            Err(e) => {
                log::error!("{e}");
                -1
            }
        }
    }
}
