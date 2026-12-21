fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/glint.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rerun-if-changed=../../packaging/android/AndroidManifest.xml");
        if let (Ok(ver), Ok(xml)) = (std::env::var("CARGO_PKG_VERSION"), std::fs::read_to_string("../../packaging/android/AndroidManifest.xml")) {
            let expected = format!("android:versionName=\"{ver}\"");
            if !xml.contains(&expected) {
                println!("cargo:warning=packaging/android/AndroidManifest.xml does not match Cargo.toml version {ver}; release builds override it automatically");
            }
        }
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384");
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,common-page-size=16384");
        return;
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/glint.ico")
        .set("FileDescription", "Glint")
        .set("ProductName", "Glint")
        .set("InternalName", "glint")
        .set("OriginalFilename", "glint.exe")
        .set("LegalCopyright", "GPL-3.0-only")
        .set("Comments", "An unofficial Yandex Music client. Not affiliated with or endorsed by Yandex.");

    if let Err(e) = resource.compile_for("glint") {
        println!("cargo:warning=Glint could not embed its icon and version info ({e}); the exe keeps the default icon");
    }
}
