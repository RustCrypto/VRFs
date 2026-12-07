pub mod aes256ctr;
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) mod gaussian;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub(crate) mod gaussian_avx;
// Compiled on x86 for tests so they can compare it with the AVX2 backend.
#[cfg(any(
    target_arch = "aarch64",
    all(test, any(target_arch = "x86", target_arch = "x86_64"))
))]
pub(crate) mod gaussian_portable;
