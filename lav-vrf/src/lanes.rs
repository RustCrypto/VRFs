//! LANES commitment and proof of the exact part of the rounding relation.
//!
//! [LaV, Section 2.4, Eq. (11)] imposes both linear and polynomial constraints
//! on a witness. Algorithm 2, line 22 specializes the linear relation to
//! `L*s = (f, 0)`. The witness `s = (u, m, d)` has six blocks of 32 scalars.
//! They hold the outer mask u, the centered rounding error m, and four
//! blocks of digits d. All six enter the linear relation, but only the
//! digits must satisfy the ternary [membership test](membership).
//!
//! The [C variant] of [ENS20, Figs. 3 and 4] uses one response vector. The
//! reference profile carries the prover's choices of both challenges. The
//! experimental compact profile derives them from the transcript instead.
//!
//! [LaV, Section 2.4, Eq. (11)]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=16
//! [C variant]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes/lanes.c
//! [ENS20, Figs. 3 and 4]: https://eprint.iacr.org/2020/518.pdf#page=19

mod membership;
mod ntt;
pub(crate) mod plus;
pub(crate) mod rqhat;
pub(crate) mod sampler;
#[cfg(test)]
mod tests;

use crate::prg::Aes256Ctr;
use alloc::{boxed::Box, vec, vec::Vec};
use core::array;
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use module_lattice::gaussian::Sampler as GaussianSampler;
use rqhat::{Poly, Poly16, canonical, convert, product, reduce_coeff, short_ntt};

pub(crate) use rqhat::QHAT;

/// The commitment key. The first six rows of `b` hide the witness.
/// Rows 6, 7, and 8 mask the linear and cubic proof equations.
pub struct PublicParams {
    pub b0: Box<[[Poly; 22]; 7]>,
    pub b: Box<[[Poly; 22]; 9]>,
}

/// Commitment to the randomness `t0 = B0*r` and witness `t = B*r + s`.
/// Compact replaces `t0` with its rounded value before hashing either row set.
#[derive(Copy, Clone, Default)]
pub struct PublicCommitment {
    pub t0: [Poly; 7],
    pub t: [Poly; 6],
}

/// Retain the short randomness for the response and its transform for the
/// three remaining commitment rows.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub struct SecretCommitment {
    r: [Poly16; 22],
    r_ntt: [Poly; 22],
    #[cfg(feature = "hazmat")]
    low: Option<[Poly; 7]>,
}

/// Algorithm 2, line 22 of ePrint 2022/141 gives the inner equations
/// `u + c*m = f` and `m - G*d = 0` for the witness (u, m, d).
/// Only c and f vary between proofs. Keep the two block rows implicit.
pub(crate) struct Relation<'a> {
    pub c: &'a plus::rq::Poly,
    pub f: &'a plus::rq::Poly,
}

/// One challenge scalar for each coefficient of the two equations.
pub(crate) const EQUATIONS: usize = 2 * 32;

/// The three auxiliary commitments `t_n` and the two rounds of the proof.
/// The four `alpha` weights combine the cubics and `gamma` combines the rows
/// of the linear relation. The sparse challenge `c` determines the response `z`.
#[derive(Clone, Default)]
pub struct Proof {
    #[cfg(feature = "hazmat")]
    pub(crate) compact: crate::hazmat::Opening,
    pub t_n: [Poly; 3],
    pub w: [Poly; 7],
    pub alpha: [Poly; 4],
    pub gamma: Vec<i64>,
    pub h: Poly,
    pub v: Poly,
    pub v_prime: Poly,
    pub c: Poly16,
    pub z: [Poly16; 22],
}

/// Source of the challenges at each round. Compact carries the previous digest.
pub(crate) enum InnerTranscript {
    Reference,
    #[cfg(feature = "hazmat")]
    Compact([u8; 32]),
}

/// Add `q` when the two's-complement representative is negative.
/// One correction suffices for inputs in `[-q, q)`.
#[inline]
fn con_add(x: u64, q: u64) -> u64 {
    x.wrapping_add((x >> 63).wrapping_neg() & q)
}

// Allocate a row at a time so the complete matrix never lives on the stack.
fn boxed_rows<T: Clone, const N: usize>(row: T) -> Box<[T; N]> {
    vec![row; N]
        .into_boxed_slice()
        .try_into()
        .unwrap_or_else(|_| unreachable!())
}

impl PublicParams {
    /// Expand the two structured matrices in transcript order (ENS20, Appendix C).
    pub fn generate(ctx: &mut Aes256Ctr) -> Self {
        // Each of the 32 quartic NTT factors represents the identity by
        // (1, 0, 0, 0), with 1 encoded in Plantard form.
        let mut one = Poly::default();
        for slot in one.poly.iter_mut().step_by(4) {
            *slot = rqhat::SCALE;
        }

        // B0 = [I_7 | U] and b = [0 | I_9 | V]. Store the identity and
        // zero blocks too, since the outer transcript includes every entry.
        let mut b0 = boxed_rows([Poly::default(); 22]);
        let mut b = boxed_rows([Poly::default(); 22]);
        for (i, row) in b0.iter_mut().enumerate() {
            row[i] = one;
            sampler::polys(&mut row[7..], ctx);
        }
        for (i, row) in b.iter_mut().enumerate() {
            row[7 + i] = one;
            sampler::polys(&mut row[16..], ctx);
        }
        Self { b0, b }
    }

    fn row(&self, i: usize, x: &[Poly; 22]) -> Poly {
        rqhat::inner_product_b(&self.b[i], x, i)
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
    fn apply_b0(&self, x: &[Poly; 22]) -> [Poly; 7] {
        array::from_fn(|i| rqhat::inner_product_b0(&self.b0[i], x, i))
    }

    /// Apply the six witness rows of `b`, denoted by `B` below.
    fn apply_b(&self, x: &[Poly; 22]) -> [Poly; 6] {
        array::from_fn(|i| self.row(i, x))
    }

    /// Open the first mask. From `z = y + c*r` and `t0 = B0*r`, the verifier
    /// gets `B0*y = B0*z - c*t0`. Compact uses rounded `t0` and corrects the
    /// resulting high parts with hints.
    pub(crate) fn open_mask(&self, t0: &[Poly; 7], z: &[Poly; 22], c: &Poly) -> [Poly; 7] {
        array::from_fn(|i| {
            let bz = rqhat::inner_product_b0(&self.b0[i], z, i);
            rqhat::sub(&bz, &rqhat::mul(c, &t0[i]))
        })
    }
}

/// Commit before LANES+ chooses its outer challenge. Each block of the
/// witness is already in slot order, so only the randomness needs a transform.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma")
)]
pub(crate) fn commit(
    pp: &PublicParams,
    witness: &[i64; 192],
    ctx: &mut Aes256Ctr,
    gaussian: &GaussianSampler,
    #[cfg(feature = "hazmat")] compact: bool,
) -> (PublicCommitment, SecretCommitment) {
    // Share one Gaussian vector r between the top and witness rows. Its
    // short coefficients and its NTT form describe the same opening.
    let mut r = [Poly16::default(); 22];
    for p in &mut r {
        gaussian.sample_s1(&mut p.poly, |bytes| ctx.fill(bytes));
    }
    let r_ntt = r.each_ref().map(short_ntt);
    let t0 = pp.apply_b0(&r_ntt);

    // Add each witness scalar to the constant coordinate of its quartic.
    // The widest sampler has |s| < 10 * 1_227_652 < QHAT, since its
    // base draw is at most nine. One conditional addition therefore
    // suffices to lift s before converting it to the mask's Plantard scale.
    let mut t = pp.apply_b(&r_ntt);
    for (row, block) in t.iter_mut().zip(witness.chunks_exact(32)) {
        for (slot, &s) in row.poly.iter_mut().step_by(4).zip(block) {
            *slot = reduce_coeff(*slot as u64 + convert(canonical(s))) as i64;
        }
    }

    // Only the seven top rows admit a correction by hints. The six witness
    // rows enter the linear and cubic equations exactly. Split t0 here so
    // the outer challenge already binds the value the decoder will recover.
    #[cfg(feature = "hazmat")]
    let (t0, low) = if compact {
        let mut high = t0;
        let low = crate::hazmat::split_commitment(&mut high);
        (high, Some(low))
    } else {
        (t0, None)
    };
    (
        PublicCommitment { t0, t },
        SecretCommitment {
            r,
            r_ntt,
            #[cfg(feature = "hazmat")]
            low,
        },
    )
}

/// One weighted equation, with slot weights `phi = 32*L^T*gamma` and
/// right-hand side `rhs = (f, 0)^T*gamma`, both in Plantard form.
struct LinearForm {
    phi: [u64; 192],
    rhs: u64,
}

impl Relation<'_> {
    /// For gamma = (a, b), the weighted sum of both equations is
    /// `a^T*u + (Rot(c)^T*a + b)^T*m - (G^T*b)^T*d = a^T*f`.
    /// Build these three weight vectors directly, avoiding a 64 x 192 matrix.
    fn combine(&self, gamma: &[i64]) -> LinearForm {
        debug_assert_eq!(gamma.len(), EQUATIONS);
        let (a, b) = gamma.split_at(32);
        let mut phi = [0; 192];
        let mut rhs = 0;

        // Treat each challenge as a Plantard residue. Multiplication
        // by an ordinary matrix entry removes that scale. The identity
        // blocks contribute a to the u weights and b to the m weights.
        for i in 0..32 {
            let (ai, bi) = (a[i] as u64, b[i] as u64);
            phi[i] = product(1, ai);
            phi[32 + i] += product(1, bi);
            rhs += product(canonical(self.f.poly[i]), ai);

            // Row i of Rot(c) gives coefficient i of the product c*m.
            // For j > i the term wraps around X^32 = -1, reversing
            // its sign. Accumulate into column j to apply the transpose.
            for (j, weight) in phi[32..64].iter_mut().enumerate() {
                let x = if j <= i {
                    self.c.poly[i - j]
                } else {
                    -self.c.poly[32 + i - j]
                };
                *weight += product(canonical(x), ai);
            }

            // Row i of G uses only the four digits of m[i]. Each digit
            // therefore receives just one weight, multiplied by -b[i].
            for (j, g) in crate::rounding::GADGET.into_iter().enumerate() {
                phi[64 + 4 * i + j] = product(canonical(-g), bi);
            }
        }

        // Each sum is below 33*q, which fits the 32-bit reduction bound.
        // Put Y = X^4. Averaging the 32 slot constants cancels Y^1 through
        // Y^31 at the roots of Y^32 + 1, leaving the constant coefficient.
        // Scale the weights by 32 to turn this average into a sum. The
        // offset occurs in every slot, so it already has the right scale.
        LinearForm {
            phi: phi.map(|x| convert(32 * reduce_coeff(x))),
            rhs: convert(reduce_coeff(rhs)),
        }
    }
}

impl LinearForm {
    /// Mask the weighted residual with `g`, whose constant coefficient is zero.
    /// In coefficient order `h[0] = a^T*(u + Rot(c)*m - f) + b^T*(m - G*d)`.
    #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
    fn mask(&self, mut g: Poly, witness: &[i64; 192]) -> Poly {
        // Each slot receives one scalar product per block. The other three
        // coordinates already contain the mask and receive no witness term.
        for (j, slot) in g.poly.iter_mut().step_by(4).enumerate() {
            let mut sum = *slot as u64 + QHAT - self.rhs;
            for i in (j..192).step_by(32) {
                sum += product(self.phi[i], convert(canonical(witness[i])));
            }
            *slot = reduce_coeff(sum) as i64;
        }
        g
    }

    /// Add the weighted sum of six ring elements to `acc`. A scalar acts
    /// on all four coordinates of its quartic factor, so coefficient `j`
    /// uses weight `j / 4` within each block.
    fn add_to(&self, mut acc: Poly, values: &[Poly; 6]) -> Poly {
        for (weights, value) in self.phi.chunks_exact(32).zip(values) {
            for (j, (dst, &x)) in acc.poly.iter_mut().zip(&value.poly).enumerate() {
                *dst += product(weights[j / 4], x as u64) as i64;
            }
        }
        rqhat::reduce(&mut acc);
        acc
    }
}

/// Produce one opening. A failed compact bound or hint check requires a
/// fresh commitment, so the caller restarts the outer proof on `false`.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma")
)]
#[expect(clippy::too_many_arguments)]
pub(crate) fn prove(
    out: &mut Proof,
    pp: &PublicParams,
    relation: &Relation<'_>,
    sec: &SecretCommitment,
    witness: &[i64; 192],
    ctx: &mut Aes256Ctr,
    gaussian: &GaussianSampler,
    transcript: &InnerTranscript,
) -> bool {
    // Commit to a random g with zero constant coefficient. This leaves
    // exactly the coefficient used to check the linear relation unmasked.
    let mut g = Poly::default();
    sampler::coefficients(&mut g.poly[1..], ctx);
    rqhat::ntt(&mut g);
    out.t_n[0] = rqhat::add(&pp.row(6, &sec.r_ntt), &g);

    // Compact omits the seven identity coordinates of z, so their masks
    // are zero. In both profiles w = B0*y and by = B*y.
    let start = match transcript {
        InnerTranscript::Reference => 0,
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(_) => 7,
    };
    let mut y = [Poly16::default(); 22];
    for p in &mut y[start..] {
        gaussian.sample_s2(&mut p.poly, |bytes| ctx.fill(bytes));
    }
    let y_ntt = y.each_ref().map(short_ntt);
    out.w = pp.apply_b0(&y_ntt);
    let by = pp.apply_b(&y_ntt);

    // First challenge. The reference consumes private stream bytes in
    // alpha, gamma order. Compact binds both to the same first-round hash.
    out.gamma.resize(EQUATIONS, 0);
    let round = match transcript {
        InnerTranscript::Reference => {
            sampler::polys(&mut out.alpha, ctx);
            sampler::coefficients(&mut out.gamma, ctx);
            InnerTranscript::Reference
        }
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(base) => {
            let high = out.w.map(crate::hazmat::high_mask);
            let first = crate::hazmat::first_round(base, &out.t_n[0], &high);
            out.alpha = first.alpha;
            out.gamma.copy_from_slice(&first.gamma);
            InnerTranscript::Compact(first.seed)
        }
    };

    // Open the cubic and linear relations with the same mask. Writing
    // F(x) = B_6*x + phi*(B*x), the linear opening is v' = F(y).
    membership::prove(out, pp, witness, &sec.r_ntt, &y_ntt, &by);
    let form = relation.combine(&out.gamma);
    out.h = form.mask(g, witness);
    out.v_prime = form.add_to(pp.row(6, &y_ntt), &by);

    // Both openings precede the second challenge. Respond in short
    // coefficient form with z = y + c*r.
    out.c = match round {
        InnerTranscript::Reference => sampler::challenge(ctx),
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(seed) => {
            out.compact.seed =
                crate::hazmat::last_round(&seed, &out.t_n, &out.h, &out.v, &out.v_prime);
            crate::hazmat::challenge(&out.compact.seed)
        }
    };
    for ((z, mask), r) in out.z.iter_mut().zip(&y).zip(&sec.r) {
        *z = rqhat::short_add(mask, &rqhat::short_mul(&out.c, r));
    }

    // In compact proofs the first seven polynomials contain c*r only.
    // Use them to generate hints, then match the decoded opening, which
    // stores only the other 15 polynomials.
    #[cfg(feature = "hazmat")]
    if let Some(low) = &sec.low {
        if response_norm2(&out.z[7..]) >= crate::hazmat::RESPONSE_BOUND {
            return false;
        }
        let Some(hints) = crate::hazmat::make_hints(out, low) else {
            return false;
        };
        out.compact.hints = hints;
        out.z[..7].fill(Poly16::default());
    }
    true
}

/// Strict squared Euclidean bound from `z_norm2_bound` in the [C verifier].
///
/// [C verifier]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes/lanes.c#L226
pub(crate) const Z_NORM2_BOUND: u64 = 403_616_040;

/// Even with all 22 x 128 coefficients at magnitude 2^15, the sum fits in u64.
fn response_norm2(z: &[Poly16]) -> u64 {
    z.iter()
        .flat_map(|p| &p.poly)
        .map(|&x| i64::from(x).pow(2) as u64)
        .sum()
}

/// Check the response length, open both relations, and check their transcript.
pub(crate) fn verify(
    pp: &PublicParams,
    relation: &Relation<'_>,
    commitment: &PublicCommitment,
    proof: &Proof,
    transcript: &InnerTranscript,
) -> bool {
    // Compact carries a seed in place of c and transmits 15 coordinates.
    // Its decoder supplies zeros for the seven omitted polynomials.
    let (bound, challenge) = match transcript {
        InnerTranscript::Reference => {
            if proof.gamma.len() != EQUATIONS {
                return false;
            }
            (Z_NORM2_BOUND, proof.c)
        }
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(_) => (
            crate::hazmat::RESPONSE_BOUND,
            crate::hazmat::challenge(&proof.compact.seed),
        ),
    };
    if response_norm2(&proof.z) >= bound {
        return false;
    }
    let z = proof.z.each_ref().map(short_ntt);
    let c = short_ntt(&challenge);

    // Check w directly in the reference proof. Compact reconstructs its
    // high parts with hints and derives alpha and gamma from them.
    #[cfg(feature = "hazmat")]
    let first;
    let (alpha, gamma, round) = match transcript {
        InnerTranscript::Reference => {
            if pp.open_mask(&commitment.t0, &z, &c) != proof.w {
                return false;
            }
            (
                &proof.alpha,
                proof.gamma.as_slice(),
                InnerTranscript::Reference,
            )
        }
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(base) => {
            let high =
                crate::hazmat::recover_mask(pp, &commitment.t0, &z, &c, &proof.compact.hints);
            first = crate::hazmat::first_round(base, &proof.t_n[0], &high);
            (
                &first.alpha,
                first.gamma.as_slice(),
                InnerTranscript::Compact(first.seed),
            )
        }
    };

    // Open the cubic and check that the weighted linear residual vanishes.
    // Its constant coefficient must be read after undoing the NTT.
    let bz = pp.apply_b(&z);
    let v = membership::open(proof, pp, commitment, &c, &z, &bz, alpha);
    if matches!(transcript, InnerTranscript::Reference) && v != proof.v {
        return false;
    }
    let mut h = proof.h;
    rqhat::intt(&mut h);
    if h.poly[0] != 0 {
        return false;
    }

    // Form tau = phi*t - rhs. Since t = B*r + s and h = g + phi*s - rhs,
    // tau + t_n[0] - h equals F(r) = B_6*r + phi*(B*r).
    let form = relation.combine(gamma);
    let mut offset = Poly::default();
    for slot in offset.poly.iter_mut().step_by(4) {
        *slot = (QHAT - form.rhs) as i64;
    }
    let tau = form.add_to(offset, &commitment.t);
    let fr = rqhat::sub(&rqhat::add(&tau, &proof.t_n[0]), &proof.h);

    // By linearity F(z) - c*F(r) = F(y) = v'. Compact authenticates both
    // reconstructed openings by repeating the final transcript hash.
    let fz = form.add_to(pp.row(6, &z), &bz);
    let v_prime = rqhat::sub(&fz, &rqhat::mul(&c, &fr));
    match round {
        InnerTranscript::Reference => v_prime == proof.v_prime,
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(seed) => {
            crate::hazmat::last_round(&seed, &proof.t_n, &proof.h, &v, &v_prime)
                == proof.compact.seed
        }
    }
}
