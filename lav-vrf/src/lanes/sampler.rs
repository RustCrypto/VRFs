//! Uniform LANES ring elements and sparse challenges.
//!
//! The reference samples a vector of polynomials from one AES reader.
//! Restarting the reader at each polynomial would skip the remaining bytes
//! of its last squeeze block and change the public matrices.

use super::{QHAT, rqhat};
use crate::prg::{Aes256Ctr, uniform_word};

fn sample<'a>(out: impl Iterator<Item = &'a mut i64>, ctx: &mut Aes256Ctr) {
    let mut read = ctx.draws();
    for coeff in out {
        *coeff = rqhat::reduce_coeff(uniform_word::<4, QHAT>(&mut read)) as i64;
    }
}

#[cfg(any(
    feature = "hazmat",
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "aarch64"
))]
pub fn coefficients(out: &mut [i64], ctx: &mut Aes256Ctr) {
    sample(out.iter_mut(), ctx);
}

pub fn polys(out: &mut [rqhat::Poly], ctx: &mut Aes256Ctr) {
    sample(out.iter_mut().flat_map(|p| &mut p.poly), ctx);
}

/// Section 6.5 of Esgin et al. (ePrint 2022/141) bounds the LANES challenge
/// by `||c||_1 <= 44`. The [C reference] attains the bound on every draw.
/// Arrange the 128 coefficients in 32 rows of four columns. A partial
/// Fisher-Yates shuffle selects 11 signed positions in each column.
///
/// [C reference]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes/lanes_sampler.c
#[cfg(any(
    feature = "hazmat",
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "aarch64"
))]
pub fn challenge(ctx: &mut Aes256Ctr) -> rqhat::Poly16 {
    use crate::prg::draw;

    let mut c = rqhat::Poly16::default();
    let mut read = ctx.draws();

    // Six bytes hold 44 sign bits. Consume them least significant bit first.
    let mut signs = draw::<6>(&mut read);
    for column in 0..4 {
        for row in 32 - 11..32 {
            // Draw a uniform index among the first row + 1 positions.
            // Five bits cover all 32 rows, so retry indices past this row.
            let index = loop {
                let x = draw::<1>(&mut read) as usize & 31;
                if x <= row {
                    break 4 * x + column;
                }
            };

            // Move any displaced sign into the newly available row.
            // This increases the number of nonzero positions by one.
            c.poly[4 * row + column] = c.poly[index];
            c.poly[index] = 1 - 2 * (signs & 1) as i16;
            signs >>= 1;
        }
    }
    c
}

#[cfg(all(
    test,
    any(
        feature = "hazmat",
        target_arch = "x86",
        target_arch = "x86_64",
        target_arch = "aarch64"
    )
))]
#[test]
fn each_column_has_eleven_signed_positions() {
    let mut ctx = Aes256Ctr::new(&[42; 32], 0);
    for _ in 0..32 {
        let c = challenge(&mut ctx);
        assert!(c.poly.iter().all(|x| (-1..=1).contains(x)));
        for column in 0..4 {
            let entries = c.poly[column..].iter().step_by(4);
            assert_eq!(entries.filter(|&&x| x != 0).count(), 11);
        }
    }
}
