fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon/icon.ico");

    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        winresource::WindowsResource::new()
            .set_icon_with_id("assets/app-icon/icon.ico", "1")
            .set("ProductName", "Step Away")
            .set("FileDescription", "Step Away")
            .set("LegalCopyright", "Deftu 2026")
            .compile()
            .expect("failed to embed Windows resources");

        // Setup runs from the temporary folder, sometimes as an administrator. Without this it would
        // load a DLL that something else left next to it instead of the one from Windows.
        if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc") {
            println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
        }
    }
}
