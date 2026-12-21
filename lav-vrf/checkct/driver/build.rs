fn main() {
    println!("cargo:rustc-check-cfg=cfg(ctverify_wasmcop)");
    println!("cargo:rustc-check-cfg=cfg(lav_checkct_diagnostics)");
    println!("cargo:rustc-check-cfg=cfg(lav_checkct_ntt)");
    println!("cargo:rerun-if-env-changed=LAV_CHECKCT_DIAGNOSTICS");

    let native = matches!(
        std::env::var("CARGO_CFG_TARGET_ARCH").as_deref(),
        Ok("x86_64" | "aarch64")
    );
    let diagnostics = std::env::var("LAV_CHECKCT_DIAGNOSTICS").as_deref() == Ok("1");

    // BINSEC always checks the standalone transforms. On Wasm they are opt-in.
    if native || diagnostics {
        println!("cargo:rustc-cfg=lav_checkct_ntt");
    }
    // The sampler diagnostics require the native prover.
    if native && diagnostics {
        println!("cargo:rustc-cfg=lav_checkct_diagnostics");
    }
}
