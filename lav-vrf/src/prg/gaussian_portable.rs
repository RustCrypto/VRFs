//! Portable Gaussian sampler.
//!
//! This is a lane-by-lane translation of `gaussian_avx` and must stay bit
//! identical to it. Each AVX2 operation maps to the scalar operation with the
//! same IEEE 754 or two's-complement result. Where Rust and x86 differ, the
//! x86 behavior is emulated without branching: variable shifts of 64 or more
//! bits yield zero, and out-of-range `f64` to `i32` conversion yields
//! `i32::MIN`.
//!
//! Floating point must not be contracted or reassociated: the CDT/Bernoulli
//! sampler evaluates its polynomial with fused multiply-add, and the rejection
//! sampler with a separate multiply and add. Rust never contracts on its own,
//! so `f64::mul_add` marks the fused steps. Only targets with a hardware fused
//! multiply-add may use this backend: a software fallback is slow and need not
//! run in constant time.

use super::{
    aes256ctr::Aes256Ctr,
    gaussian::{
        CDT, EXP_COEFFS, K_PHIETA, K_PHIETA_M, K_S1, K_S2, REJ_MU, S2_UNIFORM_LIMIT,
        S2_UNIFORM_WORDS, accept, barrett, inv_square, mod7, reduce_s2, rej_bernoulli_compare,
        uniform_samples_and_signs,
    },
};

// The pinned checkct toolchain exposes the same floor and fused multiply-add
// implementations in core that the hosted f64 methods call.
#[cfg(lav_checkct)]
use core::f64::math;
#[cfg(not(lav_checkct))]
use core::primitive::f64 as math;

type U64x4 = [u64; 4];

/// All ones if `a == b`, else zero (`_mm256_cmpeq_epi64`).
#[inline(always)]
fn eq_mask(a: u64, b: u64) -> u64 {
    let d = a ^ b;
    ((d | d.wrapping_neg()) >> 63).wrapping_sub(1)
}

/// `1 << count`, or zero if `count >= 64` (`_mm256_sllv_epi64`).
#[inline(always)]
fn shl1_or_zero(count: u64) -> u64 {
    let in_range = (count >> 6).wrapping_sub(1) >> 63;
    (1 << (count & 63)) & in_range.wrapping_neg()
}

/// Product of the low 32 bits of each operand (`_mm256_mul_epu32`).
#[inline(always)]
fn mul_epu32(a: u64, b: u64) -> u64 {
    u64::from(a as u32) * u64::from(b as u32)
}

/// Low 32 bits of `_mm_cvtpd_epi32` for an integral `x`. Out-of-range values
/// and NaN give `0x8000_0000`, where Rust's `as` would saturate.
#[inline(always)]
fn cvt_i32(x: f64) -> u32 {
    let in_range = (x >= -2_147_483_648.0) & (x < 2_147_483_648.0);
    let out_of_range = u32::from(in_range).wrapping_sub(1);
    (x as i32 as u32) & !out_of_range | 0x8000_0000 & out_of_range
}

#[inline(always)]
fn load_le(bytes: &[u8; 32]) -> U64x4 {
    core::array::from_fn(|i| u64::from_le_bytes(bytes[8 * i..8 * (i + 1)].try_into().unwrap()))
}

#[inline]
pub(super) fn cdt_sampler(r: &[u8; 64]) -> U64x4 {
    let r1 = load_le(r.first_chunk().unwrap());
    let r2 = load_le(r.last_chunk().unwrap());
    core::array::from_fn(|i| {
        let r1 = r1[i] & i64::MAX as u64;
        let r2 = r2[i] & i64::MAX as u64;
        let mut x = 0u64;
        for &[lo, hi] in CDT {
            let lt_lo = r1.wrapping_sub(lo as u64);
            let lt_hi = r2.wrapping_sub(hi as u64);
            let lt = (lt_lo & eq_mask(r2, hi as u64)) | lt_hi;
            x = x.wrapping_add(lt >> 63);
        }
        x
    })
}

#[inline]
fn bernoulli_sampler(x: U64x4, r: &[u8; 36], k_2_inv: f64) -> U64x4 {
    let from_int_bias = (1u64 << 52) as f64;
    let to_int_bias = (3u64 << 51) as f64;
    let r_words = load_le(r.first_chunk().unwrap());
    core::array::from_fn(|i| {
        let vx = f64::from_bits(x[i] | from_int_bias.to_bits()) - from_int_bias;
        let vx = vx * k_2_inv;
        let vx_1 = math::floor(vx);
        let vt = (vx_1 + to_int_bias)
            .to_bits()
            .wrapping_sub(to_int_bias.to_bits())
            << 52;
        let vx_2 = vx - vx_1;
        let mut sum = EXP_COEFFS[0];
        for &coefficient in &EXP_COEFFS[1..] {
            sum = math::mul_add(sum, vx_2, coefficient);
        }
        let res = vt.wrapping_add(sum.to_bits());
        let res_mantissa = res & ((1 << 52) - 1) | 1 << 52;
        let res_exponent =
            shl1_or_zero((res >> 52).wrapping_add((8i64 * 9 - 53 - 1023 + 1) as u64));
        let r_mantissa = r_words[i] & ((1 << 53) - 1);
        let r_exponent = r_words[i] >> 53 | u64::from(r[32 + i]) << (64 - 53);
        let k = r_mantissa.wrapping_sub(res_mantissa) & r_exponent.wrapping_sub(res_exponent);
        k | eq_mask(res, 1f64.to_bits())
    })
}

fn gaussian_sampler<const BYTES: usize, const WIDTH: usize, const K: u64, T>(
    out: &mut [T],
    ctx: &mut Aes256Ctr,
    uniform_words: usize,
    limit: u64,
    reduce: impl Fn(u64) -> u64,
    cast: impl Fn(u64) -> T,
) {
    let k_2_inv = const { -inv_square(K) };
    let mut random = [0; BYTES];
    let mut written = 0;
    while written < out.len() {
        ctx.fill(&mut random);
        // Two 100-byte CDT/Bernoulli inputs, then uniform draws, then a sign byte.
        let (halves, tail) = random.split_at(200);
        let Some((uniform, mut signs)) =
            uniform_samples_and_signs::<WIDTH>(tail, uniform_words, limit, &reduce)
        else {
            // Too few accepted words. Discard the batch before consuming its sign bits.
            continue;
        };
        for (bytes, words) in halves.chunks_exact(100).zip(uniform.chunks_exact(4)) {
            let (cdt, bernoulli) = bytes.split_at(64);
            let x = cdt_sampler(cdt.try_into().unwrap()).map(|x| mul_epu32(x, K));
            let y: &U64x4 = words.try_into().unwrap();
            let z: U64x4 = core::array::from_fn(|i| x[i].wrapping_add(y[i]));
            let b_in = core::array::from_fn(|i| mul_epu32(z[i].wrapping_add(x[i]), y[i]));
            let b = bernoulli_sampler(b_in, bernoulli.try_into().unwrap(), k_2_inv);
            for (z, mask) in z.into_iter().zip(b) {
                if accept(out, &mut written, z, mask, &mut signs, &cast) {
                    return;
                }
            }
        }
    }
}

pub fn gaussian_sampler_s1(out: &mut [i16], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<256, 1, K_S1, _>(out, ctx, 34, 252, mod7, |x| x as i16);
}

pub fn gaussian_sampler_s2(out: &mut [i16], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<256, 3, K_S2, _>(
        out,
        ctx,
        S2_UNIFORM_WORDS,
        S2_UNIFORM_LIMIT,
        reduce_s2,
        |x| x as i16,
    );
}

pub fn gaussian_sampler_phieta_m(out: &mut [i64], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<320, 5, K_PHIETA_M, _>(
        out,
        ctx,
        15,
        1_099_510_911_892,
        |x| barrett(x, 895_621, 40, K_PHIETA_M),
        |x| x as i64,
    );
}

pub fn gaussian_sampler_phieta(out: &mut [i64], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<320, 5, K_PHIETA, _>(
        out,
        ctx,
        15,
        1_099_511_537_224,
        |x| barrett(x, 4_248_302, 40, K_PHIETA),
        |x| x as i64,
    );
}

#[inline]
pub(super) fn rej_bernoulli_sampler(x: i64, r: &[u8; 8], k_2_inv: f64) -> u64 {
    let vx = x as f64 * k_2_inv - REJ_MU;
    let vx_1 = math::floor(vx);
    let vt = u64::from(cvt_i32(vx_1)) << 52;
    let vx_2 = vx - vx_1;
    let mut sum = EXP_COEFFS[0];
    for &coefficient in &EXP_COEFFS[1..] {
        // Not fused: the reference rounds the product before the addition.
        sum = sum * vx_2 + coefficient;
    }
    rej_bernoulli_compare(vt.wrapping_add(sum.to_bits()), r)
}

fn rej(x: i64, k_2_inv: f64, ctx: &mut Aes256Ctr) -> u64 {
    let mut r = [0; 64];
    ctx.fill(&mut r);
    rej_bernoulli_sampler(x, r.first_chunk().unwrap(), k_2_inv)
}

pub fn rej_phieta_m(x: i64, ctx: &mut Aes256Ctr) -> u64 {
    rej(x, const { inv_square(K_PHIETA_M) }, ctx)
}

pub fn rej_phieta(x: i64, ctx: &mut Aes256Ctr) -> u64 {
    rej(x, const { inv_square(K_PHIETA) }, ctx)
}

#[cfg(test)]
mod reference_tests {
    use super::*;

    #[test]
    fn cdt_thresholds() {
        // The C table is in descending order with two 63-bit limbs per entry.
        for (i, &[lo, hi]) in CDT.iter().enumerate() {
            let (lo, hi) = (lo as u64, hi as u64);
            let lows = [lo - 1, lo, lo + 1, u64::MAX];
            let highs = [hi, hi | (1 << 63), hi, u64::MAX];
            let mut draws = [0; 64];
            for (dst, word) in draws.chunks_exact_mut(8).zip(lows.into_iter().chain(highs)) {
                dst.copy_from_slice(&word.to_le_bytes());
            }
            let i = i as u64;
            assert_eq!(cdt_sampler(&draws), [i + 1, i, i, 0]);
        }
    }

    #[test]
    fn bernoulli_rounding() {
        // Decisions from bernoulli_sampler and rej_bernoulli_sampler in
        // https://github.com/tarcieri/lav/blob/64574f85c576679eb3216ca71079829b0ede2b11/prg/gaussian_avx.c
        // At these draws changing either kernel's rounding flips an acceptance decision.
        let s2_cutoff = 0x001f_fff0_ad3c_1a4f_u64;
        let mut draws = [0; 36];
        let words = [s2_cutoff - 1, s2_cutoff, s2_cutoff + 1, u64::MAX];
        for (dst, word) in draws[..32].chunks_exact_mut(8).zip(words) {
            dst.copy_from_slice(&word.to_le_bytes());
        }
        let masks = bernoulli_sampler([1, 1, 1, 0], &draws, -inv_square(K_S2));
        assert_eq!(masks.map(|m| m >> 63), [1, 0, 0, 1]);

        let rej_cutoff = 0x0017_7671_debc_7176_u64;
        for (draw, rejected) in [(rej_cutoff - 1, 0), (rej_cutoff, 1)] {
            let mask = rej_bernoulli_sampler(27, &draw.to_le_bytes(), inv_square(K_PHIETA));
            assert_eq!(mask >> 63, rejected);
        }
    }
}

#[cfg(all(test, any(target_arch = "x86", target_arch = "x86_64")))]
mod tests {
    //! The portable backend must match the AVX2 backend bit for bit.

    use super::{super::gaussian_avx as avx, *};

    fn has_avx2() -> bool {
        is_x86_feature_detected!("avx2")
            && is_x86_feature_detected!("fma")
            && is_x86_feature_detected!("sse4.1")
    }

    fn rng(seed: u64) -> Aes256Ctr {
        let mut key = [0x4c; 32];
        key[..8].copy_from_slice(&seed.to_le_bytes());
        Aes256Ctr::new(&key, seed)
    }

    fn next_u64(ctx: &mut Aes256Ctr) -> u64 {
        let mut bytes = [0; 8];
        ctx.fill(&mut bytes);
        u64::from_le_bytes(bytes)
    }

    #[test]
    #[expect(unsafe_code)]
    fn samplers_match_avx2() {
        if !has_avx2() {
            return;
        }
        type Sampler<T> = (
            fn(&mut [T], &mut Aes256Ctr),
            unsafe fn(&mut [T], &mut Aes256Ctr),
        );
        let small: [Sampler<i16>; 2] = [
            (gaussian_sampler_s1, avx::gaussian_sampler_s1),
            (gaussian_sampler_s2, avx::gaussian_sampler_s2),
        ];
        let wide: [Sampler<i64>; 2] = [
            (gaussian_sampler_phieta, avx::gaussian_sampler_phieta),
            (gaussian_sampler_phieta_m, avx::gaussian_sampler_phieta_m),
        ];
        for seed in 0..64 {
            for (portable, simd) in small {
                let (mut a, mut b) = ([0; 4096], [0; 4096]);
                portable(&mut a, &mut rng(seed));
                // SAFETY: `has_avx2` checked every target feature of the AVX2 backend.
                unsafe { simd(&mut b, &mut rng(seed)) };
                assert_eq!(a, b, "seed {seed}");
            }
            let rejections: [(
                fn(i64, &mut Aes256Ctr) -> u64,
                unsafe fn(i64, &mut Aes256Ctr) -> u64,
            ); 2] = [
                (rej_phieta, avx::rej_phieta),
                (rej_phieta_m, avx::rej_phieta_m),
            ];
            for (portable, simd) in rejections {
                let (mut a, mut b) = (rng(seed), rng(seed));
                for x in (-1i64 << 36..1 << 40).step_by(1 << 30) {
                    // SAFETY: `has_avx2` checked every target feature of the AVX2 backend.
                    let expected = unsafe { simd(x, &mut b) };
                    assert_eq!(portable(x, &mut a), expected, "seed {seed}, x {x}");
                }
            }
            for (portable, simd) in wide {
                let (mut a, mut b) = ([0; 4096], [0; 4096]);
                portable(&mut a, &mut rng(seed));
                // SAFETY: `has_avx2` checked every target feature of the AVX2 backend.
                unsafe { simd(&mut b, &mut rng(seed)) };
                assert_eq!(a, b, "seed {seed}");
            }
        }
    }

    #[test]
    #[expect(unsafe_code)]
    fn conversion_matches_avx2() {
        if !has_avx2() {
            return;
        }
        let edges = [
            2_147_483_647.0,
            2_147_483_648.0,
            -2_147_483_648.0,
            -2_147_483_649.0,
        ];
        let specials = [
            0.0,
            -0.0,
            1e300,
            -1e300,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ];
        let mut ctx = rng(7);
        let random = (0..100_000).map(|i| (next_u64(&mut ctx) as i64 >> (i % 64)) as f64);
        for x in edges.into_iter().chain(specials).chain(random) {
            // SAFETY: `has_avx2` checked every target feature of the AVX2 backend.
            let expected = unsafe { avx::cvt_i32(x) };
            assert_eq!(cvt_i32(x), expected, "{x}");
        }
    }

    // Also drive the floating-point kernels with inputs outside the ranges the
    // samplers produce, to cover shift counts of 64 or more and out-of-range
    // integer conversions.
    #[test]
    #[expect(unsafe_code)]
    fn kernels_match_avx2() {
        if !has_avx2() {
            return;
        }
        let k_2_invs = [K_S1, K_S2, K_PHIETA_M, K_PHIETA].map(|k| -inv_square(k));
        let mut ctx = rng(u64::MAX);
        for i in 0..200_000u64 {
            let bits = (i % 53) as u32;
            let x: [u64; 4] = core::array::from_fn(|_| next_u64(&mut ctx) >> (63 - bits) >> 1);
            let mut r = [0; 36];
            ctx.fill(&mut r);
            let k_2_inv = k_2_invs[i as usize % 4];
            // SAFETY: `has_avx2` checked every target feature of the AVX2 backend.
            let expected = unsafe { avx::bernoulli_lanes(x, &r, k_2_inv) };
            assert_eq!(bernoulli_sampler(x, &r, k_2_inv), expected, "{x:?}");

            let r = r.first_chunk().unwrap();
            for k in [K_PHIETA_M, K_PHIETA] {
                // The shared comparison shifts by `12 + floor(x / k^2 - REJ_MU)`,
                // which must lie in 0..64.
                let unit = (next_u64(&mut ctx) >> 11) as f64 / (1u64 << 53) as f64;
                let x = ((unit * 62.0 - 10.5) * (k * k) as f64) as i64;
                let k_2_inv = inv_square(k);
                // SAFETY: `has_avx2` checked every target feature of the AVX2 backend.
                let expected = unsafe { avx::rej_bernoulli(x, r, k_2_inv) };
                assert_eq!(rej_bernoulli_sampler(x, r, k_2_inv), expected, "{x}");
            }
        }
    }
}
