//! Probes of the uniform sampler and the Gaussian backend selected for this target.
use super::{
    K_PHIETA, S2_UNIFORM_LIMIT, S2_UNIFORM_WORDS, inv_square, reduce_s2, uniform_samples_and_signs,
};

pub fn s2_uniform_draws(tail: &[u8; 56]) -> Option<([u64; 8], u8)> {
    uniform_samples_and_signs::<3>(tail, S2_UNIFORM_WORDS, S2_UNIFORM_LIMIT, reduce_s2)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
pub fn cdt(bytes: &[u8; 64]) -> [u64; 4] {
    use crate::prg::gaussian_avx::{cdt_sampler, to_words};
    to_words(cdt_sampler(bytes))
}

#[cfg(target_arch = "aarch64")]
pub fn cdt(bytes: &[u8; 64]) -> [u64; 4] {
    crate::prg::gaussian_portable::cdt_sampler(bytes)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.1")]
pub fn bernoulli_phieta(x: i64, bytes: &[u8; 8]) -> u64 {
    crate::prg::gaussian_avx::rej_bernoulli(x, bytes, const { inv_square(K_PHIETA) })
}

#[cfg(target_arch = "aarch64")]
pub fn bernoulli_phieta(x: i64, bytes: &[u8; 8]) -> u64 {
    crate::prg::gaussian_portable::rej_bernoulli_sampler(x, bytes, const { inv_square(K_PHIETA) })
}
