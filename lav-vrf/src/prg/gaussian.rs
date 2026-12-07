//! Discrete Gaussian sampling shared by the SIMD and portable backends.
//!
//! The backends must agree bit for bit: the evaluation known-answer tests fix
//! the proof randomness, so any difference in an accepted sample changes the
//! proof.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub(crate) use super::gaussian_avx::{
    gaussian_sampler_phieta, gaussian_sampler_phieta_m, gaussian_sampler_s1, gaussian_sampler_s2,
    rej_phieta, rej_phieta_m,
};
#[cfg(target_arch = "aarch64")]
pub(crate) use super::gaussian_portable::{
    gaussian_sampler_phieta, gaussian_sampler_phieta_m, gaussian_sampler_s1, gaussian_sampler_s2,
    rej_phieta, rej_phieta_m,
};

#[inline]
fn con_sub(x: u64, q: u64) -> u64 {
    x.wrapping_sub((1 ^ x.wrapping_sub(q) >> 63).wrapping_neg() & q)
}

// Low and high 63-bit limbs of the cumulative distribution thresholds.
pub(super) const CDT: &[[i64; 2]; 9] = &[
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
pub(super) const EXP_COEFFS: &[f64; 10] = &[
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

pub(super) const K_S1: u64 = 7;
pub(super) const K_S2: u64 = 308;
pub(super) const S2_UNIFORM_WORDS: usize = 17;
pub(super) const S2_UNIFORM_LIMIT: u64 = 16_777_068;
pub(super) const K_PHIETA_M: u64 = 1_227_652;
pub(super) const K_PHIETA: u64 = 258_812;
pub(super) const REJ_MU: f64 = (1.0 + 1.0 / (2.0 * 12.0 * 12.0)) / core::f64::consts::LN_2;

pub(super) const fn inv_square(k: u64) -> f64 {
    1.0 / (k * k) as f64
}

#[inline]
pub(super) fn mod7(a: u64) -> u64 {
    let c = (a as u16).wrapping_mul(9363);
    u64::from((((c >> 8) + 1) * 7) >> 8)
}

#[inline]
pub(super) fn barrett(x: u64, b: u64, shift: usize, q: u64) -> u64 {
    con_sub(
        x.wrapping_sub((x.wrapping_mul(b) >> shift).wrapping_mul(q)),
        q,
    )
}

#[inline]
pub(super) fn reduce_s2(x: u64) -> u64 {
    barrett(x, 54_471, 24, K_S2)
}

pub(super) fn uniform_samples_and_signs<const WIDTH: usize>(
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

/// Store an accepted sample with its sign. Returns `true` once `out` is full.
#[inline]
pub(super) fn accept<T>(
    out: &mut [T],
    written: &mut usize,
    z: u64,
    mask: u64,
    signs: &mut u8,
    cast: &impl Fn(u64) -> T,
) -> bool {
    let sign = u64::from(*signs & 1);
    *signs >>= 1;
    // Accept zero for only one of its two possible signs.
    if (mask >> 63 != 0) & ((z | sign) != 0) {
        let sign_mask = sign.wrapping_neg();
        out[*written] = cast((z ^ sign_mask).wrapping_sub(sign_mask));
        *written += 1;
    }
    *written == out.len()
}

/// Final Bernoulli comparison of the rejection sampler.
///
/// `res` is the bit pattern of the approximated exponential, built from the
/// integer part of the exponent and the polynomial for the fractional part.
/// A set high bit tells the prover to reject this candidate.
#[inline]
pub(super) fn rej_bernoulli_compare(res: u64, r: &[u8; 8]) -> u64 {
    const ONE_BITS: u64 = 1023 << 52;
    let res_mantissa = res & ((1 << 52) - 1) | 1 << 52;
    let res_exponent = ((8i64 * 8 - (52 + 1) - 1023 + 1) as u64).wrapping_add(res >> 52);
    let r1 = u64::from_le_bytes(*r);
    let r_mantissa = r1 & ((1 << (52 + 1)) - 1);
    let r_exponent = r1 >> (52 + 1);
    (res.wrapping_sub(ONE_BITS) | ONE_BITS.wrapping_sub(res))
        & (1 << 63
            ^ r_mantissa.wrapping_sub(res_mantissa)
                & r_exponent.wrapping_sub((1i64 << res_exponent) as u64))
}

#[cfg(all(lav_checkct, any(target_arch = "x86_64", target_arch = "aarch64")))]
#[path = "../../checkct/gaussian.rs"]
pub(crate) mod checkct;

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
        assert_eq!(
            uniform_samples_and_signs::<3>(&tail, WORDS, LIMIT, |x| x),
            None
        );

        // The final complete draw supplies the eighth value and leaves the sign byte intact.
        tail[3 * (WORDS - 1)..3 * WORDS].copy_from_slice(&expected[7].to_le_bytes()[..3]);
        assert_eq!(
            uniform_samples_and_signs::<3>(&tail, WORDS, LIMIT, |x| x),
            Some((expected, 0xa5))
        );
    }
}
