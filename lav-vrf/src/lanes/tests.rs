use crate::lanes::{self, rqhat};

#[test]
fn rqhat_square_wraps_modulo_x128_plus_one() {
    let mut a = rqhat::Poly::default();
    a.poly[0] = 1;
    a.poly[127] = 1;
    rqhat::ntt(&mut a);
    let mut square = rqhat::mul(&a, &a);
    rqhat::intt(&mut square);

    // (1 + x^127)^2 = 1 - x^126 + 2x^127 in the quotient ring.
    let mut expected = [0; 128];
    expected[0] = 1;
    expected[126] = 67_112_897 - 1;
    expected[127] = 2;
    assert_eq!(square.poly, expected);
}

#[test]
fn rqhat_product_matches_negacyclic_convolution() {
    const Q: i64 = lanes::QHAT as i64;
    let a: [i64; 128] = core::array::from_fn(|i| (i % 11) as i64 - 5);
    let b: [i64; 128] = core::array::from_fn(|i| (i * i % 31) as i64 - 15);
    let mut expected = [0i64; 128];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            let degree = i + j;
            if degree < 128 {
                expected[degree] += x * y;
            } else {
                expected[degree - 128] -= x * y;
            }
        }
    }

    let to_ntt = |coeffs: [i64; 128]| {
        let mut p = rqhat::Poly {
            poly: coeffs.map(|x| x.rem_euclid(Q)),
        };
        rqhat::ntt(&mut p);
        p
    };
    let mut product = rqhat::mul(&to_ntt(a), &to_ntt(b));
    rqhat::intt(&mut product);
    assert_eq!(product.poly, expected.map(|x| x.rem_euclid(Q)));
}

#[test]
fn verifier_rejects_inconsistent_dimensions() {
    const ZERO: rqhat::Poly = rqhat::Poly { poly: [0; 128] };
    let pp = &lanes::PublicParams {
        B0: Box::new([[ZERO; 22]; 7]),
        b: Box::new([[ZERO; 22]; 9]),
    };
    let proof = lanes::Proof {
        gamma: vec![0],
        ..Default::default()
    };
    let commitment = lanes::PublicCommitment::default();
    let rows = [[0; 192]];
    let verify = |u: &[i64], start, end| {
        lanes::verify(
            pp,
            &lanes::Ulp { A: &rows, u },
            &commitment,
            &proof,
            start,
            end,
            &lanes::InnerTranscript::Reference,
        )
    };
    assert_eq!(verify(&[], 0, 0), 0);
    assert_eq!(verify(&[0, 0], 0, 0), 0);
    assert_eq!(verify(&[0], 1, 0), 0);
    assert_eq!(verify(&[0], 0, 7), 0);
}
