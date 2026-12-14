//! Public matrix rows, the message vector `G(msg)`, and ternary keys.
//!
//! A coefficient modulo `q = q0 * p` is determined by its two residues.
//! Since `q0` and `p` are coprime, independently uniform residues give a
//! uniform element of the outer ring, coefficient by coefficient.

use crate::{
    lanes::plus::{Q0, rq},
    prg::{Aes256Ctr, uniform_word},
};
use shake::{ExtendableOutput, Shake256, Update, XofReader};

/// Draw the small residue first, then the large one. The reference takes
/// one byte for `q0 = 61` and five for `p` to limit the number of retries.
fn sample_crt(out: &mut [rq::Crt], mut read: impl FnMut(&mut [u8])) {
    // Draw directly in the stored representation. Multiplication by the
    // Plantard scale permutes the residues modulo p, so a uniform encoded
    // residue also represents a uniform coefficient.
    for poly in out {
        for (q0, p) in poly.poly_q0.iter_mut().zip(&mut poly.poly_p) {
            *q0 = rq::modq0(uniform_word::<1, Q0>(&mut read)) as i32;
            *p = rq::modp(uniform_word::<5, { rq::P }>(&mut read)) as i64;
        }
    }
}

/// Expand one public matrix row, observing AES squeeze block boundaries.
pub fn crt(out: &mut [rq::Crt], ctx: &mut Aes256Ctr) {
    sample_crt(out, ctx.draws());
}

/// Hash the message to `G(msg)` with the same residue distribution. SHAKE256
/// supplies a continuous stream, so even a five-byte word can span blocks.
pub fn g_crt(out: &mut [rq::Crt], msg: &[u8]) {
    let mut xof = Shake256::default().chain(msg).finalize_xof();
    sample_crt(out, |bytes| xof.read(bytes));
}

pub fn ternary(out: &mut [rq::Poly], ctx: &mut Aes256Ctr) {
    sample_ternary(out, ctx.draws());
}

/// Discard 255, leaving 85 representatives of each residue modulo three.
/// Subtracting one then gives the secret alphabet `{-1, 0, 1}`.
pub(crate) fn sample_ternary(out: &mut [rq::Poly], mut read: impl FnMut(&mut [u8])) {
    for poly in out {
        for coeff in &mut poly.poly {
            let x = uniform_word::<1, 3>(&mut read);
            *coeff = i64::from(mod3(x as u16)) - 1;
        }
    }
}

// Keep the reduction separate for the assembly-level checkct probe.
#[inline]
pub(crate) fn mod3(x: u16) -> u16 {
    x % 3
}
