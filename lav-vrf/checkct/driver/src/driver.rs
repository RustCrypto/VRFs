mod allocator;

use crate::rng::{PrivateRng, PublicRng};
use checkct_macros::checkct;
use core::hint::black_box;
use lav_vrf::checkct::*;

fn secret_rq() -> LanesPlusRq {
    LanesPlusRq {
        poly: core::array::from_fn(|_| PrivateRng.next_u64() as i64),
    }
}

fn secret_crt() -> LanesPlusRqCrt {
    LanesPlusRqCrt {
        poly_q0: core::array::from_fn(|_| PrivateRng.next_u32() as i32),
        poly_p: core::array::from_fn(|_| PrivateRng.next_u64() as i64),
    }
}

fn secret_rqhat() -> LanesRqhat {
    LanesRqhat {
        poly: core::array::from_fn(|_| PrivateRng.next_u64() as i64),
    }
}

#[checkct]
fn ternary_reduction() {
    black_box(ternary_mod3(PrivateRng.next_u32() as u8));
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[checkct]
fn q0_decomposition() {
    let coeff = PrivateRng.next_u64() as i64;
    #[cfg(target_arch = "x86_64")]
    // SAFETY: this entry point models the CPU required by r_prove.
    let digits = unsafe { decompose_q0(coeff) };
    #[cfg(target_arch = "aarch64")]
    let digits = decompose_q0(coeff);
    black_box(digits);
}

#[checkct]
fn rq_to_crt() {
    black_box(lanes_plus_rq_to_crt(&secret_rq()));
}

#[checkct]
fn crt_to_rq() {
    black_box(lanes_plus_crt_to_rq(&secret_crt()));
}

#[checkct]
fn crt_to_rounding() {
    black_box(lanes_plus_crt_to_rounding(&secret_crt()));
}

#[cfg(lav_checkct_ntt)]
#[checkct]
fn ntt() {
    let mut a = secret_rq();
    rp_ntt(&mut a.poly);
    black_box(&a);
}

#[cfg(lav_checkct_ntt)]
#[checkct]
fn inverse_ntt() {
    let mut a = secret_rq();
    rp_intt(&mut a.poly);
    black_box(&a);
}

#[checkct]
fn rq_mul() {
    let a = secret_rq();
    let b = secret_rq();
    black_box(lanes_plus_r_mul(&a, &b));
}

#[cfg(lav_checkct_diagnostics)]
#[checkct]
fn keygen_ternary_retry() {
    let mut out = LanesPlusRq::default();
    sample_ternary(&mut out, |bytes| PrivateRng.fill_bytes(bytes));
    black_box(&out);
}

#[cfg(lav_checkct_diagnostics)]
#[checkct]
fn gaussian_s2_retry() {
    let mut tail = [0; 56];
    PrivateRng.fill_bytes(&mut tail);
    black_box(s2_uniform_draws(&tail));
}

#[checkct]
fn crt_mul_ntt() {
    let public = LanesPlusRqCrt {
        poly_q0: core::array::from_fn(|_| PublicRng.next_u32() as i32),
        poly_p: core::array::from_fn(|_| PublicRng.next_u64() as i64),
    };
    black_box(lanes_plus_rq_crt_mul_ntt(&public, &secret_crt()));
}

#[cfg(lav_checkct_ntt)]
#[checkct]
fn rqhat_ntt() {
    let mut a = secret_rqhat();
    lanes_rqhat_ntt(&mut a);
    black_box(&a);
}

#[cfg(lav_checkct_ntt)]
#[checkct]
fn rqhat_inverse_ntt() {
    let mut a = secret_rqhat();
    lanes_rqhat_intt(&mut a);
    black_box(&a);
}

#[checkct]
fn rqhat_mul() {
    black_box(lanes_rqhat_mul(&secret_rqhat(), &secret_rqhat()));
}

#[checkct]
fn response_norm_mask() {
    black_box(response_norm(&[secret_rq(), secret_rq()], 1_318_888));
}

#[cfg(lav_checkct_diagnostics)]
#[checkct]
fn gaussian_cdt() {
    let mut input = [0u8; 64];
    PrivateRng.fill_bytes(&mut input);
    #[cfg(target_arch = "x86_64")]
    // SAFETY: this driver models the x86-64 prover on a CPU with AVX2 and FMA.
    let samples = unsafe { cdt(&input) };
    #[cfg(target_arch = "aarch64")]
    let samples = cdt(&input);
    black_box(samples);
}

#[cfg(lav_checkct_diagnostics)]
#[checkct]
fn bernoulli_rejection_mask() {
    let mut bytes = [0u8; 8];
    PrivateRng.fill_bytes(&mut bytes);
    let x = PrivateRng.next_u64() as i64;
    #[cfg(target_arch = "x86_64")]
    // SAFETY: the prover's CPU feature check requires SSE4.1.
    let mask = unsafe { bernoulli_phieta(x, &bytes) };
    #[cfg(target_arch = "aarch64")]
    let mask = bernoulli_phieta(x, &bytes);
    black_box(mask);
}
