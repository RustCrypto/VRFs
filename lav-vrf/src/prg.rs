#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub mod aes256ctr;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod gaussian_avx;
