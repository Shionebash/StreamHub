use std::path::{Path, PathBuf};

fn copy_dll_if_needed(src: &Path, dest: &Path) {
    if !src.exists() {
        return;
    }
    let need_copy = match (std::fs::metadata(src), std::fs::metadata(dest)) {
        (Ok(sm), Ok(dm)) => sm.len() != dm.len() || sm.modified().ok() > dm.modified().ok(),
        (Ok(_), Err(_)) => true,
        _ => false,
    };
    if need_copy {
        let _ = std::fs::copy(src, dest);
    }
}

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().expect("repo root");
    let libmpv_dir = repo_root.join("libmpv");

    println!("cargo:rustc-link-search=native={}", libmpv_dir.display());
    println!("cargo:rerun-if-changed={}", libmpv_dir.join("mpv.lib").display());
    println!("cargo:rerun-if-changed={}", libmpv_dir.join("libmpv-2.dll").display());
    println!("cargo:rerun-if-changed={}", repo_root.join("ui").join("dist").display());

    // Copy libmpv-2.dll beside target/{debug,release}/streamhub.exe so dev/run launches cleanly.
    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        let out_path = PathBuf::from(out_dir);
        if let Some(target_profile_dir) = out_path.ancestors().nth(3) {
            copy_dll_if_needed(
                &libmpv_dir.join("libmpv-2.dll"),
                &target_profile_dir.join("libmpv-2.dll"),
            );
        }
    }

    tauri_build::build();
}
