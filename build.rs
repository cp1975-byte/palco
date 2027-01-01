// The Linux program finds the graphics-card library it ships with
// (libwebgpu_dawn.so) in its own folder; the Windows one carries its icon;
// Apple's systems get a helper in their own language.
fn main() {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "linux" {
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
    }
    if os == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("packaging/windows/palco.ico");
        res.set("ProductName", "Palco");
        res.set("FileDescription", "Palco");
        if let Err(e) = res.compile() {
            println!("cargo:warning=no icon in the program: {e}");
        }
    }
    println!("cargo:rerun-if-changed=packaging/windows/palco.ico");
    // what only the system of a Mac, an iPhone or an iPad can do
    if os == "macos" || os == "ios" {
        cc::Build::new().file("apple/PalcoApple.m").flag("-fobjc-arc").flag("-Wno-deprecated-declarations").flag("-Wno-unused-parameter").compile("palcoapple");
        let only: &[&str] = if os == "ios" { &["UIKit", "GameController", "UniformTypeIdentifiers"] } else { &["AppKit", "IOKit"] };
        for f in ["Foundation", "WebKit", "AVFoundation"].iter().chain(only) {
            println!("cargo:rustc-link-lib=framework={f}");
        }
        println!("cargo:rerun-if-changed=apple/PalcoApple.m");
    }
}
