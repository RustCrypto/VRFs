fn main() {
    println!("cargo:rustc-check-cfg=cfg(lav_checkct_diagnostics)");
    println!("cargo:rerun-if-env-changed=LAV_CHECKCT_DIAGNOSTICS");
    if std::env::var("LAV_CHECKCT_DIAGNOSTICS").as_deref() == Ok("1") {
        println!("cargo:rustc-cfg=lav_checkct_diagnostics");
    }
}
