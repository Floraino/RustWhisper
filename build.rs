fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let mut native = cc::Build::new();
    for file in [
        "native/MacAudio.m",
        "native/MacInput.m",
        "native/MacWindow.m",
    ] {
        println!("cargo:rerun-if-changed={file}");
        native.file(file);
    }
    native
        .flag("-fobjc-arc")
        .flag("-fblocks")
        .flag("-mmacosx-version-min=14.2")
        .compile("rustwhisper_mac");
    for framework in [
        "Cocoa",
        "ApplicationServices",
        "Carbon",
        "ServiceManagement",
        "CoreGraphics",
        "QuartzCore",
        "UniformTypeIdentifiers",
        "CoreAudio",
        "AVFoundation",
    ] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}
