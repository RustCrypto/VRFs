//! Exercise the shared CRT arithmetic on every supported architecture.

use lav_vrf::lanes_plus::lanes_plus_rq::{
    LANES_PLUS_Rq, LANES_PLUS_Rq_CRT, lanes_plus_crt_to_rounding, lanes_plus_crt_to_rq,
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
    unsafe {
        lanes_plus_rq_to_crt(&mut crt, &input);
        lanes_plus_crt_to_rq(&mut lifted, &crt);
        lanes_plus_crt_to_rounding(&mut rounded, &crt);
    }

    let canonical = input.poly.map(|x| x.rem_euclid(Q));
    assert_eq!(lifted.poly, canonical);
    assert_eq!(rounded.poly, canonical.map(|x| x / Q0));
}
