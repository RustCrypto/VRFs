//! Exercise the shared CRT arithmetic on every supported architecture.

use lav_vrf::lanes_plus::lanes_plus_rq::{
    LANES_PLUS_Rq, LANES_PLUS_Rq_CRT, lanes_plus_crt_to_rounding, lanes_plus_crt_to_rq,
    lanes_plus_rq_crt_inner_product_nomodq, lanes_plus_rq_crt_inner_product_nomodq_ntt,
    lanes_plus_rq_to_crt,
};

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
    let input = LANES_PLUS_Rq {
        poly: core::array::from_fn(|i| values[i % values.len()]),
    };
    let mut crt = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut lifted = LANES_PLUS_Rq { poly: [0; 32] };
    let mut rounded = LANES_PLUS_Rq { poly: [0; 32] };
    lanes_plus_rq_to_crt(&mut crt, &input);
    lanes_plus_crt_to_rq(&mut lifted, &crt);
    lanes_plus_crt_to_rounding(&mut rounded, &crt);

    let canonical = input.poly.map(|x| x.rem_euclid(Q));
    assert_eq!(lifted.poly, canonical);
    assert_eq!(rounded.poly, canonical.map(|x| x / Q0));
}

#[test]
fn empty_inner_product_is_zero() {
    for inner_product in [
        lanes_plus_rq_crt_inner_product_nomodq,
        lanes_plus_rq_crt_inner_product_nomodq_ntt,
    ] {
        let mut out = LANES_PLUS_Rq_CRT {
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
    let mut out = LANES_PLUS_Rq_CRT::default();
    lanes_plus_rq_crt_inner_product_nomodq(&mut out, &[LANES_PLUS_Rq_CRT::default()], &[]);
}
