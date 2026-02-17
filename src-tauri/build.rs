use std::env;
use std::path::PathBuf;

fn main() {
    tauri_build::build();

    // Set library search path for vosk
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let vosk_lib_path = PathBuf::from(&manifest_dir).join("resources/vosk");

    println!("cargo:rustc-link-search=native={}", vosk_lib_path.display());
    println!("cargo:rustc-link-lib=dylib=vosk");

    // For macOS, set rpath to find the library at runtime
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Resources/vosk");
        println!(
            "cargo:rustc-link-arg=-Wl,-rpath,{}",
            vosk_lib_path.display()
        );
    }
}
