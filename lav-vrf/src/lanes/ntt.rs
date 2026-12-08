//! Radix-2 NTTs for the two LaV rings. The five stages leave 32 scalar
//! coordinates modulo P in LANES+ and 32 quartic factors modulo QHAT in LANES.

use super::con_add;

/// Group `i` uses `roots[GROUPS + i]` for all its butterflies. The group
/// count is a const parameter so the compiler knows the butterfly stride.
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

/// Butterfly outputs for reduced residues. Each needs at most one correction.
#[inline]
fn sum_diff(x: u64, y: u64, q: u64) -> (u64, u64) {
    let sum = con_add(x.wrapping_add(y).wrapping_sub(q), q);
    let diff = con_add(x.wrapping_sub(y), q);
    (sum, diff)
}

/// Cooley–Tukey. The first twiddle includes the high half's input scaling.
/// LANES converts the low half to Plantard form here; LANES+ already uses it.
pub(super) fn forward<const N: usize>(
    coefficients: &mut [i64; N],
    roots: &[u64; 32],
    q: u64,
    mul_twiddle: impl Fn(u64, u64) -> u64,
    convert: impl Fn(u64) -> u64,
) {
    let butterfly = |x, y, root| sum_diff(x, mul_twiddle(y, root), q);
    stage::<1, N>(coefficients, roots, |x, y, root| {
        butterfly(convert(x), y, root)
    });
    stage::<2, N>(coefficients, roots, butterfly);
    stage::<4, N>(coefficients, roots, butterfly);
    stage::<8, N>(coefficients, roots, butterfly);
    stage::<16, N>(coefficients, roots, butterfly);
}

/// Gentleman–Sande. The last inverse twiddle includes the normalization
/// of the difference. Apply the corresponding scale to the sum.
pub(super) fn inverse<const N: usize>(
    coefficients: &mut [i64; N],
    roots: &[u64; 32],
    q: u64,
    mul_twiddle: impl Fn(u64, u64) -> u64,
    inverse_scale: u64,
) {
    let butterfly = |x, y, root| {
        let (sum, diff) = sum_diff(x, y, q);
        (sum, mul_twiddle(diff, root))
    };
    stage::<16, N>(coefficients, roots, butterfly);
    stage::<8, N>(coefficients, roots, butterfly);
    stage::<4, N>(coefficients, roots, butterfly);
    stage::<2, N>(coefficients, roots, butterfly);
    stage::<1, N>(coefficients, roots, |x, y, root| {
        let (sum, diff) = butterfly(x, y, root);
        (mul_twiddle(sum, inverse_scale), diff)
    });
}
