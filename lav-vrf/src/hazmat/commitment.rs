//! Coefficient-domain rounding, short openings, and hints (LNS21a Appendix B).

use crate::lanes::{self, rqhat};

const Q: i64 = lanes::QHAT as i64;
pub(crate) const STEP: i64 = 1 << 13;
const WIDTH: i64 = (Q - 1) / 508;
const GAMMA: i64 = WIDTH / 2;
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
const DELTA: i64 = 192;
pub(crate) const COEFFICIENTS: usize = 7 * 128;
pub(crate) const MAX_HINTS: usize = 128;
// Scale the C squared Euclidean bound by the number of transmitted coordinates.
pub(crate) const RESPONSE_BOUND: u64 = lanes::Z_NORM2_BOUND * 15 / 22;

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
        self.0[i / 8] |= 1 << (i % 8);
    }

    pub(crate) fn weight(&self) -> usize {
        self.0.iter().map(|b| b.count_ones() as usize).sum()
    }
}

#[derive(Clone, Default)]
pub(crate) struct Opening {
    pub(crate) seed: [u8; 32],
    pub(crate) hints: Hints,
}

// Decomposeq and UseHintq (LNS21a Fig. 5), including the wraparound bin.
fn decompose(x: i64) -> (i64, i64) {
    let x = x.rem_euclid(Q);
    let high = (x + GAMMA - 1) / WIDTH;
    if high == (Q - 1) / WIDTH {
        (0, x - Q)
    } else {
        (high, x - high * WIDTH)
    }
}

fn use_hint(x: i64, hint: bool) -> i64 {
    let (high, low) = decompose(x);
    if hint {
        (high + if low > 0 { 1 } else { -1 }).rem_euclid((Q - 1) / WIDTH)
    } else {
        high
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn split_commitment(t0: &mut [rqhat::Poly; 7]) -> [rqhat::Poly; 7] {
    core::array::from_fn(|i| {
        rqhat::intt(&mut t0[i]);
        let mut low = rqhat::Poly::default();
        for (t, lo) in t0[i].poly.iter_mut().zip(&mut low.poly) {
            let rounded = ((*t + STEP / 2 - 1) / STEP) * STEP;
            *lo = (*t - rounded).rem_euclid(Q);
            *t = rounded;
        }
        rqhat::ntt(&mut t0[i]);
        rqhat::ntt(&mut low);
        low
    })
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn high_mask(mut w: rqhat::Poly) -> rqhat::Poly {
    rqhat::intt(&mut w);
    w.poly = w.poly.map(|x| decompose(x).0);
    w
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn make_hints(
    pi: &lanes::Proof,
    low: &[rqhat::Poly; 7],
) -> Option<Hints> {
    let mut c = rqhat::Poly {
        poly: pi.c.poly.map(|x| i64::from(x).rem_euclid(Q)),
    };
    rqhat::ntt(&mut c);
    let mut hints = Hints::default();
    let mut reject = false;
    for (i, t_low) in low.iter().enumerate() {
        let mut w = pi.w[i];
        rqhat::intt(&mut w);
        let mut error = rqhat::mul(&c, t_low);
        rqhat::intt(&mut error);
        for (j, (&w, &e)) in w.poly.iter().zip(&error.poly).enumerate() {
            // y is zero in the identity block, so this private slot contains c*r2.
            let cr = i64::from(pi.z[i].poly[j]);
            let (high, remainder) = decompose(w - cr);
            let e = if e > Q / 2 { e - Q } else { e };
            reject |= (cr.abs() > DELTA)
                | (remainder.abs() >= GAMMA - DELTA)
                | (high != decompose(w).0)
                | (e.abs() >= GAMMA);
            let public = w - cr + e;
            let bit = 128 * i + j;
            hints.0[bit / 8] |= u8::from(decompose(public).0 != high) << (bit % 8);
        }
    }
    (!reject & (hints.weight() <= MAX_HINTS)).then_some(hints)
}

pub(crate) fn recover_mask(
    pp: &lanes::PublicParams,
    t_high: &[rqhat::Poly; 7],
    z: &[rqhat::Poly; 22],
    c: &rqhat::Poly,
    hints: &Hints,
) -> [rqhat::Poly; 7] {
    core::array::from_fn(|i| {
        // Decoder fills identity coordinates with zero: B0*z = B'*z1.
        let bz = rqhat::inner_product_b0(&pp.B0[i], z, i);
        let mut p = rqhat::sub(&bz, &rqhat::mul(c, &t_high[i]));
        rqhat::intt(&mut p);
        for (j, x) in p.poly.iter_mut().enumerate() {
            *x = use_hint(*x, hints.get(128 * i + j));
        }
        p
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
