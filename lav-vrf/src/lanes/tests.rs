use crate::lanes::{
    lanes::{LanesProof, LanesPublicCommitment, LanesPublicParams, LanesUlp, lanes_ver},
    lanes_rqhat::{LanesRqhat, lanes_rqhat_intt, lanes_rqhat_mul, lanes_rqhat_ntt},
};

#[test]
fn rqhat_square_wraps_modulo_x128_plus_one() {
    let mut a = LanesRqhat::default();
    a.poly[0] = 1;
    a.poly[127] = 1;
    lanes_rqhat_ntt(&mut a);
    let mut square = lanes_rqhat_mul(&a, &a);
    lanes_rqhat_intt(&mut square);

    // (1 + x^127)^2 = 1 - x^126 + 2x^127 in the quotient ring.
    let mut expected = [0; 128];
    expected[0] = 1;
    expected[126] = 67_112_897 - 1;
    expected[127] = 2;
    assert_eq!(square.poly, expected);
}

#[test]
fn verifier_rejects_inconsistent_dimensions() {
    const ZERO: LanesRqhat = LanesRqhat { poly: [0; 128] };
    let pp = &LanesPublicParams {
        B0: Box::new([[ZERO; 22]; 7]),
        b: Box::new([[ZERO; 22]; 9]),
    };
    let proof = LanesProof {
        gamma: vec![0],
        ..Default::default()
    };
    let commitment = LanesPublicCommitment::default();
    let rows = [[0; 192]];
    let verify = |u: &[i64], start, end| {
        lanes_ver(
            pp,
            |_| panic!("invalid dimensions reached the proof callback"),
            &LanesUlp { A: &rows, u },
            &commitment,
            &proof,
            start,
            end,
        )
    };
    assert_eq!(verify(&[], 0, 0), 0);
    assert_eq!(verify(&[0, 0], 0, 0), 0);
    assert_eq!(verify(&[0], 1, 0), 0);
    assert_eq!(verify(&[0], 0, 7), 0);
}
