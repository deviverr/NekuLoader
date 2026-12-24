fn main() {
    let mut attributes = tauri_build::Attributes::new();

    // The dialogs need version 6 of the common controls, which a program only
    // gets by asking for it in its manifest. Tauri adds one to the application
    // but not to the unit tests, which then fail to start. Letting the linker
    // add the same manifest covers both.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        attributes = attributes
            .windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("windows-app-manifest.xml");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }

    tauri_build::try_build(attributes).expect("the Tauri build step failed");
}
