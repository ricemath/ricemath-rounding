//! Name the shared library and export build triples to the SONAME integration test.

use std::env;

fn main() {
    // Linux needs a stable SONAME, and macOS needs a relocatable install name.
    let name = env::var("CARGO_PKG_NAME")
        .unwrap_or_default()
        .replace('-', "_");
    match env::var("CARGO_CFG_TARGET_OS").unwrap_or_default().as_str() {
        "macos" => println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/lib{name}.dylib"),
        "linux" => println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,lib{name}.so"),
        _ => {}
    }
    let host = env::var("HOST").expect("Cargo sets HOST for build scripts");
    let target = env::var("TARGET").expect("Cargo sets TARGET for build scripts");
    println!("cargo:rustc-env=RM_BUILD_HOST={host}");
    println!("cargo:rustc-env=RM_BUILD_TARGET={target}");
    println!("cargo:rerun-if-changed=build.rs");
}
