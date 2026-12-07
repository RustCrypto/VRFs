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
fn crt_ntt_product_matches_coefficient_product() {
    const Q: i64 = (super::Q0 * rq::P) as i64;
    let a = rq::Poly {
        poly: core::array::from_fn(|i| 7_919 * (i as i64 - 15)),
    };
    let b = rq::Poly {
        poly: core::array::from_fn(|i| 43_211 * ((i * i % 19) as i64 - 9)),
    };
    let expected = rq::mul(&a, &b).poly.map(|x| x.rem_euclid(Q));

    let mut a_crt = rq::Crt::default();
    let mut b_crt = rq::Crt::default();
    rq::to_crt(&mut a_crt, &a);
    rq::to_crt(&mut b_crt, &b);
    let mut direct = rq::Crt::default();
    rq::crt_mul(&mut direct, &a_crt, &b_crt);

    rq::rp_ntt(&mut a_crt.poly_p);
    rq::rp_ntt(&mut b_crt.poly_p);
    let mut product = rq::Crt::default();
    rq::crt_mul_ntt(&mut product, &a_crt, &b_crt);
    rq::rp_intt(&mut product.poly_p);
    assert_eq!(product.poly_p, direct.poly_p);

    let mut lifted = rq::Poly::default();
    rq::from_crt(&mut lifted, &product);
    assert_eq!(lifted.poly, expected);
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
