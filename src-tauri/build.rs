use std::{env, fs, path::PathBuf};

fn main() {
    skip_mingw_default_manifest();
    tauri_build::build()
}

/// MinGW's GCC links its own `default-manifest.o` into every executable.
/// tauri-build already embeds the app manifest, so the exe would end up with
/// two MANIFEST resources (ld warns ".rsrc merge failure: multiple
/// non-default manifests"), and Explorer then fails to read the app icon.
/// Putting an empty object of the same name first on GCC's search path
/// (`-B`) leaves only Tauri's manifest.
fn skip_mingw_default_manifest() {
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os != "windows" || target_env != "gnu" {
        return;
    }
    let machine: u16 = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => 0x8664,
        Ok("x86") => 0x014c,
        Ok("aarch64") => 0xaa64,
        _ => return,
    };

    let dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("no-default-manifest");
    fs::create_dir_all(&dir).expect("create no-default-manifest dir");
    // An empty COFF object: just the 20-byte file header, no sections or symbols.
    let mut header = [0u8; 20];
    header[0..2].copy_from_slice(&machine.to_le_bytes());
    fs::write(dir.join("default-manifest.o"), header).expect("write empty default-manifest.o");

    println!("cargo:rustc-link-arg=-B{}", dir.display());
}
