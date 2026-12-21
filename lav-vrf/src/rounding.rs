//! Prove that rounding the inner product of the message vector and the
//! secret key gives the claimed value. See [Esgin et al.], Algorithm 3 and
//! Section 6.5, for the general proof and the choice of ternary digits.
//!
//! Write a canonical coefficient of `<b, s>` as x = 61v + r. The quotient
//! v is public. To prove 0 <= r <= 60, commit to m = r - 30 and to four
//! ternary digits d with m = (1, 3, 9, 17) * d. LANES checks this equality
//! and membership of each digit in {-1, 0, 1}. LANES+ ties the same m to v.
//!
//! [Esgin et al.]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=26

use crate::lanes::{self, plus};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use crate::{lanes::plus::rq::Poly, prg::Aes256Ctr};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use module_lattice::gaussian::Sampler as GaussianSampler;

/// The commitment to the rounding witness and the proof that opens it.
#[derive(Clone, Default)]
pub struct Proof {
    pub t: lanes::PublicCommitment,
    pub pi: plus::Proof,
}

/// The three low weights cover [-13, 13]. A fourth weight of 17 extends
/// the range to exactly [-30, 30], since 13 + 17 = (61 - 1) / 2.
/// The usual next power of three, 27, would also admit invalid remainders.
pub(crate) const GADGET: [i64; 4] = [1, 3, 9, 17];

/// The intervals overlap, so some remainders have several encodings.
/// Row r is the specific encoding of r - 30 used by the C prover.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
const Q0_DECOMP: &[[i8; 4]; plus::Q0 as usize] = &[
    [-1, -1, -1, -1],
    [0, -1, -1, -1],
    [1, -1, -1, -1],
    [-1, 0, -1, -1],
    [0, 0, -1, -1],
    [1, 0, -1, -1],
    [-1, 1, -1, -1],
    [0, 1, -1, -1],
    [1, 1, -1, -1],
    [-1, -1, 0, -1],
    [0, -1, 0, -1],
    [1, -1, 0, -1],
    [-1, 0, 0, -1],
    [0, 0, 0, -1],
    [1, 0, 0, -1],
    [-1, 1, 0, -1],
    [0, 1, 0, -1],
    [-1, -1, -1, 0],
    [0, -1, -1, 0],
    [1, -1, -1, 0],
    [-1, 0, -1, 0],
    [0, 0, -1, 0],
    [1, 0, -1, 0],
    [-1, 1, -1, 0],
    [0, 1, -1, 0],
    [1, 1, -1, 0],
    [-1, -1, 0, 0],
    [0, -1, 0, 0],
    [1, -1, 0, 0],
    [-1, 0, 0, 0],
    [0, 0, 0, 0],
    [1, 0, 0, 0],
    [-1, 1, 0, 0],
    [0, 1, 0, 0],
    [1, 1, 0, 0],
    [-1, -1, 1, 0],
    [0, -1, 1, 0],
    [1, -1, 1, 0],
    [-1, 0, 1, 0],
    [0, 0, 1, 0],
    [1, 0, 1, 0],
    [-1, 1, 1, 0],
    [0, 1, 1, 0],
    [1, 1, 1, 0],
    [0, -1, 0, 1],
    [1, -1, 0, 1],
    [-1, 0, 0, 1],
    [0, 0, 0, 1],
    [1, 0, 0, 1],
    [-1, 1, 0, 1],
    [0, 1, 0, 1],
    [1, 1, 0, 1],
    [-1, -1, 1, 1],
    [0, -1, 1, 1],
    [1, -1, 1, 1],
    [-1, 0, 1, 1],
    [0, 0, 1, 1],
    [1, 0, 1, 1],
    [-1, 1, 1, 1],
    [0, 1, 1, 1],
    [1, 1, 1, 1],
];

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn decompose_q0(coeff: i64) -> [i64; 4] {
    use ctutils::CtLookup;

    // The remainder depends on s. Scan every row so the lookup addresses
    // are independent of the coefficient.
    Q0_DECOMP
        .ct_lookup(coeff)
        .unwrap_or_default()
        .map(i64::from)
}

/// The LANES witness is the concatenation (u, m, d). The mask u hides
/// the centered remainder m when the prover reveals f = u + c*m.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) struct Witness {
    pub u: Poly,
    pub m: Poly,
    pub coefficients: [i64; 192],
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
impl Witness {
    #[cfg_attr(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature(enable = "avx2,fma,sse4.1")
    )]
    pub fn new(remainder: &[i32; 32], rng: &mut Aes256Ctr, gaussian: &GaussianSampler) -> Self {
        // The small CRT limb of <b, s> already contains r = x mod 61.
        // Center it for the short response and take the digits of that
        // same centered value using the unshifted index r.
        let m = Poly {
            poly: remainder.map(|r| i64::from(r) - plus::CENTER),
        };
        let mut coefficients = [0; 192];
        coefficients[32..64].copy_from_slice(&m.poly);
        for (digits, &r) in coefficients[64..].chunks_exact_mut(4).zip(remainder) {
            digits.copy_from_slice(&decompose_q0(i64::from(r)));
        }

        // Draw u once per commitment. The inner rejection loop can then
        // resample y without changing the witness committed here.
        let mut u = Poly::default();
        gaussian.sample_phieta_m(&mut u.poly, |bytes| rng.fill(bytes));
        coefficients[..32].copy_from_slice(&u.poly);
        Self { u, m, coefficients }
    }
}

#[cfg(all(
    test,
    any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")
))]
mod tests {
    use super::{Q0_DECOMP, decompose_q0};

    #[test]
    fn q0_decomposition_matches_reference_scan() {
        for (i, row) in Q0_DECOMP.iter().enumerate() {
            let digits = decompose_q0(i as i64);
            assert!(digits.iter().all(|d| (-1..=1).contains(d)));
            let value: i64 = digits.iter().zip(super::GADGET).map(|(d, g)| d * g).sum();
            assert_eq!(value, i as i64 - super::plus::CENTER);
            assert_eq!(decompose_q0(i as i64), row.map(i64::from));
        }
        for coeff in [i64::MIN, -1, Q0_DECOMP.len() as i64, 1 << 32, i64::MAX] {
            assert_eq!(decompose_q0(coeff), [0; 4]);
        }
    }
}
