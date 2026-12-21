//! Four-lane execution of the LANES butterfly schedule.

use super::{Q, narrow, widen};
use core::arch::aarch64::{
    int32x4_t, vaddq_s32, vdupq_n_s32, vld1q_s32, vreinterpretq_s32_u32, vst1q_s32, vsubq_s32,
};
use module_lattice::simd::{
    RoundedFactor32,
    neon::{Factor32, canonical32, multiply32},
};

factors!(RoundedFactor32<Q>);

#[inline]
#[target_feature(enable = "neon")]
fn canonical(value: int32x4_t) -> int32x4_t {
    vreinterpretq_s32_u32(canonical32::<Q>(value))
}

#[allow(unsafe_code, reason = "the slice contains four coefficients")]
#[inline]
#[target_feature(enable = "neon")]
fn load(values: &[i32]) -> int32x4_t {
    assert_eq!(values.len(), 4);
    // SAFETY: every stage divides into complete four-coefficient chunks.
    unsafe { vld1q_s32(values.as_ptr()) }
}

#[allow(unsafe_code, reason = "the slice contains four coefficients")]
#[inline]
#[target_feature(enable = "neon")]
fn store(values: &mut [i32], lanes: int32x4_t) {
    assert_eq!(values.len(), 4);
    // SAFETY: every stage divides into complete four-coefficient chunks.
    unsafe { vst1q_s32(values.as_mut_ptr(), lanes) }
}

#[inline]
#[target_feature(enable = "neon")]
fn forward_stage<const GROUPS: usize, const CONVERT: bool>(values: &mut [i32; 128]) {
    const { assert!(GROUPS.is_power_of_two() && GROUPS <= 16) }
    let q = vdupq_n_s32(Q as i32);
    let scale = Factor32::splat(FORWARD_SCALE);
    for (group, &root) in values
        .chunks_exact_mut(128 / GROUPS)
        .zip(&FORWARD[GROUPS..2 * GROUPS])
    {
        let root = Factor32::splat(root);
        let (low, high) = group.split_at_mut(64 / GROUPS);
        for (low, high) in low.chunks_exact_mut(4).zip(high.chunks_exact_mut(4)) {
            let mut x = load(low);
            let y = load(high);

            // The first twiddle converts y to Plantard scale. Apply R to
            // x separately, then keep both representatives in [0, q).
            if CONVERT {
                x = canonical(multiply32::<Q>(x, scale));
            }
            let t = canonical(multiply32::<Q>(y, root));

            // Both signed combinations lie in [-q,q), so adding q only
            // to negative lanes yields canonical values for the next stage.
            let sum = canonical(vsubq_s32(vaddq_s32(x, t), q));
            let difference = canonical(vsubq_s32(x, t));
            store(low, sum);
            store(high, difference);
        }
    }
}

#[inline]
#[target_feature(enable = "neon")]
fn inverse_stage<const GROUPS: usize, const NORMALIZE: bool>(values: &mut [i32; 128]) {
    const { assert!(GROUPS.is_power_of_two() && GROUPS <= 16) }
    let q = vdupq_n_s32(Q as i32);
    let scale = Factor32::splat(INVERSE_SCALE);
    for (group, &root) in values
        .chunks_exact_mut(128 / GROUPS)
        .zip(&INVERSE[GROUPS..2 * GROUPS])
    {
        let root = Factor32::splat(root);
        let (low, high) = group.split_at_mut(64 / GROUPS);
        for (low, high) in low.chunks_exact_mut(4).zip(high.chunks_exact_mut(4)) {
            let x = load(low);
            let y = load(high);

            // Reduce the sum at each stage; a five-stage unreduced sum
            // of canonical qHAT residues would not fit a signed lane.
            let mut sum = canonical(vsubq_s32(vaddq_s32(x, y), q));
            let difference = canonical(multiply32::<Q>(vsubq_s32(x, y), root));

            // Both branches remove the accumulated factor 32 and the
            // Plantard scale R in the final stage.
            if NORMALIZE {
                sum = canonical(multiply32::<Q>(sum, scale));
            }
            store(low, sum);
            store(high, difference);
        }
    }
}

#[target_feature(enable = "neon")]
pub(super) fn forward(coefficients: &mut [i64; 128]) {
    let mut values = narrow(coefficients);
    forward_stage::<1, true>(&mut values);
    forward_stage::<2, false>(&mut values);
    forward_stage::<4, false>(&mut values);
    forward_stage::<8, false>(&mut values);
    forward_stage::<16, false>(&mut values);
    widen(coefficients, values);
}

#[target_feature(enable = "neon")]
pub(super) fn inverse(coefficients: &mut [i64; 128]) {
    let mut values = narrow(coefficients);
    inverse_stage::<16, false>(&mut values);
    inverse_stage::<8, false>(&mut values);
    inverse_stage::<4, false>(&mut values);
    inverse_stage::<2, false>(&mut values);
    inverse_stage::<1, true>(&mut values);
    widen(coefficients, values);
}
