//! The LANES ring `R_hat = (Z/qZ)[X]/(X^128 + 1)`, with `q = QHAT`.
//!
//! Since `q - 1 = 64 * 1_048_639` has exactly six factors of two, the field
//! has primitive 64th roots but no primitive 128th or 256th roots. The
//! [reference transform] therefore splits `X^128 + 1` as a polynomial in
//! `X^4`. Multiplication in this basis needs 32 independent quartic products.
//!
//! [reference transform]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes/lanes_rqhat.c

use super::{con_add, ntt};
use core::array;
use module_lattice::{Field, define_field};

define_field!(FqHat, u32, u64, u128, 67_112_897);

pub(crate) const QHAT: u64 = FqHat::QL;
pub(super) const SCALE: i64 = ntt::scale::<QHAT>() as i64;

// The five-bit reversal of 16 is 1, so the reference twiddle at index
// 16 (applied to 1) recovers zeta itself. Check its order at compile time.
pub(super) const TRANSFORM: ntt::Transform<QHAT, true> = ntt::Transform::new(13_882_436);

/// Canonical coefficients in ascending degree order, or 32 Plantard-scaled
/// quartics after the NTT. The constant term of quartic j is at index 4*j.
#[derive(Copy, Clone, Eq, PartialEq)]
#[repr(C)]
pub struct Poly {
    pub poly: [i64; 128],
}

impl Default for Poly {
    fn default() -> Self {
        Self { poly: [0; 128] }
    }
}

/// Signed coefficients for short masks, challenges, and responses.
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Poly16 {
    pub poly: [i16; 128],
}

impl Default for Poly16 {
    fn default() -> Self {
        Self { poly: [0; 128] }
    }
}

/// Lift a small signed integer in `[-q, q)` to its canonical residue.
#[inline]
pub(super) fn canonical(x: i64) -> u64 {
    con_add(x as u64, QHAT)
}

/// A Plantard product of `a` and `b` is `a*b/R mod q`, with `R = SCALE`.
/// Thus two scaled inputs yield one scaled output.
#[inline]
pub(super) fn product(a: u64, b: u64) -> u64 {
    ntt::mul::<QHAT>(a, b)
}

/// Multiplication by R cancels the division by R and only reduces x.
/// Both this and conversion accept a full 32-bit draw since
/// `2^32*q + 2^32*q < 2^64`, within the Plantard product bound.
#[inline]
pub(super) fn reduce_coeff(x: u64) -> u64 {
    product(x, SCALE as u64)
}

/// Encode an ordinary residue in the scale used by the NTT.
#[inline]
pub(super) fn convert(x: u64) -> u64 {
    ntt::convert::<QHAT>(x)
}

/// Compute the 32 quartic remainders in the reference order.
pub fn ntt(a: &mut Poly) {
    #[cfg(any(
        all(
            any(target_arch = "x86", target_arch = "x86_64"),
            target_feature = "sse2"
        ),
        all(
            target_arch = "aarch64",
            target_endian = "little",
            target_feature = "neon"
        )
    ))]
    if ntt::simd::forward(&mut a.poly) {
        return;
    }

    TRANSFORM.forward(&mut a.poly);
}

/// Recombine the remainders and remove their Plantard scale.
pub fn intt(a: &mut Poly) {
    #[cfg(any(
        all(
            any(target_arch = "x86", target_arch = "x86_64"),
            target_feature = "sse2"
        ),
        all(
            target_arch = "aarch64",
            target_endian = "little",
            target_feature = "neon"
        )
    ))]
    if ntt::simd::inverse(&mut a.poly) {
        return;
    }

    TRANSFORM.inverse(&mut a.poly);
}

/// Every i16 lies in `(-q, q)`, so one conditional addition per coefficient
/// suffices to lift a short polynomial before applying the NTT.
pub(crate) fn short_ntt(a: &Poly16) -> Poly {
    let mut out = Poly {
        poly: a.poly.map(|x| canonical(i64::from(x)) as i64),
    };
    ntt(&mut out);
    out
}

/// Multiply in one factor with `X^4 = w` or `X^4 = -w`.
#[inline]
fn quartic(a: &[i64], b: &[i64], w: u64, negative: bool) -> [i64; 4] {
    // A product of cubics has degree at most six. Accumulate the ordinary
    // convolution first, keeping the same scale on every term.
    let mut c = [0u64; 7];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            c[i + j] += product(x as u64, y as u64);
        }
    }

    // Replace X^(4+i) by (+/-w)*X^i. Each high coefficient is below 3q,
    // so 3q^2 + 2^32*q < 2^64 justifies one Plantard product per fold.
    // Adding q on the negative side leaves sums in [0, 4q), below 2^32.
    for i in 0..3 {
        let folded = ntt::mul_const::<QHAT>(c[4 + i], w);
        c[i] += if negative { QHAT - folded } else { folded };
    }
    array::from_fn(|i| reduce_coeff(c[i]) as i64)
}

/// Multiply two polynomials in the quartic NTT basis.
pub fn mul(a: &Poly, b: &Poly) -> Poly {
    // The last stage produces 16 adjacent pairs of factors with opposite
    // roots. Reuse its twiddles, including the Plantard scale.
    let mut out = Poly::default();
    let pairs = a.poly.chunks_exact(4).zip(b.poly.chunks_exact(4));
    for (i, (dst, (x, y))) in out.poly.chunks_exact_mut(4).zip(pairs).enumerate() {
        let w = TRANSFORM.forward_roots[16 + i / 2];
        dst.copy_from_slice(&quartic(x, y, w, i % 2 != 0));
    }
    out
}

/// Reduce the nonnegative coefficient sums left by deferred reductions.
pub(super) fn reduce(a: &mut Poly) {
    for x in &mut a.poly {
        *x = reduce_coeff(*x as u64) as i64;
    }
}

/// The sum of canonical inputs is below 2q, so subtract q and correct once.
pub(super) fn add(a: &Poly, b: &Poly) -> Poly {
    Poly {
        poly: array::from_fn(|i| canonical(a.poly[i] + b.poly[i] - QHAT as i64) as i64),
    }
}

/// A difference of canonical inputs already lies in `(-q, q)`.
pub(super) fn sub(a: &Poly, b: &Poly) -> Poly {
    Poly {
        poly: array::from_fn(|i| canonical(a.poly[i] - b.poly[i]) as i64),
    }
}

/// Compute one structured matrix row times x. The leading columns contain
/// a single 1 at `index`. Only the dense suffix starting at `start` needs
/// ring multiplication.
fn row_product(row: &[Poly; 22], x: &[Poly; 22], index: usize, start: usize) -> Poly {
    // The longest suffix has 15 entries. Including the identity term gives
    // sums below 16q, so we can defer all reductions until the end.
    let mut sum = x[index];
    for (a, b) in row[start..].iter().zip(&x[start..]) {
        let term = mul(a, b);
        for (s, t) in sum.poly.iter_mut().zip(&term.poly) {
            *s += t;
        }
    }
    reduce(&mut sum);
    sum
}

/// Row i of `B0 = [I_7 | B0']` contributes x_i directly.
pub(super) fn inner_product_b0(row: &[Poly; 22], x: &[Poly; 22], i: usize) -> Poly {
    row_product(row, x, i, 7)
}

/// Row i of `B = [0_(9x7) | I_9 | B']` contributes x_(7+i) directly.
pub(super) fn inner_product_b(row: &[Poly; 22], x: &[Poly; 22], i: usize) -> Poly {
    row_product(row, x, 7 + i, 16)
}

/// Multiply a short mask by the public ternary challenge in coefficient order.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(super) fn short_mul(challenge: &Poly16, mask: &Poly16) -> Poly16 {
    // Each of the 44 nonzero challenge coefficients contributes a signed
    // shift of the entire mask. Only the challenge selects these shifts.
    let mut c = [0i16; 256];
    for (i, &sign) in challenge.poly.iter().enumerate() {
        if sign != 0 {
            for (dst, &x) in c[i..].iter_mut().zip(&mask.poly) {
                *dst = dst.wrapping_add(x.wrapping_mul(sign));
            }
        }
    }

    // The relation X^128 = -1 folds the upper half back with opposite
    // sign. Wrapping operations retain the reference's low 16 bits.
    Poly16 {
        poly: array::from_fn(|i| c[i].wrapping_sub(c[128 + i])),
    }
}

/// Finish the response `z = y + c*r` in the same signed 16-bit representation.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(super) fn short_add(a: &Poly16, b: &Poly16) -> Poly16 {
    Poly16 {
        poly: array::from_fn(|i| a.poly[i].wrapping_add(b.poly[i])),
    }
}
