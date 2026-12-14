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
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
fn constant_term_is_the_weighted_residual() {
    // With c = X and m = 2*X^31, the relation u + c*m = f
    // has residual -3 - 2 - 1 = -6 in the first slot, since X^32 = -1.
    let mut c = lanes::plus::rq::Poly::default();
    c.poly[1] = 1;
    let mut f = lanes::plus::rq::Poly::default();
    f.poly[0] = 1;
    let relation = lanes::Relation { c: &c, f: &f };
    let mut witness = [0; 192];
    witness[0] = -3;
    witness[63] = 2;

    // The last digit has weight 17, so m - G*d ends in 2 - 17 = -15.
    // The two nonzero challenge weights give -6 + 3*(-15) = -51.
    witness[191] = 1;
    let mut gamma = [0; 64];
    gamma[0] = rqhat::SCALE;
    gamma[63] = rqhat::convert(3) as i64;

    // A mask with zero constant coefficient preserves the residual.
    let mut g = rqhat::Poly::default();
    g.poly[4] = 7;
    rqhat::ntt(&mut g);
    let mut h = relation.combine(&gamma).mask(g, &witness);
    rqhat::intt(&mut h);
    assert_eq!(h.poly[0], lanes::QHAT as i64 - 51);
}

#[test]
fn cubic_constrains_only_the_four_digit_blocks() {
    let pp = lanes::PublicParams::generate(&mut crate::prg::Aes256Ctr::new(&[0; 32], 0));
    let proof = lanes::Proof::default();
    let z = [rqhat::Poly::default(); 22];
    let bz = pp.apply_b(&z);

    // Isolate the cubic with c = alpha = 1, z = 0, and zero auxiliary
    // commitments. Changing one slot to s then contributes -(s^3 - s).
    let one = pp.b0[0][0];
    let alpha = [one; 4];
    let mut commitment = lanes::PublicCommitment::default();
    for i in 0..6 {
        for s in [-1, 0, 1, 2] {
            commitment.t[i].poly[0] = rqhat::convert(rqhat::canonical(s)) as i64;
            let v = lanes::membership::open(&proof, &pp, &commitment, &one, &z, &bz, &alpha);
            let expected = if i < 2 { 0 } else { s - s * s * s };
            assert_eq!(v.poly[0], rqhat::convert(rqhat::canonical(expected)) as i64);
        }
        commitment.t[i] = rqhat::Poly::default();
    }
}
