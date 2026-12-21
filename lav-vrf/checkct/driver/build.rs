fn main() {
    println!("cargo:rustc-check-cfg=cfg(ctverify_wasmcop)");
    println!("cargo:rustc-check-cfg=cfg(lav_checkct_diagnostics)");
    println!("cargo:rustc-check-cfg=cfg(lav_checkct_ntt)");
    println!("cargo:rerun-if-env-changed=LAV_CHECKCT_DIAGNOSTICS");

    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let native = matches!(arch.as_str(), "x86_64" | "aarch64");
    let neon = std::env::var("CARGO_CFG_TARGET_FEATURE")
        .is_ok_and(|features| features.split(',').any(|feature| feature == "neon"));
    let sampler = arch == "x86_64" || (arch == "aarch64" && neon);
    let diagnostics = std::env::var("LAV_CHECKCT_DIAGNOSTICS").as_deref() == Ok("1");

    // BINSEC always checks the standalone transforms. On Wasm they are opt-in.
    if native || diagnostics {
        println!("cargo:rustc-cfg=lav_checkct_ntt");
    }
    // The sampler diagnostics require the native prover.
    if sampler && diagnostics {
        println!("cargo:rustc-cfg=lav_checkct_diagnostics");
    }
}
