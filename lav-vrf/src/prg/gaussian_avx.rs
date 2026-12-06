use crate::prg::aes256ctr::Aes256Ctr;

#[cfg(target_arch = "x86")]
use core::arch::x86 as arch;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64 as arch;
use arch::{
    __m128d, __m128i, __m256d, __m256i, _mm_add_epi64, _mm_add_sd, _mm_castpd_si128,
    _mm_cvtpd_epi32, _mm_floor_pd, _mm_mul_sd, _mm_set_sd, _mm_setzero_pd, _mm_setzero_si128,
    _mm_slli_epi64, _mm_storel_epi64, _mm_sub_sd, _mm256_add_epi64, _mm256_add_pd,
    _mm256_and_si256, _mm256_castpd_si256, _mm256_castsi256_pd, _mm256_cmpeq_epi64,
    _mm256_floor_pd, _mm256_fmadd_pd, _mm256_loadu_si256, _mm256_mul_epu32, _mm256_mul_pd,
    _mm256_or_si256, _mm256_set_epi64x, _mm256_set1_epi64x, _mm256_set1_pd, _mm256_setzero_pd,
    _mm256_setzero_si256, _mm256_slli_epi64, _mm256_sllv_epi64, _mm256_srli_epi64,
    _mm256_storeu_si256, _mm256_sub_epi64, _mm256_sub_pd,
};

pub type int64_t = i64;
pub type uint64_t = u64;

#[inline]
fn con_sub(x: uint64_t, q: uint64_t) -> uint64_t {
    return x
        .wrapping_sub(
            (1 as uint64_t ^ x.wrapping_sub(q) >> 63 as ::core::ffi::c_int)
                .wrapping_neg() & q,
        );
}

// Low and high 63-bit limbs of the cumulative distribution thresholds.
const CDT: &[[i64; 2]; 9] = &[
    [2200310400551559144, 3327841033070651387],
    [7912151619254726620, 380075531178589176],
    [5167367257772081627, 11604843442081400],
    [5081592746475748971, 90134450315532],
    [6522074513864805092, 175786317361],
    [2579734681240182346, 85801740],
    [8175784047440310133, 10472],
    [2947787991558061753, 0],
    [22489665999543, 0],
];

// Reference coefficients for 2^x on [0, 1], in descending degree order.
const EXP_COEFFS: &[f64; 10] = &[
    f64::from_bits(0x3e83_3b70_ffa2_c5d4),
    f64::from_bits(0x3eb4_a480_fda7_e6e1),
    f64::from_bits(0x3ef0_1b25_4493_363f),
    f64::from_bits(0x3f24_2e0e_0aa2_73cc),
    f64::from_bits(0x3f55_d8a2_334e_d31b),
    f64::from_bits(0x3f83_b2aa_56db_0f1a),
    f64::from_bits(0x3fac_6b08_e11f_c57e),
    f64::from_bits(0x3fce_bfbd_ff55_6072),
    f64::from_bits(0x3fe6_2e42_fefa_7fe6),
    1.0,
];

const K_S1: u64 = 7;
const K_S2: u64 = 308;
const K_PHIETA_M: u64 = 1_227_652;
const K_PHIETA: u64 = 258_812;
const REJ_MU: f64 = (1.0 + 1.0 / (2.0 * 12.0 * 12.0)) / core::f64::consts::LN_2;

const fn inv_square(k: u64) -> f64 {
    1.0 / (k * k) as f64
}

#[inline]
#[target_feature(enable = "avx2,fma")]
unsafe fn cdt_sampler(r: &[u8; 64]) -> __m256i {
    let mut x = _mm256_setzero_si256();
    // SAFETY: each half of the 64-byte input holds one unaligned SIMD load.
    let r1 = unsafe { _mm256_loadu_si256(r.as_ptr().cast()) };
    let r2 = unsafe { _mm256_loadu_si256(r[32..].as_ptr().cast()) };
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
unsafe fn bernoulli_sampler(
    mut x: __m256i,
    r: &[u8; 36],
    v_k_2_inv: __m256d,
) -> __m256i {
    let mut vx: __m256d = _mm256_setzero_pd();
    let mut vx_1: __m256d = _mm256_setzero_pd();
    let mut vx_2: __m256d = _mm256_setzero_pd();
    let mut vt: __m256i = _mm256_setzero_si256();
    let mut k: __m256i = _mm256_setzero_si256();
    let mut vres: __m256i = _mm256_setzero_si256();
    let mut vres_mantissa: __m256i = _mm256_setzero_si256();
    let mut vres_exponent: __m256i = _mm256_setzero_si256();
    let mut vr_mantissa: __m256i = _mm256_setzero_si256();
    let mut vr_exponent: __m256i = _mm256_setzero_si256();
    let mut vr_exponent2: __m256i = _mm256_setzero_si256();
    let mut vres_eq_1: __m256i = _mm256_setzero_si256();
    let mut vr_lt_vres_mantissa: __m256i = _mm256_setzero_si256();
    let mut vr_lt_vres_exponent: __m256i = _mm256_setzero_si256();
    let from_int_bias = _mm256_set1_pd((1u64 << 52) as f64);
    let to_int_bias = _mm256_set1_pd((3u64 << 51) as f64);
    x = _mm256_or_si256(x, _mm256_castpd_si256(from_int_bias));
    vx = _mm256_sub_pd(_mm256_castsi256_pd(x), from_int_bias);
    vx = _mm256_mul_pd(vx, v_k_2_inv);
    vx_1 = _mm256_floor_pd(vx);
    vx_2 = _mm256_add_pd(vx_1, to_int_bias);
    vt = _mm256_sub_epi64(
        _mm256_castpd_si256(vx_2),
        _mm256_castpd_si256(to_int_bias),
    );
    vt = _mm256_slli_epi64(vt, 52 as ::core::ffi::c_int);
    vx_2 = _mm256_sub_pd(vx, vx_1);
    let mut vsum = _mm256_set1_pd(EXP_COEFFS[0]);
    for &coefficient in &EXP_COEFFS[1..] {
        vsum = _mm256_fmadd_pd(vsum, vx_2, _mm256_set1_pd(coefficient));
    }
    vres = _mm256_add_epi64(vt, _mm256_castpd_si256(vsum));
    vres_mantissa = _mm256_and_si256(vres, _mm256_set1_epi64x((1 << 52) - 1));
    vres_mantissa = _mm256_or_si256(vres_mantissa, _mm256_set1_epi64x(1 << 52));
    vres_exponent = _mm256_srli_epi64(vres, 52 as ::core::ffi::c_int);
    vres_exponent = _mm256_add_epi64(vres_exponent, _mm256_set1_epi64x(8 * 9 - 53 - 1023 + 1));
    vres_exponent = _mm256_sllv_epi64(_mm256_set1_epi64x(1), vres_exponent);
    // SAFETY: the first 32 of the 36 input bytes hold the four mantissas.
    vr_mantissa = unsafe { _mm256_loadu_si256(r.as_ptr().cast()) };
    vr_exponent = _mm256_srli_epi64(
        vr_mantissa,
        52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
    );
    vr_mantissa = _mm256_and_si256(vr_mantissa, _mm256_set1_epi64x((1 << 53) - 1));
    vr_exponent2 = _mm256_set_epi64x(
        r[35] as ::core::ffi::c_longlong,
        r[34] as ::core::ffi::c_longlong,
        r[33] as ::core::ffi::c_longlong,
        r[32] as ::core::ffi::c_longlong,
    );
    vr_exponent2 = _mm256_slli_epi64(
        vr_exponent2,
        64 as ::core::ffi::c_int - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
    );
    vr_exponent = _mm256_or_si256(vr_exponent, vr_exponent2);
    vres_eq_1 = _mm256_cmpeq_epi64(vres, _mm256_castpd_si256(_mm256_set1_pd(1.0)));
    vr_lt_vres_mantissa = _mm256_sub_epi64(vr_mantissa, vres_mantissa);
    vr_lt_vres_exponent = _mm256_sub_epi64(vr_exponent, vres_exponent);
    k = _mm256_and_si256(vr_lt_vres_mantissa, vr_lt_vres_exponent);
    k = _mm256_or_si256(k, vres_eq_1);
    k
}
#[inline]
fn mod7(a: u64) -> u64 {
    let c = (a as u16).wrapping_mul(9363);
    u64::from((((c >> 8) + 1) * 7) >> 8)
}

#[inline]
fn barrett(x: u64, b: u64, shift: usize, q: u64) -> u64 {
    con_sub(x.wrapping_sub((x.wrapping_mul(b) >> shift).wrapping_mul(q)), q)
}

fn uniform_samples_and_signs<const WIDTH: usize>(
    bytes: &[u8],
    uniform_words: usize,
    limit: u64,
    reduce: impl Fn(u64) -> u64,
) -> Option<([u64; 8], u8)> {
    let (draws, tail) = bytes.split_at(uniform_words * WIDTH);
    let mut draws = draws.chunks_exact(WIDTH);
    let mut samples = [0; 8];
    for sample in &mut samples {
        loop {
            let mut word = [0; 8];
            word[..WIDTH].copy_from_slice(draws.next()?);
            let x = u64::from_le_bytes(word);
            if x < limit {
                *sample = reduce(x);
                break;
            }
        }
    }
    Some((samples, tail[0]))
}

#[target_feature(enable = "avx2,fma")]
unsafe fn gaussian_sampler<const BYTES: usize, const WIDTH: usize, const K: u64, T>(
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
            // SAFETY: each chunk contains exactly four u64 lanes.
            let y = unsafe { _mm256_loadu_si256(words.as_ptr().cast()) };
            let z = _mm256_add_epi64(x, y);
            let b_in = _mm256_mul_epu32(_mm256_add_epi64(z, x), y);
            let b = bernoulli_sampler(b_in, bernoulli.try_into().unwrap(), k_2_inv);
            let mut values = [0u64; 4];
            let mut masks = [0u64; 4];
            // SAFETY: each output array holds exactly one 32-byte unaligned store.
            unsafe {
                _mm256_storeu_si256(values.as_mut_ptr().cast(), z);
                _mm256_storeu_si256(masks.as_mut_ptr().cast(), b);
            }
            for (z, mask) in values.into_iter().zip(masks) {
                let sign = u64::from(signs & 1);
                signs >>= 1;
                // Accept zero for only one of its two possible signs.
                if (mask >> 63 != 0) & ((z | sign) != 0) {
                    let sign_mask = sign.wrapping_neg();
                    out[written] = cast((z ^ sign_mask).wrapping_sub(sign_mask));
                    written += 1;
                    if written == out.len() {
                        return;
                    }
                }
            }
        }
    }
}

/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub unsafe fn gaussian_sampler_s1(out: &mut [i16], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<256, 1, K_S1, _>(out, ctx, 34, 252, mod7, |x| x as i16);
}

/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub unsafe fn gaussian_sampler_s2(out: &mut [i16], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<256, 3, K_S2, _>(
        out,
        ctx,
        17,
        16_777_068,
        |x| barrett(x, 54_471, 24, K_S2),
        |x| x as i16,
    );
}

/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub unsafe fn gaussian_sampler_phieta_m(out: &mut [i64], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<320, 5, K_PHIETA_M, _>(
        out,
        ctx,
        15,
        1_099_510_911_892,
        |x| barrett(x, 895_621, 40, K_PHIETA_M),
        |x| x as i64,
    );
}

/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub unsafe fn gaussian_sampler_phieta(out: &mut [i64], ctx: &mut Aes256Ctr) {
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
unsafe fn rej_bernoulli_sampler(
    mut x: int64_t,
    r: &[u8; 8],
    v_k_2_inv: __m128d,
) -> uint64_t {
    let mut vx: __m128d = _mm_setzero_pd();
    let mut vx_1: __m128d = _mm_setzero_pd();
    let mut vx_2: __m128d = _mm_setzero_pd();
    let mut vt: __m128i = _mm_setzero_si128();
    let mut vres: __m128i = _mm_setzero_si128();
    let mut res: uint64_t = 0;
    let mut res_mantissa: uint64_t = 0;
    let mut res_exponent: uint64_t = 0;
    let mut r_mantissa: uint64_t = 0;
    let mut r_exponent: uint64_t = 0;
    let mut r1: uint64_t = 0;
    vx = _mm_set_sd(x as f64);
    vx = _mm_mul_sd(vx, v_k_2_inv);
    vx = _mm_sub_sd(vx, _mm_set_sd(REJ_MU));
    vx_1 = _mm_floor_pd(vx);
    vt = _mm_cvtpd_epi32(vx_1);
    vt = _mm_slli_epi64(vt, 52 as ::core::ffi::c_int);
    vx_2 = _mm_sub_sd(vx, vx_1);
    let mut vsum = _mm_set_sd(EXP_COEFFS[0]);
    for &coefficient in &EXP_COEFFS[1..] {
        vsum = _mm_add_sd(_mm_mul_sd(vsum, vx_2), _mm_set_sd(coefficient));
    }
    vres = _mm_add_epi64(vt, _mm_castpd_si128(vsum));
    // SAFETY: this intrinsic writes only the low eight bytes to the u64.
    unsafe { _mm_storel_epi64(core::ptr::from_mut(&mut res).cast(), vres) };
    res_mantissa = res
        & (((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong) as uint64_t
        | ((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int) as uint64_t;
    res_exponent = ((8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int
        - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
        - 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as uint64_t)
        .wrapping_add(res >> 52 as ::core::ffi::c_int);
    r1 = u64::from_le_bytes(*r);
    r_mantissa = r1
        & (((1 as ::core::ffi::c_longlong)
            << 52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong) as uint64_t;
    r_exponent = r1 >> 52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    return (res
        .wrapping_sub(
            ((1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int) as uint64_t,
        )
        | (((1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int) as uint64_t)
            .wrapping_sub(res))
        & (((1 as ::core::ffi::c_longlong) << 63 as ::core::ffi::c_int) as uint64_t
            ^ r_mantissa.wrapping_sub(res_mantissa)
                & r_exponent
                    .wrapping_sub(
                        ((1 as ::core::ffi::c_longlong) << res_exponent) as uint64_t,
                    ));
}
#[target_feature(enable = "sse4.1")]
unsafe fn rej(x: i64, v_k_2_inv: __m128d, ctx: &mut Aes256Ctr) -> u64 {
    let mut r = [0; 64];
    ctx.fill(&mut r);
    rej_bernoulli_sampler(x, r.first_chunk().unwrap(), v_k_2_inv)
}

/// # Safety
///
/// The CPU must support SSE4.1.
#[target_feature(enable = "sse4.1")]
pub unsafe fn rej_phieta_m(x: i64, ctx: &mut Aes256Ctr) -> u64 {
    rej(x, _mm_set_sd(const { inv_square(K_PHIETA_M) }), ctx)
}

/// # Safety
///
/// The CPU must support SSE4.1.
#[target_feature(enable = "sse4.1")]
pub unsafe fn rej_phieta(x: i64, ctx: &mut Aes256Ctr) -> u64 {
    rej(x, _mm_set_sd(const { inv_square(K_PHIETA) }), ctx)
}

#[cfg(test)]
mod tests {
    use super::uniform_samples_and_signs;

    #[test]
    fn s2_uniform_draws_stop_at_the_sign_byte() {
        const WORDS: usize = 17;
        const LIMIT: u64 = 16_777_068;
        // The S2 tail has seventeen 24-bit draws, one sign byte, and four padding bytes.
        let mut tail = [0; 56];
        tail[..3 * WORDS].fill(0xff);
        tail[3 * WORDS] = 0xa5;
        let expected = core::array::from_fn(|i| 0x01_0200 + i as u64);
        for (draw, x) in tail.chunks_exact_mut(3).take(7).zip(expected) {
            draw.copy_from_slice(&x.to_le_bytes()[..3]);
        }
        assert_eq!(uniform_samples_and_signs::<3>(&tail, WORDS, LIMIT, |x| x), None);

        // The final complete draw supplies the eighth value and leaves the sign byte intact.
        tail[3 * (WORDS - 1)..3 * WORDS].copy_from_slice(&expected[7].to_le_bytes()[..3]);
        assert_eq!(
            uniform_samples_and_signs::<3>(&tail, WORDS, LIMIT, |x| x),
            Some((expected, 0xa5))
        );
    }
}
