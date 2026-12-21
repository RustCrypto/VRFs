//! Entry points for the assembly-level tests of private LaV operations.

pub use crate::lanes::plus::rq::{
    Crt as LanesPlusRqCrt, Poly as LanesPlusRq, crt_mul_ntt as lanes_plus_rq_crt_mul_ntt,
    crt_round as lanes_plus_crt_to_rounding, from_crt as lanes_plus_crt_to_rq,
    mul as lanes_plus_r_mul, rp_intt, rp_ntt, to_crt as lanes_plus_rq_to_crt,
};
pub use crate::lanes::rqhat::{
    Poly as LanesRqhat, intt as lanes_rqhat_intt, mul as lanes_rqhat_mul, ntt as lanes_rqhat_ntt,
};
#[cfg(any(
    target_arch = "x86_64",
    all(target_arch = "aarch64", target_feature = "neon")
))]
pub use module_lattice::gaussian::checkct::{bernoulli_phieta, cdt, s2_uniform_draws};

pub fn ternary_mod3(byte: u8) -> u16 {
    crate::lav::sampler::mod3(byte.into())
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,fma,sse4.1"))]
pub fn decompose_q0(coeff: i64) -> [i64; 4] {
    crate::rounding::decompose_q0(coeff)
}

pub fn sample_ternary(poly: &mut LanesPlusRq, draw: impl FnMut(&mut [u8])) {
    crate::lav::sampler::sample_ternary(core::slice::from_mut(poly), draw);
}

pub fn response_norm(polys: &[LanesPlusRq], bound: u64) -> u64 {
    crate::lanes::plus::norm_check(polys, bound)
}
