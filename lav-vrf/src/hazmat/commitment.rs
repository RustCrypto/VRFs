//! Compressed openings for the LANES commitment `t0 = r2 + B' r1`.
//!
//! Two different roundings save space. The outer hash binds the rounded
//! top commitment `STEP*T`. The verifier reproduces this from the transmitted
//! quotient T alone. The first inner hash binds the cyclic high parts of
//! the mask `w = B'*y`. Reproducing those takes a hint at each bin crossing.
//! Neither hash requires the original low part `t_low = t0 - STEP*T`.
//!
//! See [LNS21a, Appendix B, Figs. 5 and 6][lns]. The concrete bounds are
//! experimental choices for the C parameter set. See [Lav128Compact][super::Lav128Compact].
//!
//! [lns]: https://opencryptology.org/2020/1448/versions/20240114T061314Z.pdf#page=24

use crate::lanes::{self, rqhat};

const Q: i64 = lanes::QHAT as i64;
// LaV, Section 6.5, sets D = 13 in the size estimate of Eq. (12).
// This is independent of K = 26 in the public-key relation.
pub(crate) const STEP: i64 = 1 << 13;

// For masks, 508 bins of width 2 * gamma cover Q - 1 residues. The
// remaining residue belongs to the bin centered on zero.
const BINS: i64 = 508;
const WIDTH: i64 = (Q - 1) / BINS;
const GAMMA: i64 = WIDTH / 2;
const _: () = assert!(2 * GAMMA * BINS + 1 == Q);

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
const DELTA: i64 = 192;
pub(crate) const COEFFICIENTS: usize = 7 * 128;
pub(crate) const MAX_HINTS: usize = 128;
// Dropping the seven identity coordinates leaves 15 of 22 responses.
// Scale the squared norm bound to keep the same budget per coefficient.
pub(crate) const RESPONSE_BOUND: u64 = lanes::Z_NORM2_BOUND * 15 / 22;

/// A bit for each of the 7 x 128 mask coefficients, in row-major order.
#[derive(Clone)]
pub(crate) struct Hints([u8; COEFFICIENTS / 8]);

impl Default for Hints {
    fn default() -> Self {
        Self([0; COEFFICIENTS / 8])
    }
}

impl Hints {
    pub(crate) fn get(&self, i: usize) -> bool {
        self.0[i / 8] & (1 << (i % 8)) != 0
    }

    pub(crate) fn set(&mut self, i: usize) {
        self.record(i, true);
    }

    fn record(&mut self, i: usize, changed: bool) {
        self.0[i / 8] |= u8::from(changed) << (i % 8);
    }

    pub(crate) fn weight(&self) -> usize {
        self.0.iter().map(|b| b.count_ones() as usize).sum()
    }
}

/// Data needed to recover the first-round high masks from the short response.
#[derive(Clone, Default)]
pub(crate) struct Opening {
    pub(crate) seed: [u8; 32],
    pub(crate) hints: Hints,
}

/// Split `x = high * WIDTH + low (mod Q)` using cyclic indices `0..BINS`.
fn decompose(x: i64) -> (i64, i64) {
    // Round to the nearest bin, assigning half-way ties to the lower
    // index. An ordinary bin has -GAMMA < low <= GAMMA.
    let x = x.rem_euclid(Q);
    let high = (x + GAMMA - 1) / WIDTH;

    // Index BINS wraps to zero. Its center is Q, one more than
    // BINS * WIDTH, so subtract the extra unit from the low part too.
    let wrap = i64::from(high == BINS);
    (high - wrap * BINS, x - high * WIDTH - wrap)
}

/// LNS21a, Fig. 5. A correction smaller than half a bin can cross only
/// the nearer boundary. A positive low part lies above the center, so a
/// crossing goes to the next bin. A negative one goes to the previous bin.
fn use_hint(x: i64, hint: bool) -> i64 {
    let (high, low) = decompose(x);
    if hint {
        (high + if low > 0 { 1 } else { -1 }).rem_euclid(BINS)
    } else {
        high
    }
}

/// For a canonical commitment coefficient `x`, return the nearest quotient
/// `T` with ties rounded down. Adding one less than half a step delays the
/// increment until the remainder first exceeds `STEP / 2`. Thus 4096
/// gives (T, low) = (0, 4096), while 4097 gives (1, -4095).
pub(crate) const fn round_quotient(x: i64) -> i64 {
    (x + STEP / 2 - 1) / STEP
}

// Even the largest rounded multiple must remain a canonical residue.
// Otherwise the NTT would reduce it and the wire quotient would change.
const _: () = assert!(round_quotient(Q - 1) * STEP < Q);

/// Replace `t0` with `STEP * T` and return the discarded low part in NTT form.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn split_commitment(t0: &mut [rqhat::Poly; 7]) -> [rqhat::Poly; 7] {
    core::array::from_fn(|i| {
        // Power2Round bounds each ordinary coefficient of t_low, which
        // we will convolve with c. Rounding the NTT slots would give no
        // such bound after inversion. Store negative remainders modulo Q.
        rqhat::intt(&mut t0[i]);
        let mut low = rqhat::Poly::default();
        for (t, lo) in t0[i].poly.iter_mut().zip(&mut low.poly) {
            let rounded = round_quotient(*t) * STEP;
            *lo = (*t - rounded).rem_euclid(Q);
            *t = rounded;
        }

        // The outer challenge hashes the rounded NTT commitment. The
        // prover later multiplies the low part by the challenge in this domain.
        rqhat::ntt(&mut t0[i]);
        rqhat::ntt(&mut low);
        low
    })
}

/// Return mask indices in coefficient order for the first transcript hash.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn high_mask(mut w: rqhat::Poly) -> rqhat::Poly {
    rqhat::intt(&mut w);
    w.poly = w.poly.map(|x| decompose(x).0);
    w
}

/// Mark the coefficients whose public opening lies in a different bin.
/// If any correction is ambiguous or the hint count exceeds the wire
/// limit, the caller must restart with a fresh commitment.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn make_hints(pi: &lanes::Proof, low: &[rqhat::Poly; 7]) -> Option<Hints> {
    // LNS21a, Fig. 6 with the identity block first. Substitute
    // z1 = y + c*r1 and STEP*T = r2 + B'*r1 - t_low into the public
    // opening a = B'*z1 - c*STEP*T. The B'*r1 terms cancel, leaving
    // a = (w - c*r2) + e. For e = c*t_low the triangle inequality gives
    // only |e_j| <= 44*4096 > GAMMA, so check the actual product.
    let c = rqhat::short_ntt(&pi.c);
    let mut hints = Hints::default();
    let mut reject = false;
    for (i, t_low) in low.iter().enumerate() {
        let mut w = pi.w[i];
        rqhat::intt(&mut w);
        let mut error = rqhat::mul(&c, t_low);
        rqhat::intt(&mut error);
        for (j, (&w, &e)) in w.poly.iter().zip(&error.poly).enumerate() {
            // The omitted coordinates have y = 0, hence z2 = c*r2.
            // By Lemma B.2, keeping l = w - z2 more than DELTA inside
            // its bin makes HighBits(l) = HighBits(w). Check both here.
            let cr = i64::from(pi.z[i].poly[j]);
            let (high, remainder) = decompose(w - cr);
            reject |=
                (cr.abs() > DELTA) | (remainder.abs() >= GAMMA - DELTA) | (high != decompose(w).0);

            // Center e and compute MakeHint(-e, a, WIDTH). The minus sign
            // matters. Lemma B.1 recovers HighBits(a - e) = HighBits(l)
            // from a and this one bit, without transmitting e itself.
            let e = e - Q * i64::from(e > Q / 2);
            reject |= e.abs() >= GAMMA;
            let public = w - cr + e;
            hints.record(128 * i + j, decompose(public).0 != high);
        }
    }
    (!reject & (hints.weight() <= MAX_HINTS)).then_some(hints)
}

/// Recover the seven high masks for replaying the first transcript round.
pub(crate) fn recover_mask(
    pp: &lanes::PublicParams,
    t_high: &[rqhat::Poly; 7],
    z: &[rqhat::Poly; 22],
    c: &rqhat::Poly,
    hints: &Hints,
) -> [rqhat::Poly; 7] {
    // The decoder leaves z2 zero. Thus B0*z - c*t_high is exactly
    // B'*z1 - c*STEP*T, the public value computed in make_hints.
    let mut masks = pp.open_mask(t_high, z, c);
    for (i, p) in masks.iter_mut().enumerate() {
        rqhat::intt(p);
        for (j, x) in p.poly.iter_mut().enumerate() {
            *x = use_hint(*x, hints.get(128 * i + j));
        }
    }
    masks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_power2round_transition() {
        // Each tie belongs to the lower quotient. The last interval ends
        // at Q - 1, just 4032 above its center, so it has no upper tie.
        for t in 0..8192 {
            let tie = t * STEP + STEP / 2;
            assert_eq!(round_quotient(tie), t);
            assert_eq!(round_quotient(tie + 1), t + 1);
        }
        assert_eq!(round_quotient(Q - 1), 8192);
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
    #[test]
    fn same_quotient_different_hints() {
        // The example in COMPACT.md with c = 1. Both coefficients round
        // to 3*8192, but only the first leaves a remainder of 300.
        let mut top = [rqhat::Poly::default(); 7];
        top[0].poly[..2].copy_from_slice(&[24_876, 24_576]);
        rqhat::ntt(&mut top[0]);
        let low = split_commitment(&mut top);
        rqhat::intt(&mut top[0]);
        assert_eq!(top[0].poly[..2], [3 * STEP; 2]);

        // Both masks are in bin zero. Only 65800 + 300 crosses the
        // boundary at 66056. Recover the same bin from both openings.
        let mut pi = lanes::Proof::default();
        pi.c.poly[0] = 1;
        pi.z[0].poly[..2].fill(100);
        pi.w[0].poly[..2].fill(65_900);
        rqhat::ntt(&mut pi.w[0]);
        let hints = make_hints(&pi, &low).unwrap();
        assert_eq!(hints.weight(), 1);
        assert!(hints.get(0));
        assert_eq!(decompose(66_100), (1, -66_012));
        assert_eq!(use_hint(66_100, hints.get(0)), 0);
        assert_eq!(use_hint(65_800, hints.get(1)), 0);
    }

    #[test]
    fn rounding_at_bin_boundaries_and_wraparound() {
        assert_eq!((WIDTH, GAMMA), (132_112, 66_056));
        for (x, expected) in [
            (0, (0, 0)),
            (GAMMA, (0, GAMMA)),
            (GAMMA + 1, (1, 1 - GAMMA)),
            (Q - 1, (0, -1)),
            (Q - GAMMA, (0, -GAMMA)),
            (Q - GAMMA - 1, (507, GAMMA)),
        ] {
            assert_eq!(decompose(x), expected);
            assert_eq!(decompose(x - Q), expected);
        }
        for bin in 0..508 {
            for offset in [-GAMMA, 1 - GAMMA, -1, 0, 1, GAMMA - 1, GAMMA] {
                let x = bin * WIDTH + offset;
                for change in [1 - GAMMA, -1, 0, 1, GAMMA - 1] {
                    let wanted = decompose(x + change).0;
                    let hint = decompose(x).0 != wanted;
                    assert_eq!(use_hint(x, hint), wanted);
                }
            }
        }
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
    #[test]
    fn hints_at_both_edges_of_bin_zero() {
        // Use c = 1 to isolate rounding from convolution. Start one unit
        // inside the permitted margin and cross each boundary by one unit.
        let edge = GAMMA - DELTA - 1;
        let error = DELTA + 2;
        let mut pi = lanes::Proof::default();
        pi.c.poly[0] = 1;
        pi.w[0].poly[..2].copy_from_slice(&[edge, Q - edge]);
        rqhat::ntt(&mut pi.w[0]);

        let mut low = [rqhat::Poly::default(); 7];
        low[0].poly[..2].copy_from_slice(&[error, Q - error]);
        rqhat::ntt(&mut low[0]);

        let hints = make_hints(&pi, &low).unwrap();
        assert_eq!(hints.weight(), 2);
        assert_eq!(use_hint(edge + error, hints.get(0)), 0);
        assert_eq!(use_hint(-edge - error, hints.get(1)), 0);

        // Moving w - c*r2 onto the excluded margin forces a fresh opening.
        pi.z[0].poly[0] = -1;
        assert!(make_hints(&pi, &low).is_none());
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
    #[test]
    fn power2round_splits_coefficients_before_ntt() {
        let values = [0, 1, STEP / 2, STEP / 2 + 1, STEP - 1, Q - 1];
        let mut top = [rqhat::Poly {
            poly: core::array::from_fn(|i| values[i % values.len()]),
        }; 7];
        for p in &mut top {
            rqhat::ntt(p);
        }
        let mut low = split_commitment(&mut top);
        for (p, l) in top.iter_mut().zip(&mut low) {
            rqhat::intt(p);
            rqhat::intt(l);
            for (i, (&hi, &lo)) in p.poly.iter().zip(&l.poly).enumerate() {
                assert_eq!(hi % STEP, 0);
                assert_eq!((hi + lo) % Q, values[i % values.len()]);
                let lo = if lo > Q / 2 { lo - Q } else { lo };
                assert!((1 - STEP / 2..=STEP / 2).contains(&lo));
            }
        }
    }
}
