//! The LANES+ ring `R_q = (Z/qZ)[X]/(X^32 + 1)`.
//!
//! LaV rounds by dividing a canonical coefficient `x` by `q0 = 61`. Since
//! `q = q0 * p`, the residue `x mod q0` is exactly the discarded digit.
//! We can work modulo the two primes separately until we need the quotient.
//! See Esgin et al., [Section 6.5], and the [reference arithmetic] for the
//! exact primes, scaling, and order of coefficients in the transcript.
//!
//! [Section 6.5]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=32
//! [reference arithmetic]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes_plus/lanes_plus_rq.c

use super::Q0;
use crate::lanes::{con_add, ntt};
use core::{
    array,
    ops::{Add, AddAssign, Mul, Sub},
};
use module_lattice::ntt::pointwise_mul;

pub(crate) const P: u64 = 2_281_701_377;
const Q: u64 = Q0 * P;

/// Integer coefficients in ascending degree order. Small responses and
/// challenges use signed representatives. CRT lifts use `0..Q`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Poly {
    pub poly: [i64; 32],
}

/// Chinese remainder representation with canonical residues. The small
/// limb stays in coefficient order. The large limb carries the Plantard
/// factor `R = -2^64 mod P` in both coefficient and transform order.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Crt {
    pub poly_q0: [i32; 32],
    pub poly_p: [i64; 32],
}

/// The constant polynomial -1 has only its degree-zero residues set.
pub(crate) const NEG_ONE: Crt = {
    let mut poly_q0 = [0; 32];
    let mut poly_p = [0; 32];
    poly_q0[0] = (Q0 - 1) as i32;
    poly_p[0] = (P - R) as i64;
    Crt { poly_q0, poly_p }
};

// Plantard multiplication returns a*b/R modulo P. The conversions below
// first compute x/R for a nonnegative x of at most 40 bits. Multiplying
// this by R^2 or R^3 then yields x or x*R, respectively. The second
// products are below P^2, and P^2 + 2^32*P < 2^64 as required.
const R: u64 = ntt::scale::<P>();
const R2: u64 = R * R % P;
const R3: u64 = R2 * R % P;

#[inline]
pub(crate) fn modp(x: u64) -> u64 {
    ntt::mul::<P>(ntt::mul::<P>(x, 1), R2)
}

#[inline]
fn scaled(x: u64) -> u64 {
    ntt::mul::<P>(ntt::mul::<P>(x, 1), R3)
}

/// For the small modulus a single multiplication by its own scale suffices.
/// Even a full CRT lift times this factor is at most `Q * (Q0 - 1)`.
#[inline]
pub(crate) fn modq0(x: u64) -> u64 {
    ntt::mul::<Q0>(x, ntt::scale::<Q0>())
}

/// Split signed coefficients in `(-Q, Q)` into their two canonical residues.
pub fn to_crt(a: &Poly) -> Crt {
    // Adding Q once to negative coefficients puts both reductions in range
    // without changing either residue.
    let mut out = Crt::default();
    for (i, &x) in a.poly.iter().enumerate() {
        let x = con_add(x as u64, Q);
        out.poly_q0[i] = modq0(x) as i32;
        out.poly_p[i] = scaled(x) as i64;
    }
    out
}

/// Recover `floor(x / Q0)` for the canonical lift `x` of each CRT coefficient.
pub fn crt_round(a: &Crt) -> Poly {
    // Write x = x0 + Q0*t with 0 <= x0 < Q0. Reducing modulo P gives
    // t = (xp - x0)/Q0 mod P, where xp is the unscaled large residue.
    // Since 0 <= t < P, the canonical solution is already the quotient.
    // Since P mod 61 = 37 and 28*37 = 17*61 - 1, dividing 28*P + 1
    // by 61 gives an integer Q0_INV satisfying 61*Q0_INV = 1 mod P.
    const Q0_INV: u64 = (28 * P + 1) / Q0;
    const { assert!(Q0 * Q0_INV % P == 1) }

    Poly {
        poly: array::from_fn(|i| {
            // Remove R, then bias the difference by P to keep it in [0, 2P).
            // Multiplication by Q0_INV contributes 1/R, canceled by R^2.
            // The wider product fits since 2*P*Q0_INV + 2^32*P < 2^64.
            let xp = ntt::mul::<P>(a.poly_p[i] as u64, 1);
            let delta = xp + P - a.poly_q0[i] as u64;
            ntt::mul::<P>(ntt::mul::<P>(delta, Q0_INV), R2) as i64
        }),
    }
}

/// Reattach the discarded digit to recover the canonical lift `x0 + Q0*t`.
pub fn from_crt(a: &Crt) -> Poly {
    let t = crt_round(a);
    Poly {
        poly: array::from_fn(|i| i64::from(a.poly_q0[i]) + Q0 as i64 * t.poly[i]),
    }
}

/// Lift a rounded value `t` to `Q0*t`. Its residue modulo Q0 vanishes.
pub fn lift_rounding(t: &Poly) -> Crt {
    Crt {
        poly_q0: [0; 32],
        poly_p: t.poly.map(|x| scaled(Q0 * x as u64) as i64),
    }
}

/// Multiply modulo `X^32 + 1` with one Karatsuba split (Knuth, TAOCP,
/// vol. 2, Section 4.3.3, part A). Each caller supplies the subtraction
/// and multiplication for its coefficient representation. Both `i32`
/// and `i64` have zero as their default value and hold the partial sums.
fn negacyclic<T>(
    a: &[T; 32],
    b: &[T; 32],
    difference: impl Fn(T, T) -> T,
    product: impl Fn(T, T) -> T,
) -> [T; 32]
where
    T: Copy + Default + Add<Output = T> + AddAssign + Sub<Output = T>,
{
    // Write a = a0 + X^16*a1 and likewise for b. The cross term
    // a0*b1 + a1*b0 equals (a0 - a1)*(b1 - b0) + a0*b0 + a1*b1.
    // Thus three length-16 convolutions suffice in place of four.
    let da: [_; 16] = array::from_fn(|i| difference(a[i], a[i + 16]));
    let db: [_; 16] = array::from_fn(|i| difference(b[i + 16], b[i]));
    let mut lo = [T::default(); 32];
    let mut hi = [T::default(); 32];
    let mut diff = [T::default(); 32];
    for i in 0..16 {
        for j in 0..16 {
            lo[i + j] += product(a[i], b[j]);
            hi[i + j] += product(a[i + 16], b[j + 16]);
            diff[i + j] += product(da[i], db[j]);
        }
    }

    // X^32 = -1 makes the product lo - hi + X^16*cross. Split
    // cross = diff + lo + hi at degree 16, so its upper half wraps
    // around with its sign reversed and its lower half shifts up.
    let mut out = [T::default(); 32];
    for i in 0..16 {
        let cross_lo = diff[i] + lo[i] + hi[i];
        let cross_hi = diff[i + 16] + lo[i + 16] + hi[i + 16];
        out[i] = lo[i] - hi[i] - cross_hi;
        out[i + 16] = lo[i + 16] - hi[i + 16] + cross_lo;
    }
    out
}

/// Multiply signed polynomials over the integers. LaV uses this for a
/// small challenge times a ternary secret or centered rounding digit.
pub fn mul(a: &Poly, b: &Poly) -> Poly {
    Poly {
        poly: negacyclic(&a.poly, &b.poly, Sub::sub, Mul::mul),
    }
}

pub fn add(a: &Poly, b: &Poly) -> Poly {
    Poly {
        poly: array::from_fn(|i| a.poly[i] + b.poly[i]),
    }
}

// An NTT of length 32 modulo X^32 + 1 needs a primitive 64th root.
// Of the two field group orders, only P - 1 is divisible by 64.
// The C implementation fixes this choice of root and its bit-reversed
// powers. The inputs already carry R, so the transform preserves it.
const TRANSFORM: ntt::Transform<P> = ntt::Transform::new(216_937_880);

pub fn rp_ntt(a: &mut [i64; 32]) {
    TRANSFORM.forward(a);
}

pub fn rp_intt(a: &mut [i64; 32]) {
    TRANSFORM.inverse(a);
}

/// Multiply the small limbs in coefficient order, even for transformed inputs.
fn mul_q0(a: &[i32; 32], b: &[i32; 32]) -> [i32; 32] {
    // Each signed coefficient sums 32 products of residues at most 60.
    // Adding a multiple of Q0 above 32*60^2 keeps reduction unsigned.
    const BIAS: i32 = (32 * (Q0 - 1).pow(2)).div_ceil(Q0) as i32 * Q0 as i32;
    negacyclic(a, b, Sub::sub, Mul::mul).map(|x| modq0((x + BIAS) as u64) as i32)
}

/// Multiply in coefficient order in both limbs.
pub fn crt_mul(a: &Crt, b: &Crt) -> Crt {
    // Reduce the two differences before Plantard multiplication. For
    // scaled factors the product is (x*R)*(y*R)/R = x*y*R.
    let difference = |x: i64, y: i64| con_add((x - y) as u64, P) as i64;
    let product = |x: i64, y: i64| ntt::mul::<P>(x as u64, y as u64) as i64;
    let large = negacyclic(&a.poly_p, &b.poly_p, difference, product);

    // Each of lo and hi lies in [0, 16P), and cross in [0, 48P).
    // Bias lo - hi +/- cross by 64P before the final reduction.
    Crt {
        poly_q0: mul_q0(&a.poly_q0, &b.poly_q0),
        poly_p: large.map(|x| modp((x + 64 * P as i64) as u64) as i64),
    }
}

/// A scaled coordinate in the fully split ring modulo P.
#[derive(Clone, Copy)]
struct PlantardP(i64);

impl Mul for PlantardP {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self(ntt::mul::<P>(self.0 as u64, rhs.0 as u64) as i64)
    }
}

/// Multiply with both large limbs in transform order.
pub fn crt_mul_ntt(a: &Crt, b: &Crt) -> Crt {
    // Each coordinate is an evaluation at a root of X^32 + 1, so
    // polynomial multiplication becomes pointwise multiplication.
    // Small blocks let LLVM eliminate the conversions to and from PlantardP.
    const BLOCK: usize = 2;
    let mut poly_p = [0; 32];
    for i in (0..32).step_by(BLOCK) {
        let lhs: [_; BLOCK] = array::from_fn(|j| PlantardP(a.poly_p[i + j]));
        let rhs = array::from_fn(|j| PlantardP(b.poly_p[i + j]));
        let product = pointwise_mul(&lhs, &rhs);
        poly_p[i..i + BLOCK].copy_from_slice(&product.map(|x| x.0));
    }
    Crt {
        poly_q0: mul_q0(&a.poly_q0, &b.poly_q0),
        poly_p,
    }
}

/// Subtract in each limb. The difference lies in `(-m, m)` for its
/// modulus `m`, so adding `m` once to negative results suffices.
pub fn crt_sub(a: &Crt, b: &Crt) -> Crt {
    Crt {
        poly_q0: array::from_fn(|i| con_add((a.poly_q0[i] - b.poly_q0[i]) as u64, Q0) as i32),
        poly_p: array::from_fn(|i| con_add((a.poly_p[i] - b.poly_p[i]) as u64, P) as i64),
    }
}

/// Dot product in coefficient order.
pub fn crt_dot(a: &[Crt], b: &[Crt]) -> Crt {
    dot(a, b, crt_mul)
}

/// Dot product with the large limbs in transform order.
pub fn crt_dot_ntt(a: &[Crt], b: &[Crt]) -> Crt {
    dot(a, b, crt_mul_ntt)
}

fn dot(a: &[Crt], b: &[Crt], multiply: impl Fn(&Crt, &Crt) -> Crt) -> Crt {
    assert_eq!(a.len(), b.len(), "inner product dimensions must match");

    // With 40 terms each limb sums to less than 40 times its modulus.
    // This fits the accumulators, so one reduction per sum suffices.
    let mut sum = Crt::default();
    for (x, y) in a.iter().zip(b) {
        let term = multiply(x, y);
        for i in 0..32 {
            sum.poly_q0[i] += term.poly_q0[i];
            sum.poly_p[i] += term.poly_p[i];
        }
    }
    for i in 0..32 {
        sum.poly_q0[i] = modq0(sum.poly_q0[i] as u64) as i32;
        sum.poly_p[i] = modp(sum.poly_p[i] as u64) as i64;
    }
    sum
}
