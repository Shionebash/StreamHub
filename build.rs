//! Links `libmpv2-sys` against `libmpv/mpv.lib` and embeds Windows icon and
//! version metadata into `streamhub.exe`.

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    println!("cargo:rustc-link-search=native={manifest}/libmpv");
    println!("cargo:rerun-if-changed=libmpv/mpv.lib");
    println!("cargo:rerun-if-changed=assets/logo.ico");

    #[cfg(target_os = "windows")]
    {
        let ico_path = std::path::Path::new(&manifest).join("assets/logo.ico");
        let mut res = winresource::WindowsResource::new();
        if ico_path.exists() {
            res.set_icon(ico_path.to_str().expect("valid utf-8 icon path"));
        }
        res.set("ProductName", "StreamHub");
        res.set("FileDescription", "StreamHub - Native Twitch Multistream Client");
        res.set("CompanyName", "Shionebash");
        res.set("LegalCopyright", "Copyright (c) Shionebash");
        res.compile().expect("failed to compile Windows resource");
    }
}
