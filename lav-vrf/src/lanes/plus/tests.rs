//! Exercise the shared CRT arithmetic on every supported architecture.

use super::rq;
use core::array;

const Q0: i64 = 61;
const P: i64 = 2_281_701_377;
const Q: i64 = Q0 * P;

#[test]
fn crt_conversion_and_rounding() {
    let values = [
        -Q + 1,
        -P,
        -Q0 - 1,
        -Q0,
        -1,
        0,
        1,
        Q0 - 1,
        Q0,
        Q0 + 1,
        P,
        Q - 1,
    ];
    let input = rq::Poly {
        poly: array::from_fn(|i| values[i % values.len()]),
    };
    let crt = rq::to_crt(&input);
    let canonical = input.poly.map(|x| x.rem_euclid(Q));
    assert_eq!(rq::from_crt(&crt).poly, canonical);

    let rounded = rq::crt_round(&crt);
    assert_eq!(rounded.poly, canonical.map(|x| x / Q0));
    let remainder = rq::crt_sub(&crt, &rq::lift_rounding(&rounded));
    assert_eq!(rq::from_crt(&remainder).poly, canonical.map(|x| x % Q0));
}

#[test]
fn crt_ntt_product_matches_coefficient_product() {
    let a = rq::Poly {
        poly: array::from_fn(|i| 7_919 * (i as i64 - 15)),
    };
    let b = rq::Poly {
        poly: array::from_fn(|i| 43_211 * ((i * i % 19) as i64 - 9)),
    };
    let expected = rq::mul(&a, &b).poly.map(|x| x.rem_euclid(Q));

    let mut a_crt = rq::to_crt(&a);
    let mut b_crt = rq::to_crt(&b);
    let direct = rq::crt_mul(&a_crt, &b_crt);
    rq::rp_ntt(&mut a_crt.poly_p);
    rq::rp_ntt(&mut b_crt.poly_p);
    let mut product = rq::crt_mul_ntt(&a_crt, &b_crt);
    rq::rp_intt(&mut product.poly_p);
    assert_eq!(product, direct);
    assert_eq!(rq::from_crt(&product).poly, expected);
}

#[test]
fn crt_dot_matches_schoolbook_at_full_rank() {
    let a = rq::Poly {
        poly: array::from_fn(|i| Q - 1 - i as i64 * P),
    };
    let b = rq::Poly {
        poly: array::from_fn(|i| Q - 1 - i as i64 * Q0),
    };

    // Direct convolution in i128 gives an independent check of Karatsuba,
    // the negacyclic fold, and delayed reduction across 40 products.
    let mut coeffs = [0i128; 64];
    for (i, &x) in a.poly.iter().enumerate() {
        for (j, &y) in b.poly.iter().enumerate() {
            coeffs[i + j] += i128::from(x) * i128::from(y);
        }
    }
    let expected = rq::Poly {
        poly: array::from_fn(|i| {
            (40 * (coeffs[i] - coeffs[i + 32])).rem_euclid(i128::from(Q)) as i64
        }),
    };
    let product = rq::crt_dot(&[rq::to_crt(&a); 40], &[rq::to_crt(&b); 40]);
    assert_eq!(product, rq::to_crt(&expected));
}

#[test]
fn empty_inner_product_is_zero() {
    for dot in [rq::crt_dot, rq::crt_dot_ntt] {
        assert_eq!(dot(&[], &[]), rq::Crt::default());
    }
}

#[test]
#[should_panic(expected = "inner product dimensions must match")]
fn inner_product_rejects_unequal_lengths() {
    rq::crt_dot(&[rq::Crt::default()], &[]);
}
