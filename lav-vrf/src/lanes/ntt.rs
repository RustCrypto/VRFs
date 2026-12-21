//! Negacyclic number-theoretic transforms (NTTs) for both LaV rings.
//!
//! For the ring of degree N over the prime field modulo M, put `Y = X^(N/32)`.
//! Given a primitive 64th root `zeta`, the polynomial `X^N + 1 = Y^32 + 1`
//! splits into the factors `Y - zeta^(2j+1)` for `0 <= j < 32`.
//! Each factor leaves one scalar in LANES+ (`N = 32`) or four coefficients
//! in LANES (`N = 128`). Five radix-2 stages compute all the remainders.
//! As in [FIPS 203, Section 4.3], their order comes from bit reversal.
//! LaV hashes the transformed coefficients, so both order and scale matter.
//!
//! [FIPS 203, Section 4.3]: https://doi.org/10.6028/NIST.FIPS.203

use super::con_add;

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
pub(super) mod simd;

/// Plantard arithmetic represents `x` by `x * R mod M`, where `R = -2^64`.
/// The odd moduli in LaV never divide `2^64`.
pub(super) const fn scale<const M: u64>() -> u64 {
    M - ((1u128 << 64) % M as u128) as u64
}

/// Precompute `b / M mod 2^64` for a fixed multiplier `b`.
const fn multiplier<const M: u64>(b: u64) -> u64 {
    // For odd M, x = 1 is an inverse modulo 2. Replacing x by x(2 - Mx)
    // squares the error 1 - Mx, so six steps give 2^6 = 64 correct bits.
    let inverse = const {
        assert!(M % 2 == 1 && M < 1 << 32);
        let mut x = 1u64;
        let mut bits = 1;
        while bits < 64 {
            x = x.wrapping_mul(2u64.wrapping_sub(M.wrapping_mul(x)));
            bits *= 2;
        }
        x
    };
    b.wrapping_mul(inverse)
}

/// Compute `a*b/R mod M` given `b_pre = multiplier(b)`. This specializes
/// [Plantard, Algorithm 8] to 32-bit halves and `0 <= a*b < 2^64 - 2^32*M`.
///
/// [Plantard, Algorithm 8]: https://thomas-plantard.github.io/pdf/Plantard21.pdf
#[inline]
pub(super) const fn mul_const<const M: u64>(a: u64, b_pre: u64) -> u64 {
    // Write B = 2^32. Taking k = a*b/M mod B^2 makes k*M = a*b + c*B^2
    // for an integer c. Since k and a*b are in [0, B^2), 0 <= c < M.
    // Reducing the equality modulo M gives c = a*b/R mod M.
    let k = a.wrapping_mul(b_pre);

    // Round k up to the next multiple of B. This adds at most B*M to
    // k*M, so the bound on a*b keeps its quotient by B^2 equal to c.
    // Cancel one factor of B before multiplying to fit in a single word.
    (((k >> 32) + 1) * M) >> 32
}

/// Multiply two residues, canceling one factor of the Plantard scale.
#[inline]
pub(super) fn mul<const M: u64>(a: u64, b: u64) -> u64 {
    mul_const::<M>(a, multiplier::<M>(b))
}

/// Multiplication by R^2 leaves one factor of R, entering Plantard form.
#[inline]
pub(super) fn convert<const M: u64>(x: u64) -> u64 {
    mul::<M>(x, const { scale::<M>().pow(2) % M })
}

/// Precomputed butterfly multipliers. LANES converts to and from Plantard
/// form at the transform boundaries. LANES+ keeps its P limb scaled throughout.
pub(super) struct Transform<const M: u64, const CONVERT: bool = false> {
    pub(super) forward_roots: [u64; 32],
    inverse_roots: [u64; 32],
    inverse_scale: u64,
}

impl<const M: u64, const CONVERT: bool> Transform<M, CONVERT> {
    /// Derive the two tables at compile time from the reference root.
    pub(super) const fn new(zeta: u64) -> Self {
        // zeta^32 = -1 implies order 64, hence zeta^(-e) = zeta^(64-e).
        // The moduli fit in 32 bits, so these ordinary products fit in u64.
        assert!(M % 64 == 1 && zeta < M);
        // Even the largest pair of reduced operands satisfies the product
        // bound used by every butterfly.
        assert!((M - 1).pow(2) <= u64::MAX - (M << 32));
        let mut powers = [1; 64];
        let mut i = 1;
        while i < 64 {
            powers[i] = powers[i - 1] * zeta % M;
            i += 1;
        }
        assert!(powers[32] == M - 1);

        // Each Plantard product divides by R. A plain twiddle w therefore
        // needs w*R. For the first forward stage, w*R^2 also converts the
        // input. Each inverse stage doubles its result, so the last needs
        // 1/32 = -(M-1)/32 mod M, with R omitted when undoing conversion.
        let r = scale::<M>();
        let first = if CONVERT { r * r % M } else { r };
        let inv_len = M - (M - 1) / 32;
        let last = if CONVERT { inv_len } else { inv_len * r % M };

        // Number the binary tree from node 1. Reversing five bits gives
        // exponent 16 at the root. Each child halves its parent's exponent,
        // adding 16 on the right to take the square root of the opposite sign.
        let mut forward = [0; 32];
        let mut inverse = [0; 32];
        let mut node = 1usize;
        while node < 32 {
            let e = node.reverse_bits() >> (usize::BITS - 5);
            let f = if node == 1 { first } else { r };
            let g = if node == 1 { last } else { r };
            forward[node] = multiplier::<M>(powers[e] * f % M);
            inverse[node] = multiplier::<M>(powers[64 - e] * g % M);
            node += 1;
        }
        Self {
            forward_roots: forward,
            inverse_roots: inverse,
            inverse_scale: multiplier::<M>(last),
        }
    }

    /// Split `x + X^d*y` modulo `X^(2d) - w^2`. Substituting `X^d = w`
    /// and `X^d = -w` gives the Cooley-Tukey butterfly `(x + wy, x - wy)`.
    pub(super) fn forward<const N: usize>(&self, coefficients: &mut [i64; N]) {
        let roots = &self.forward_roots;
        let butterfly = |x, y, w| sum_diff(x, mul_const::<M>(y, w), M);

        // The first twiddle scales y. Scale x separately if the input
        // uses ordinary coefficients. Every later pair is already scaled.
        stage::<1, N>(coefficients, roots, |x, y, w| {
            let x = if CONVERT { convert::<M>(x) } else { x };
            butterfly(x, y, w)
        });
        stage::<2, N>(coefficients, roots, butterfly);
        stage::<4, N>(coefficients, roots, butterfly);
        stage::<8, N>(coefficients, roots, butterfly);
        stage::<16, N>(coefficients, roots, butterfly);
    }

    /// Recombine the factors in reverse order. The Gentleman-Sande butterfly
    /// adds the two residues to recover `2x` and divides their difference by
    /// `w` to recover `2y`. Defer all five divisions by two to the final stage.
    pub(super) fn inverse<const N: usize>(&self, coefficients: &mut [i64; N]) {
        let roots = &self.inverse_roots;
        let butterfly = |x, y, w_inv| {
            let (sum, diff) = sum_diff(x, y, M);
            (sum, mul_const::<M>(diff, w_inv))
        };
        stage::<16, N>(coefficients, roots, butterfly);
        stage::<8, N>(coefficients, roots, butterfly);
        stage::<4, N>(coefficients, roots, butterfly);
        stage::<2, N>(coefficients, roots, butterfly);

        // The final inverse twiddle includes the normalization of the
        // difference. Apply the same normalization to the sum.
        stage::<1, N>(coefficients, roots, |x, y, w_inv| {
            let (sum, diff) = butterfly(x, y, w_inv);
            (mul_const::<M>(sum, self.inverse_scale), diff)
        });
    }
}

/// At a level with `GROUPS` nodes, each node holds a polynomial of length
/// `2d = N / GROUPS`. Its two halves share one twiddle. A const group
/// count lets the compiler specialize the butterfly stride for each level.
#[inline]
fn stage<const GROUPS: usize, const N: usize>(
    coefficients: &mut [i64; N],
    roots: &[u64; 32],
    butterfly: impl Fn(u64, u64, u64) -> (u64, u64),
) {
    const { assert!(N >= 32 && N.is_power_of_two()) }
    let groups = coefficients.chunks_exact_mut(N / GROUPS);
    for (group, &root) in groups.zip(&roots[GROUPS..2 * GROUPS]) {
        let (low, high) = group.split_at_mut(N / GROUPS / 2);
        for (x, y) in low.iter_mut().zip(high) {
            let (a, b) = butterfly(*x as u64, *y as u64, root);
            *x = a as i64;
            *y = b as i64;
        }
    }
}

/// For `x, y` in `[0, q)`, both `x + y - q` and `x - y` lie in `[-q, q)`.
/// Adding q to each negative representative gives its canonical residue.
#[inline]
fn sum_diff(x: u64, y: u64, q: u64) -> (u64, u64) {
    let sum = con_add(x.wrapping_add(y).wrapping_sub(q), q);
    let diff = con_add(x.wrapping_sub(y), q);
    (sum, diff)
}

#[cfg(test)]
mod tests {
    use super::{mul, scale};
    use crate::lanes::{
        QHAT,
        plus::{Q0, rq},
        rqhat,
    };

    #[test]
    fn plantard_product_bounds() {
        fn check<const M: u64>() {
            // Multiplication by 1 removes one R. Restore it with ordinary
            // modular arithmetic, including at the largest admissible input.
            let limit = u64::MAX - (M << 32);
            for x in [0, 1, M - 1, M, M + 1, (M - 1).pow(2), limit] {
                let y = mul::<M>(x, 1);
                assert!(y < M);
                assert_eq!(y * scale::<M>() % M, x % M);
            }
        }
        check::<Q0>();
        check::<QHAT>();
        check::<{ rq::P }>();
    }

    #[test]
    fn transformed_monomial_has_reference_order_and_scale() {
        // Modulo Y - zeta^(2j+1), the remainder of Y is zeta^(2j+1).
        // Generate the odd powers in natural order, then check their slots
        // directly. An inverse transform could hide a shared permutation.
        fn check<const M: u64>(slots: &[i64], zeta: u64) {
            let mut root = zeta;
            let step = zeta * zeta % M;
            let width = slots.len() / 32;
            for j in 0u8..32 {
                let i = usize::from(j.reverse_bits() >> 3) * width;
                assert_eq!(slots[i] as u64, root * scale::<M>() % M);
                assert!(slots[i + 1..i + width].iter().all(|&x| x == 0));
                root = root * step % M;
            }
        }

        // LANES starts with ordinary X^4. LANES+ starts with scaled X.
        let mut inner = rqhat::Poly::default();
        inner.poly[4] = 1;
        rqhat::ntt(&mut inner);
        check::<QHAT>(&inner.poly, 13_882_436);

        let mut outer = [0; 32];
        outer[1] = scale::<{ rq::P }>() as i64;
        rq::rp_ntt(&mut outer);
        check::<{ rq::P }>(&outer, 216_937_880);
    }

    #[test]
    fn lanes_transform_matches_scalar_at_boundaries() {
        fn check(coefficients: [i64; 128]) {
            let mut expected = coefficients;
            rqhat::TRANSFORM.forward(&mut expected);
            let mut actual = rqhat::Poly { poly: coefficients };
            rqhat::ntt(&mut actual);
            assert_eq!(actual.poly, expected, "forward transform");
            assert!(actual.poly.iter().all(|&x| (0..QHAT as i64).contains(&x)));

            // Check inverse inputs independently. A round trip alone could
            // conceal the same wrong scale or permutation in both directions.
            let mut expected = coefficients;
            rqhat::TRANSFORM.inverse(&mut expected);
            let mut actual = rqhat::Poly { poly: coefficients };
            rqhat::intt(&mut actual);
            assert_eq!(actual.poly, expected, "inverse transform");
            assert!(actual.poly.iter().all(|&x| (0..QHAT as i64).contains(&x)));
        }

        // In particular, all q-1 inputs make an unreduced inverse sum
        // exceed i32::MAX at the fifth stage: 32*(q-1) = 2,147,612,672.
        let edges = [0, 1, QHAT as i64 / 2, QHAT as i64 - 2, QHAT as i64 - 1];
        for value in edges {
            check([value; 128]);
        }
        for offset in 0..edges.len() {
            check(core::array::from_fn(|i| edges[(i + offset) % edges.len()]));
        }

        // Exercise each lane and every first/last-stage boundary with both
        // signs of a unit residue, including the four-lane AVX2 tail.
        for i in 0..128 {
            for value in [1, QHAT as i64 - 1] {
                let mut coefficients = [0; 128];
                coefficients[i] = value;
                check(coefficients);
            }
        }

        // A fixed integer recurrence supplies mixed canonical residues
        // independently of the sampler or either transform implementation.
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        for _ in 0..32 {
            check(core::array::from_fn(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state % QHAT) as i64
            }));
        }
    }

    #[test]
    fn lanes_monomials_match_quartic_remainders() {
        // In the factor X^4 = w, X^e has coefficient w^(e/4) at degree
        // e mod 4. Compute that definition directly for every monomial,
        // without using the scalar transform's butterfly schedule.
        let zeta = 13_882_436;
        let step = zeta * zeta % QHAT;
        for exponent in 0..128 {
            let mut actual = rqhat::Poly::default();
            actual.poly[exponent] = 1;
            rqhat::ntt(&mut actual);

            let mut expected = [0; 128];
            let mut root = zeta;
            for factor in 0u8..32 {
                let mut value = scale::<QHAT>();
                for _ in 0..exponent / 4 {
                    value = value * root % QHAT;
                }
                let slot = usize::from(factor.reverse_bits() >> 3) * 4;
                expected[slot + exponent % 4] = value as i64;
                root = root * step % QHAT;
            }
            assert_eq!(actual.poly, expected, "monomial X^{exponent}");
        }
    }
}
