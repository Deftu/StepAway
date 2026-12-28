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
    }
}
