fn main() {
    // oboe, the Android audio backend of cpal, is C++. libc++ is not a system
    // library on Android: link the shared runtime so the engine library loads.
    // The release build copies libc++_shared.so from the NDK into the APK.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-lib=c++_shared");
    }
}
