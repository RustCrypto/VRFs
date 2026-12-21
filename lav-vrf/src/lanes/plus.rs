//! LANES+ for LaV, specialized from [Algorithm 2] of Esgin et al.
//!
//! The public equation is `<b, s> - r = 61*v` in the degree-32 ring.
//! A short response z hides the secret vector s. The exact LANES proof
//! handles only the mask u, the centered remainder m, and its digits.
//! The shared challenge c ties the two parts together through f = u + c*m.
//!
//! [Algorithm 2]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=23

pub(crate) mod rq;
#[cfg(test)]
mod tests;
mod transcript;

pub(crate) use transcript::Profile;
#[cfg(feature = "hazmat")]
pub(crate) use transcript::absorb_hat;

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use crate::prg::Aes256Ctr;
use crate::{lanes, rounding};
use alloc::vec::Vec;
use core::slice;
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use module_lattice::gaussian::Sampler as GaussianSampler;
use rq::{Crt, Poly};
use shake::Shake256;

/// Since q = 61*p, the rounding remainder r lies in [0, 60].
pub(crate) const Q0: u64 = 61;
pub(crate) const CENTER: i64 = (Q0 / 2) as i64;

// Algorithm 2, line 28 bounds each response by six standard deviations.
// Section 6.5 sets phi = 12 and ||c||_1 <= 32*16. For a ternary secret
// eta = 32*16*sqrt(40*32), while for m it is 32*16*30*sqrt(32).
// The sampler discretizes phi*eta using k = ceil(phi*eta*sqrt(2 ln 2)).
// With k = 258812 and 1227652, floor(6*k/sqrt(2 ln 2)) gives these bounds.
pub(crate) const PHIETA_SIGMA_6: u64 = 1_318_888;
pub(crate) const PHIETA_M_SIGMA_6: u64 = 6_256_029;

/// The outer challenge, the two responses, and the proof of their
/// consistency with the committed rounding witness.
#[derive(Clone, Default)]
pub struct Proof {
    pub c: Poly,
    pub z: Vec<Poly>,
    pub f: Poly,
    pub lanes_proof: lanes::Proof,
}

/// Public inputs fixed for the lifetime of one evaluation or verification.
/// The SHAKE prefix binds the message vector b and target 61*v to the setup.
pub(crate) struct Relation<'a> {
    pp: &'a lanes::PublicParams,
    b: &'a [Crt],
    target: Crt,
    profile: Profile,
    prefix: Shake256,
}

impl<'a> Relation<'a> {
    pub fn new(pp: &'a lanes::PublicParams, b: &'a [Crt], v: &Poly, profile: Profile) -> Self {
        let target = rq::lift_rounding(v);
        let prefix = profile.prefix(pp, b, &target);
        Self {
            pp,
            b,
            target,
            profile,
            prefix,
        }
    }

    /// Make one commitment. A rejection by LANES requires a fresh commitment,
    /// while rejection of z or f only requires another draw of y.
    #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
    #[cfg_attr(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature(enable = "avx2,fma,sse4.1")
    )]
    pub fn prove(
        &self,
        out: &mut rounding::Proof,
        s: &[Poly],
        remainder: &[i32; 32],
        rng: &mut Aes256Ctr,
        gaussian: &GaussianSampler,
        absorb_high: impl Fn(&mut Shake256, &[Crt]),
    ) -> bool {
        // Fix the witness before deriving c. Compact commits to the rounded
        // top rows and keeps their low bits private for hint generation.
        let witness = rounding::Witness::new(remainder, rng, gaussian);
        let (commitment, opening) = lanes::commit(
            self.pp,
            &witness.coefficients,
            rng,
            gaussian,
            #[cfg(feature = "hazmat")]
            matches!(self.profile, Profile::Compact(_)),
        );
        out.t = commitment;
        let prefix = transcript::commit(&self.prefix, &out.t);
        let u = rq::to_crt(&witness.u);

        // Reuse the vector storage across y draws. All three vectors have
        // one polynomial per secret coordinate.
        let pi = &mut out.pi;
        pi.z.resize(s.len(), Poly::default());
        let mut y = alloc::vec![Poly::default(); s.len()];
        let mut y_crt = alloc::vec![Crt::default(); s.len()];
        let mut cs = alloc::vec![Poly::default(); s.len()];
        loop {
            // The same mask y contributes to both equations. Hash the
            // message mask w = <b, y> - u together with high(A*y).
            for (p, crt) in y.iter_mut().zip(&mut y_crt) {
                gaussian.sample_phieta(&mut p.poly, |bytes| rng.fill(bytes));
                *crt = rq::to_crt(p);
            }
            let w = rq::crt_sub(&rq::crt_dot(self.b, &y_crt), &u);
            let (c, digest) = transcript::challenge(&prefix, &w, |h| absorb_high(h, &y_crt));

            // Form z = y + c*s and f = u + c*m over the integers.
            // Keeping the shifts c*s and c*m lets rejection sampling
            // compare each response with the unshifted Gaussian.
            pi.c = c;
            for i in 0..s.len() {
                cs[i] = rq::mul(&c, &s[i]);
                pi.z[i] = rq::add(&y[i], &cs[i]);
            }
            let cm = rq::mul(&c, &witness.m);
            pi.f = rq::add(&witness.u, &cm);

            // The second coin is drawn only if z passed. This order also
            // determines which stream bytes feed the next attempt.
            if reject(&pi.z, &cs, PHIETA_SIGMA_6, |x| {
                gaussian.rej_phieta(x, |bytes| rng.fill(bytes))
            }) {
                continue;
            }
            if reject(
                slice::from_ref(&pi.f),
                slice::from_ref(&cm),
                PHIETA_M_SIGMA_6,
                |x| gaussian.rej_phieta_m(x, |bytes| rng.fill(bytes)),
            ) {
                continue;
            }

            // Once c and f are fixed, the remaining equations are linear
            // in the committed witness, apart from ternary membership.
            let relation = lanes::Relation { c: &c, f: &pi.f };
            let transcript = self.profile.inner(&digest, pi);
            return lanes::prove(
                &mut pi.lanes_proof,
                self.pp,
                &relation,
                &opening,
                &witness.coefficients,
                rng,
                gaussian,
                &transcript,
            );
        }
    }

    /// Recover the two masks from the public responses, recompute the
    /// outer challenge, and check the inner proof against that challenge.
    pub fn verify(&self, proof: &rounding::Proof, absorb_high: impl FnOnce(&mut Shake256)) -> bool {
        let pi = &proof.pi;
        let violations = norm_check(&pi.z, PHIETA_SIGMA_6)
            | norm_check(slice::from_ref(&pi.f), PHIETA_M_SIGMA_6);
        if pi.z.len() != self.b.len() || violations >> 63 != 0 {
            return false;
        }

        // The witness used m = r - delta, where *every* coefficient
        // of delta is 30. Thus f + c*delta = u + c*r in the ring.
        let delta = Poly { poly: [CENTER; 32] };
        let f = rq::add(&pi.f, &rq::mul(&pi.c, &delta));

        // Substitute z = y + c*s and <b,s> - r = 61*v. The c terms
        // cancel in <b,z> - (u + c*r) - c*61*v, leaving <b,y> - u.
        let z: Vec<_> = pi.z.iter().map(rq::to_crt).collect();
        let bf = rq::crt_sub(&rq::crt_dot(self.b, &z), &rq::to_crt(&f));
        let ct = rq::crt_mul(&rq::to_crt(&pi.c), &self.target);
        let w = rq::crt_sub(&bf, &ct);

        // Hash w and the reconstructed key mask in the prover's order.
        // The compact profile also binds z and f into the inner transcript.
        let prefix = transcript::commit(&self.prefix, &proof.t);
        let (c, digest) = transcript::challenge(&prefix, &w, absorb_high);
        if c != pi.c {
            return false;
        }
        let relation = lanes::Relation { c: &c, f: &pi.f };
        let transcript = self.profile.inner(&digest, pi);
        lanes::verify(self.pp, &relation, &proof.t, &pi.lanes_proof, &transcript)
    }
}

/// Bit 63 is set if any coefficient lies outside [-bound, bound].
/// For a coefficient x in range both bound - x and bound + x are
/// nonnegative. Accumulate both signs across the full vector.
pub(crate) fn norm_check(z: &[Poly], bound: u64) -> u64 {
    let mut signs = 0;
    for p in z {
        for &x in &p.poly {
            signs |= bound.wrapping_sub(x as u64) | bound.wrapping_add(x as u64);
        }
    }
    signs
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
fn reject(z: &[Poly], shift: &[Poly], bound: u64, coin: impl FnOnce(i64) -> u64) -> bool {
    // For response z = y + a, the log density ratio depends on
    // ||y||^2 - ||z||^2 = ||z - a||^2 - ||z||^2 = <a, a - 2z>.
    // The coin applies the Gaussian scale for this particular response.
    let mut exponent = 0i64;
    for (response, offset) in z.iter().zip(shift) {
        for (&x, &a) in response.poly.iter().zip(&offset.poly) {
            exponent = exponent.wrapping_add(a * (a - 2 * x));
        }
    }

    // Draw the coin even if the norm fails so that each trial consumes
    // the same bytes up to this decision.
    (norm_check(z, bound) | coin(exponent)) >> 63 != 0
}
