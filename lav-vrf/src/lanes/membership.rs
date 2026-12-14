//! Ternary membership for the last four witness blocks.
//!
//! Each quartic slot contains a scalar `s`. The cubic `s^3 - s` vanishes
//! precisely for `s` in `{-1, 0, 1}`. We combine the four cubics with the
//! challenge polynomials `alpha`, as in the multiplicative part of [ENS20,
//! Figs. 3 and 4]. The first two blocks hold a mask and a rounding error,
//! so imposing this restriction on them would reject honest witnesses.
//!
//! [ENS20, Figs. 3 and 4]: https://eprint.iacr.org/2020/518.pdf#page=19

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use super::QHAT;
use super::{
    Proof, PublicCommitment, PublicParams,
    rqhat::{self, Poly},
};

/// Commit to the coefficients of the masked cubic before learning `c`.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(super) fn prove(
    proof: &mut Proof,
    pp: &PublicParams,
    witness: &[i64; 192],
    r: &[Poly; 22],
    y: &[Poly; 22],
    by: &[Poly; 6],
) {
    // Let b = B_i*y. The verifier can recover f = b - c*s from z = y + c*r.
    // Expanding the cubic at f gives
    //   f(f+c)(f-c) = b^3 - 3*s*b^2*c + (3*s^2-1)*b*c^2 - (s^3-s)*c^3.
    // The last term vanishes for ternary s. Rows 7 and 8 blind the three
    // remaining coefficients so they can later be opened with the same z.
    let mut v = pp.row(7, y);
    let mut t1 = rqhat::add(&pp.row(7, r), &pp.row(8, y));
    let mut t2 = pp.row(8, r);

    for (i, b) in by.iter().enumerate().skip(2) {
        // Multiply each power by its challenge once, then reuse that
        // product for the next power. These are quartic ring products.
        let ab = rqhat::mul(&proof.alpha[i - 2], b);
        let ab2 = rqhat::mul(&ab, b);
        let ab3 = rqhat::mul(&ab2, b);

        // Each scalar s acts on all four coefficients in its slot. Since
        // |s| <= 1, adding 3q and q keeps both signed terms nonnegative.
        // The largest accumulator after four blocks is less than 25q.
        let q = QHAT as i64;
        for j in 0..128 {
            let s = witness[32 * i + j / 4];
            v.poly[j] += ab3.poly[j];
            t1.poly[j] += 3 * q - 3 * s * ab2.poly[j];
            t2.poly[j] += q + (3 * s * s - 1) * ab.poly[j];
        }
    }

    // Only the reduced residues enter the transcript.
    rqhat::reduce(&mut v);
    rqhat::reduce(&mut t1);
    rqhat::reduce(&mut t2);
    proof.v = v;
    proof.t_n[1] = t1;
    proof.t_n[2] = t2;
}

/// Reconstruct the constant term `v` of the combined cubic from the opening.
pub(super) fn open(
    proof: &Proof,
    pp: &PublicParams,
    commitment: &PublicCommitment,
    c: &Poly,
    z: &[Poly; 22],
    bz: &[Poly; 6],
    alpha: &[Poly; 4],
) -> Poly {
    // B_7*z - c*t1 + c*(B_8*z - c*t2) cancels the r terms and B_8*y.
    // What remains is B_7*y minus the linear and quadratic terms in c.
    let linear = rqhat::sub(&pp.row(7, z), &rqhat::mul(c, &proof.t_n[1]));
    let quadratic = rqhat::sub(&pp.row(8, z), &rqhat::mul(c, &proof.t_n[2]));
    let mut v = rqhat::add(&linear, &rqhat::mul(c, &quadratic));

    // Since t_i = B_i*r + s, subtracting c*t_i from B_i*z yields f.
    // The corresponding weighted cubic restores the missing terms and
    // leaves B_7*y + sum_i alpha_i*b_i^3 for a ternary witness.
    for (i, row) in bz.iter().enumerate().skip(2) {
        let f = rqhat::sub(row, &rqhat::mul(c, &commitment.t[i]));
        let pair = rqhat::mul(&rqhat::add(&f, c), &rqhat::sub(&f, c));
        let cubic = rqhat::mul(&f, &pair);
        v = rqhat::add(&v, &rqhat::mul(&alpha[i - 2], &cubic));
    }
    v
}
