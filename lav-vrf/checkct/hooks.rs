//! Entry points for the assembly-level tests of private LaV operations.

pub use crate::lanes::lanes_rqhat::{LanesRqhat, lanes_rqhat_intt, lanes_rqhat_ntt};
pub use crate::lanes_plus::lanes_plus_rq::{
    LanesPlusRq, LanesPlusRqCrt, lanes_plus_crt_to_rounding, lanes_plus_crt_to_rq,
    lanes_plus_r_mul, lanes_plus_rq_crt_mul_ntt, lanes_plus_rq_to_crt, rp_intt, rp_ntt,
};
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub use crate::prg::gaussian::checkct::{bernoulli_phieta, cdt, s2_uniform_draws};

pub fn ternary_mod3(byte: u8) -> u16 {
    crate::lav::lav_sampler::mod3(byte.into())
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,fma,sse4.1"))]
pub fn decompose_q0(coeff: i64) -> [i64; 4] {
    crate::rounding::decompose_q0(coeff)
}

pub fn sample_ternary(poly: &mut LanesPlusRq, draw: impl FnMut(&mut [u8])) {
    crate::lav::lav_sampler::sample_ternary(core::slice::from_mut(poly), draw);
}

pub fn response_norm(polys: &[LanesPlusRq], bound: u64) -> u64 {
    crate::lanes_plus::lanes_plus::norm_check(polys, bound)
}
