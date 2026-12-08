use std::path::PathBuf;

fn main() {
    let library = PathBuf::from(
        std::env::var("BITTENSOR_METAL_LIBRARY").expect("native archive from comparison driver"),
    );
    println!("cargo:rerun-if-env-changed=BITTENSOR_METAL_LIBRARY");
    println!("cargo:rerun-if-changed={}", library.display());
    println!("cargo:rustc-link-arg={}", library.display());
    for name in ["TARGET", "CARGO_CFG_TARGET_FEATURE", "CARGO_ENCODED_RUSTFLAGS"] {
        println!(
            "cargo:rustc-env=METAL_BENCH_{name}={}",
            std::env::var(name).expect("Cargo compiler configuration"),
        );
    }
}
