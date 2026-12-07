//! Exercise the shared CRT arithmetic on every supported architecture.

use super::rq;

#[test]
fn crt_conversion_and_rounding() {
    const Q0: i64 = 61;
    const P: i64 = 2_281_701_377;
    const Q: i64 = Q0 * P;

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
        poly: core::array::from_fn(|i| values[i % values.len()]),
    };
    let mut crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut lifted = rq::Poly { poly: [0; 32] };
    let mut rounded = rq::Poly { poly: [0; 32] };
    rq::to_crt(&mut crt, &input);
    rq::from_crt(&mut lifted, &crt);
    rq::crt_to_rounding(&mut rounded, &crt);

    let canonical = input.poly.map(|x| x.rem_euclid(Q));
    assert_eq!(lifted.poly, canonical);
    assert_eq!(rounded.poly, canonical.map(|x| x / Q0));
}

#[test]
fn empty_inner_product_is_zero() {
    for inner_product in [
        rq::crt_inner_product_nomodq,
        rq::crt_inner_product_nomodq_ntt,
    ] {
        let mut out = rq::Crt {
            poly_q0: [1; 32],
            poly_p: [1; 32],
        };
        inner_product(&mut out, &[], &[]);
        assert_eq!(out.poly_q0, [0; 32]);
        assert_eq!(out.poly_p, [0; 32]);
    }
}

#[test]
#[should_panic(expected = "inner product dimensions must match")]
fn inner_product_rejects_unequal_lengths() {
    let mut out = rq::Crt::default();
    rq::crt_inner_product_nomodq(&mut out, &[rq::Crt::default()], &[]);
}
