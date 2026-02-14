use std::env;
use std::path::PathBuf;

fn main() {
    let bundled_libs_dir = PathBuf::from("../libs");

    let merkle_plonk_lib_dir = env::var("MERKLE_PLONK_STATICLIB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| bundled_libs_dir.clone());

    let merkle_plonk_lib_path = merkle_plonk_lib_dir.join("libmerkle_plonk.so");
    if !merkle_plonk_lib_path.exists() {
        panic!(
            "shared library not found: {}. Build it first with: cd /opt/project/3-Plonk && cargo build -p merkle-plonk --release",
            merkle_plonk_lib_path.display()
        );
    }

    println!("cargo:rustc-link-search=native={}", merkle_plonk_lib_dir.display());
    println!("cargo:rustc-link-lib=dylib=merkle_plonk");
    println!("cargo:rerun-if-env-changed=MERKLE_PLONK_STATICLIB_DIR");
    println!("cargo:rerun-if-changed={}", merkle_plonk_lib_path.display());

    let merkle_staticlib_dir = env::var("MERKLE_STATICLIB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| bundled_libs_dir.clone());
    let merkle_sharedlib_path = merkle_staticlib_dir.join("libmerkle.so");
    if !merkle_sharedlib_path.exists() {
        panic!(
            "merkle shared library not found: {}. Build it first with: cd /opt/project/1-Sender/merkle && cargo build --release",
            merkle_sharedlib_path.display()
        );
    }

    println!(
        "cargo:rustc-link-search=native={}",
        merkle_staticlib_dir.display()
    );
    println!("cargo:rustc-link-lib=dylib=merkle");
    println!("cargo:rerun-if-env-changed=MERKLE_STATICLIB_DIR");
    println!(
        "cargo:rerun-if-changed={}",
        merkle_sharedlib_path.display()
    );

    let receiver_staticlib_dir = env::var("RECEIVER_PLONK_STATICLIB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| bundled_libs_dir);
    let receiver_sharedlib_path = receiver_staticlib_dir.join("libreceiver_plonk.so");
    if !receiver_sharedlib_path.exists() {
        panic!(
            "receiver shared library not found: {}. Build it first with: cd /opt/project/2-Receiver/Plonk && cargo build --release",
            receiver_sharedlib_path.display()
        );
    }

    println!(
        "cargo:rustc-link-search=native={}",
        receiver_staticlib_dir.display()
    );
    println!("cargo:rustc-link-lib=dylib=receiver_plonk");
    println!("cargo:rerun-if-env-changed=RECEIVER_PLONK_STATICLIB_DIR");
    println!(
        "cargo:rerun-if-changed={}",
        receiver_sharedlib_path.display()
    );
}
