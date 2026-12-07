use super::{
    aes256ctr::Aes256Ctr,
    gaussian::{
        CDT, EXP_COEFFS, K_PHIETA, K_PHIETA_M, K_S1, K_S2, REJ_MU, S2_UNIFORM_LIMIT,
        S2_UNIFORM_WORDS, accept, barrett, inv_square, mod7, reduce_s2, rej_bernoulli_compare,
        uniform_samples_and_signs,
    },
};

use arch::{
    __m128d, __m128i, __m256d, __m256i, _mm_add_epi64, _mm_add_sd, _mm_castpd_si128,
    _mm_cvtpd_epi32, _mm_extract_epi32, _mm_floor_pd, _mm_mul_sd, _mm_set_sd, _mm_slli_epi64,
    _mm_srli_si128, _mm_sub_sd, _mm256_add_epi64, _mm256_add_pd, _mm256_and_si256,
    _mm256_castpd_si256, _mm256_castsi256_pd, _mm256_cmpeq_epi64, _mm256_extracti128_si256,
    _mm256_floor_pd, _mm256_fmadd_pd, _mm256_mul_epu32, _mm256_mul_pd, _mm256_or_si256,
    _mm256_set_epi64x, _mm256_set1_epi64x, _mm256_set1_pd, _mm256_setr_epi64x,
    _mm256_setzero_si256, _mm256_slli_epi64, _mm256_sllv_epi64, _mm256_srli_epi64,
    _mm256_sub_epi64, _mm256_sub_pd,
};
#[cfg(target_arch = "x86")]
use core::arch::x86 as arch;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64 as arch;

#[inline]
#[target_feature(enable = "avx2")]
fn load_le(bytes: &[u8; 32]) -> __m256i {
    let [a, b, c, d] = core::array::from_fn(|i| {
        i64::from_le_bytes(bytes[8 * i..8 * (i + 1)].try_into().unwrap())
    });
    _mm256_setr_epi64x(a, b, c, d)
}

// `_mm_extract_epi64` is x86_64-only.
#[inline]
#[target_feature(enable = "sse4.1")]
fn low_u64(v: __m128i) -> u64 {
    let lo = _mm_extract_epi32::<0>(v) as u32;
    let hi = _mm_extract_epi32::<1>(v) as u32;
    u64::from(lo) | (u64::from(hi) << 32)
}

#[inline]
#[target_feature(enable = "avx2")]
pub(super) fn to_words(v: __m256i) -> [u64; 4] {
    let lo = _mm256_extracti128_si256::<0>(v);
    let hi = _mm256_extracti128_si256::<1>(v);
    [
        low_u64(lo),
        low_u64(_mm_srli_si128::<8>(lo)),
        low_u64(hi),
        low_u64(_mm_srli_si128::<8>(hi)),
    ]
}

#[inline]
#[target_feature(enable = "avx2,fma")]
pub(super) fn cdt_sampler(r: &[u8; 64]) -> __m256i {
    let mut x = _mm256_setzero_si256();
    let r1 = load_le(r.first_chunk().unwrap());
    let r2 = load_le(r.last_chunk().unwrap());
    let mask = _mm256_set1_epi64x(i64::MAX);
    let r1 = _mm256_and_si256(r1, mask);
    let r2 = _mm256_and_si256(r2, mask);
    for &[lo, hi] in CDT {
        let hi = _mm256_set1_epi64x(hi);
        let lt_lo = _mm256_sub_epi64(r1, _mm256_set1_epi64x(lo));
        let lt_hi = _mm256_sub_epi64(r2, hi);
        let eq_hi = _mm256_cmpeq_epi64(r2, hi);
        let lt = _mm256_or_si256(_mm256_and_si256(lt_lo, eq_hi), lt_hi);
        x = _mm256_add_epi64(x, _mm256_srli_epi64(lt, 63));
    }
    x
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn bernoulli_sampler(
    x: __m256i,
    r: &[u8; 36],
    v_k_2_inv: __m256d,
) -> __m256i {
    let from_int_bias = _mm256_set1_pd((1u64 << 52) as f64);
    let to_int_bias = _mm256_set1_pd((3u64 << 51) as f64);
    let x = _mm256_or_si256(x, _mm256_castpd_si256(from_int_bias));
    let vx = _mm256_sub_pd(_mm256_castsi256_pd(x), from_int_bias);
    let vx = _mm256_mul_pd(vx, v_k_2_inv);
    let vx_1 = _mm256_floor_pd(vx);
    let vx_2 = _mm256_add_pd(vx_1, to_int_bias);
    let vt = _mm256_sub_epi64(
        _mm256_castpd_si256(vx_2),
        _mm256_castpd_si256(to_int_bias),
    );
    let vt = _mm256_slli_epi64(vt, 52 as ::core::ffi::c_int);
    let vx_2 = _mm256_sub_pd(vx, vx_1);
    let mut vsum = _mm256_set1_pd(EXP_COEFFS[0]);
    for &coefficient in &EXP_COEFFS[1..] {
        vsum = _mm256_fmadd_pd(vsum, vx_2, _mm256_set1_pd(coefficient));
    }
    let vres = _mm256_add_epi64(vt, _mm256_castpd_si256(vsum));
    let vres_mantissa = _mm256_and_si256(vres, _mm256_set1_epi64x((1 << 52) - 1));
    let vres_mantissa = _mm256_or_si256(vres_mantissa, _mm256_set1_epi64x(1 << 52));
    let vres_exponent = _mm256_srli_epi64(vres, 52 as ::core::ffi::c_int);
    let vres_exponent = _mm256_add_epi64(vres_exponent, _mm256_set1_epi64x(8 * 9 - 53 - 1023 + 1));
    let vres_exponent = _mm256_sllv_epi64(_mm256_set1_epi64x(1), vres_exponent);
    let vr_mantissa = load_le(r.first_chunk().unwrap());
    let vr_exponent = _mm256_srli_epi64(
        vr_mantissa,
        52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
    );
    let vr_mantissa = _mm256_and_si256(vr_mantissa, _mm256_set1_epi64x((1 << 53) - 1));
    let vr_exponent2 = _mm256_set_epi64x(
        r[35] as ::core::ffi::c_longlong,
        r[34] as ::core::ffi::c_longlong,
        r[33] as ::core::ffi::c_longlong,
        r[32] as ::core::ffi::c_longlong,
    );
    let vr_exponent2 = _mm256_slli_epi64(
        vr_exponent2,
        64 as ::core::ffi::c_int - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
    );
    let vr_exponent = _mm256_or_si256(vr_exponent, vr_exponent2);
    let vres_eq_1 = _mm256_cmpeq_epi64(vres, _mm256_castpd_si256(_mm256_set1_pd(1.0)));
    let vr_lt_vres_mantissa = _mm256_sub_epi64(vr_mantissa, vres_mantissa);
    let vr_lt_vres_exponent = _mm256_sub_epi64(vr_exponent, vres_exponent);
    let k = _mm256_and_si256(vr_lt_vres_mantissa, vr_lt_vres_exponent);
    _mm256_or_si256(k, vres_eq_1)
}
#[target_feature(enable = "avx2,fma")]
fn gaussian_sampler<const BYTES: usize, const WIDTH: usize, const K: u64, T>(
    out: &mut [T],
    ctx: &mut Aes256Ctr,
    uniform_words: usize,
    limit: u64,
    reduce: impl Fn(u64) -> u64,
    cast: impl Fn(u64) -> T,
) {
    let k = _mm256_set1_epi64x(K as i64);
    let k_2_inv = _mm256_set1_pd(const { -inv_square(K) });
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
            let x = _mm256_mul_epu32(cdt_sampler(cdt.try_into().unwrap()), k);
            let &[a, b, c, d] = words.first_chunk().unwrap();
            let y = _mm256_setr_epi64x(a as i64, b as i64, c as i64, d as i64);
            let z = _mm256_add_epi64(x, y);
            let b_in = _mm256_mul_epu32(_mm256_add_epi64(z, x), y);
            let b = bernoulli_sampler(b_in, bernoulli.try_into().unwrap(), k_2_inv);
            for (z, mask) in to_words(z).into_iter().zip(to_words(b)) {
                if accept(out, &mut written, z, mask, &mut signs, &cast) {
                    return;
                }
            }
        }
    }
}

/// Requires AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub fn gaussian_sampler_s1(out: &mut [i16], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<256, 1, K_S1, _>(out, ctx, 34, 252, mod7, |x| x as i16);
}

/// Requires AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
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

/// Requires AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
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

/// Requires AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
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

#[target_feature(enable = "sse4.1")]
fn rej_bernoulli_sampler(
    x: i64,
    r: &[u8; 8],
    v_k_2_inv: __m128d,
) -> u64 {
    let vx = _mm_set_sd(x as f64);
    let vx = _mm_mul_sd(vx, v_k_2_inv);
    let vx = _mm_sub_sd(vx, _mm_set_sd(REJ_MU));
    let vx_1 = _mm_floor_pd(vx);
    let vt = _mm_cvtpd_epi32(vx_1);
    let vt = _mm_slli_epi64(vt, 52 as ::core::ffi::c_int);
    let vx_2 = _mm_sub_sd(vx, vx_1);
    let mut vsum = _mm_set_sd(EXP_COEFFS[0]);
    for &coefficient in &EXP_COEFFS[1..] {
        vsum = _mm_add_sd(_mm_mul_sd(vsum, vx_2), _mm_set_sd(coefficient));
    }
    let vres = _mm_add_epi64(vt, _mm_castpd_si128(vsum));
    rej_bernoulli_compare(low_u64(vres), r)
}
#[target_feature(enable = "sse4.1")]
fn rej(x: i64, v_k_2_inv: __m128d, ctx: &mut Aes256Ctr) -> u64 {
    let mut r = [0; 64];
    ctx.fill(&mut r);
    rej_bernoulli_sampler(x, r.first_chunk().unwrap(), v_k_2_inv)
}

/// Requires SSE4.1.
#[target_feature(enable = "sse4.1")]
pub fn rej_phieta_m(x: i64, ctx: &mut Aes256Ctr) -> u64 {
    rej(x, _mm_set_sd(const { inv_square(K_PHIETA_M) }), ctx)
}

/// Requires SSE4.1.
#[target_feature(enable = "sse4.1")]
pub fn rej_phieta(x: i64, ctx: &mut Aes256Ctr) -> u64 {
    rej(x, _mm_set_sd(const { inv_square(K_PHIETA) }), ctx)
}

/// Lane-wise view of [`bernoulli_sampler`] for comparison with the portable backend.
#[cfg(test)]
#[target_feature(enable = "avx2,fma")]
pub(super) fn bernoulli_lanes(x: [u64; 4], r: &[u8; 36], k_2_inv: f64) -> [u64; 4] {
    let mut bytes = [0; 32];
    for (chunk, word) in bytes.chunks_exact_mut(8).zip(x) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    to_words(bernoulli_sampler(load_le(&bytes), r, _mm256_set1_pd(k_2_inv)))
}

/// Scalar view of [`rej_bernoulli_sampler`] for comparison with the portable backend.
#[cfg(any(test, all(lav_checkct, target_arch = "x86_64")))]
#[target_feature(enable = "sse4.1")]
pub(super) fn rej_bernoulli(x: i64, r: &[u8; 8], k_2_inv: f64) -> u64 {
    rej_bernoulli_sampler(x, r, _mm_set_sd(k_2_inv))
}

/// Low 32 bits of `_mm_cvtpd_epi32` for comparison with the portable backend.
#[cfg(test)]
#[target_feature(enable = "sse4.1")]
pub(super) fn cvt_i32(x: f64) -> u32 {
    low_u64(_mm_cvtpd_epi32(_mm_set_sd(x))) as u32
}
