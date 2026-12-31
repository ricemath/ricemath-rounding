//! Export Cargo's build and target triples to the SONAME integration test.

fn main() {
    let host = std::env::var("HOST").expect("Cargo sets HOST for build scripts");
    let target = std::env::var("TARGET").expect("Cargo sets TARGET for build scripts");
    println!("cargo:rustc-env=RM_BUILD_HOST={host}");
    println!("cargo:rustc-env=RM_BUILD_TARGET={target}");
}
