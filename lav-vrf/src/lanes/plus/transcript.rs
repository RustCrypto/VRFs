//! Fiat-Shamir transcript for LANES+ (Algorithm 2, lines 17 and 30 of
//! ePrint 2022/141). Both parties absorb the same public relation, the
//! commitment to the rounding witness, the mask w, and LaV's high bits.
//! The C implementation fixes the order, widths, and CRT representation.

use super::rq::{self, Crt, Poly};
use crate::{lanes, rounding};
use shake::{ExtendableOutput, Shake256, Update};

/// Packed proofs carry the reference challenges verbatim. Only the compact
/// protocol binds a separate statement digest and derives inner challenges.
#[derive(Clone, Copy)]
pub(crate) enum Profile {
    Reference,
    #[cfg(feature = "hazmat")]
    Compact([u8; 32]),
}

impl Profile {
    pub(super) fn prefix(self, pp: &lanes::PublicParams, b: &[Crt], target: &Crt) -> Shake256 {
        let mut h = match self {
            Self::Reference => Shake256::default(),
            #[cfg(feature = "hazmat")]
            Self::Compact(statement) => crate::hazmat::hash(b"outer", &statement),
        };

        // Commit to the inner matrices, then the outer equation
        // <b, s> - r = 61*v. The -1 multiplier is a constant polynomial
        // in the same scaled CRT representation as b and the target.
        for row in pp.b0.iter().chain(pp.b.iter()) {
            for p in row {
                absorb_hat(&mut h, p);
            }
        }
        for p in b.iter().chain([&rq::NEG_ONE, target]) {
            absorb_crt(&mut h, p);
        }

        // The inner relation uses G1*m = G2*d. Hash the full identity
        // and gadget matrices in row order, including all zero entries.
        // Each integer occupies five little-endian bytes in the C hash.
        for i in 0..32 {
            let mut row = [0; 32 * 5];
            row[5 * i] = 1;
            h.update(&row);
        }
        for i in 0..32 {
            let mut row = [0; 128 * 5];
            // All four weights fit in the low byte of their entries.
            for (j, x) in rounding::GADGET.into_iter().enumerate() {
                row[5 * (4 * i + j)] = x as u8;
            }
            h.update(&row);
        }
        h
    }

    pub(super) fn inner(self, digest: &[u8; 32], proof: &super::Proof) -> lanes::InnerTranscript {
        #[cfg(not(feature = "hazmat"))]
        let _ = (digest, proof);
        match self {
            Self::Reference => lanes::InnerTranscript::Reference,
            #[cfg(feature = "hazmat")]
            Self::Compact(_) => lanes::InnerTranscript::Compact(crate::hazmat::inner_statement(
                digest, &proof.z, &proof.f,
            )),
        }
    }
}

/// Clone the absorbed public prefix once per commitment. Rejected masks
/// can then start from this exact SHAKE state without rehashing the matrices.
pub(super) fn commit(prefix: &Shake256, t: &lanes::PublicCommitment) -> Shake256 {
    let mut h = prefix.clone();
    for p in t.t0.iter().chain(&t.t) {
        absorb_hat(&mut h, p);
    }
    h
}

/// The prover supplies high(A*y), the verifier high(A*z - c*61*t).
/// Squeeze one byte per coefficient and retain the full digest for compact.
pub(super) fn challenge(
    prefix: &Shake256,
    w: &Crt,
    absorb_high: impl FnOnce(&mut Shake256),
) -> (Poly, [u8; 32]) {
    let mut h = prefix.clone();
    absorb_crt(&mut h, w);
    absorb_high(&mut h);
    let mut digest = [0; 32];
    h.finalize_xof_into(&mut digest);

    // Each coefficient has 32 equiprobable choices. The low nibble encodes
    // magnitude minus one, and bit 4 selects the sign (w = 32, gamma = 16).
    let poly = digest.map(|byte| {
        let magnitude = i64::from(byte & 15) + 1;
        let sign = 1 - 2 * i64::from((byte >> 4) & 1);
        sign * magnitude
    });
    (Poly { poly }, digest)
}

pub(crate) fn absorb_hat(h: &mut Shake256, p: &lanes::rqhat::Poly) {
    let mut row = [0; 128 * 4];
    for (bytes, &x) in row.chunks_exact_mut(4).zip(&p.poly) {
        bytes.copy_from_slice(&(x as u32).to_le_bytes());
    }
    h.update(&row);
}

/// Interleave each small residue with its corresponding large residue.
/// A pair occupies five bytes even though each limb has a different modulus.
fn absorb_crt(h: &mut Shake256, p: &Crt) {
    let mut row = [0; 32 * 5];
    for ((bytes, &small), &large) in row.chunks_exact_mut(5).zip(&p.poly_q0).zip(&p.poly_p) {
        bytes[0] = small as u8;
        bytes[1..].copy_from_slice(&(large as u32).to_le_bytes());
    }
    h.update(&row);
}
