//! Eight-lane execution of the LANES butterfly schedule.

use super::{Q, narrow, widen};
use arch::{
    __m256i, _mm_loadu_si128, _mm_storeu_si128, _mm256_add_epi32, _mm256_castsi256_si128,
    _mm256_loadu_si256, _mm256_set1_epi32, _mm256_storeu_si256, _mm256_sub_epi32,
    _mm256_zextsi128_si256,
};
#[cfg(target_arch = "x86")]
use core::arch::x86 as arch;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64 as arch;
use module_lattice::simd::{
    MontgomeryFactor32,
    avx2::{Factor32, canonical32, multiply32},
};

factors!(MontgomeryFactor32<Q>);

/// The last stage has four coefficients per half; other stages have at least eight.
#[allow(unsafe_code, reason = "the slice contains all loaded coefficients")]
#[inline]
#[target_feature(enable = "avx2")]
fn load(values: &[i32]) -> __m256i {
    assert!(values.len() == 4 || values.len() == 8);
    // SAFETY: each caller supplies a full eight-lane chunk, or the final
    // four-lane half. The unused high lanes in the latter case are zero.
    unsafe {
        if values.len() == 4 {
            _mm256_zextsi128_si256(_mm_loadu_si128(values.as_ptr().cast()))
        } else {
            _mm256_loadu_si256(values.as_ptr().cast())
        }
    }
}

#[allow(unsafe_code, reason = "the slice contains all stored coefficients")]
#[inline]
#[target_feature(enable = "avx2")]
fn store(values: &mut [i32], lanes: __m256i) {
    assert!(values.len() == 4 || values.len() == 8);
    // SAFETY: the matching load accepted either four or eight coefficients.
    unsafe {
        if values.len() == 4 {
            _mm_storeu_si128(values.as_mut_ptr().cast(), _mm256_castsi256_si128(lanes));
        } else {
            _mm256_storeu_si256(values.as_mut_ptr().cast(), lanes);
        }
    }
}

#[inline]
#[target_feature(enable = "avx2")]
fn forward_stage<const GROUPS: usize, const CONVERT: bool>(values: &mut [i32; 128]) {
    const { assert!(GROUPS.is_power_of_two() && GROUPS <= 16) }
    let q = _mm256_set1_epi32(Q as i32);
    let scale = Factor32::splat(FORWARD_SCALE);
    for (group, &root) in values
        .chunks_exact_mut(128 / GROUPS)
        .zip(&FORWARD[GROUPS..2 * GROUPS])
    {
        let root = Factor32::splat(root);
        let (low, high) = group.split_at_mut(64 / GROUPS);
        for (low, high) in low.chunks_mut(8).zip(high.chunks_mut(8)) {
            let mut x = load(low);
            let y = load(high);

            // The first twiddle converts y to Plantard scale. Apply R to
            // x separately, then keep both representatives in [0, q).
            if CONVERT {
                x = canonical32::<Q>(multiply32::<Q>(x, scale));
            }
            let t = canonical32::<Q>(multiply32::<Q>(y, root));

            // With x,t in [0,q), x+t-q and x-t lie in [-q,q). A single
            // conditional correction therefore canonicalizes each branch.
            let sum = canonical32::<Q>(_mm256_sub_epi32(_mm256_add_epi32(x, t), q));
            let difference = canonical32::<Q>(_mm256_sub_epi32(x, t));
            store(low, sum);
            store(high, difference);
        }
    }
}

#[inline]
#[target_feature(enable = "avx2")]
fn inverse_stage<const GROUPS: usize, const NORMALIZE: bool>(values: &mut [i32; 128]) {
    const { assert!(GROUPS.is_power_of_two() && GROUPS <= 16) }
    let q = _mm256_set1_epi32(Q as i32);
    let scale = Factor32::splat(INVERSE_SCALE);
    for (group, &root) in values
        .chunks_exact_mut(128 / GROUPS)
        .zip(&INVERSE[GROUPS..2 * GROUPS])
    {
        let root = Factor32::splat(root);
        let (low, high) = group.split_at_mut(64 / GROUPS);
        for (low, high) in low.chunks_mut(8).zip(high.chunks_mut(8)) {
            let x = load(low);
            let y = load(high);

            // Reduce the sum immediately. This bounds every stage by q;
            // leaving all five sums unreduced would exceed a signed lane.
            let mut sum = canonical32::<Q>(_mm256_sub_epi32(_mm256_add_epi32(x, y), q));
            let difference = canonical32::<Q>(multiply32::<Q>(_mm256_sub_epi32(x, y), root));

            // The final inverse root already contains 1/(32*R). The sum
            // needs the same normalization to return ordinary coefficients.
            if NORMALIZE {
                sum = canonical32::<Q>(multiply32::<Q>(sum, scale));
            }
            store(low, sum);
            store(high, difference);
        }
    }
}

#[target_feature(enable = "avx2")]
pub(super) fn forward(coefficients: &mut [i64; 128]) {
    let mut values = narrow(coefficients);
    forward_stage::<1, true>(&mut values);
    forward_stage::<2, false>(&mut values);
    forward_stage::<4, false>(&mut values);
    forward_stage::<8, false>(&mut values);
    forward_stage::<16, false>(&mut values);
    widen(coefficients, values);
}

#[target_feature(enable = "avx2")]
pub(super) fn inverse(coefficients: &mut [i64; 128]) {
    let mut values = narrow(coefficients);
    inverse_stage::<16, false>(&mut values);
    inverse_stage::<8, false>(&mut values);
    inverse_stage::<4, false>(&mut values);
    inverse_stage::<2, false>(&mut values);
    inverse_stage::<1, true>(&mut values);
    widen(coefficients, values);
}
