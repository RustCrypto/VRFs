use super::{QHAT, rqhat};

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[expect(non_snake_case, reason = "tN names the proof component in the reference vectors")]
pub struct Proof<'a> {
    pub tN: &'a mut [rqhat::Poly; 2],
    pub alpha: &'a [rqhat::Poly; 6],
    pub v: &'a mut rqhat::Poly,
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub struct ProverInput<'a> {
    pub m: &'a [i64; 192],
    pub m_alpha1: usize,
    pub m_alpha2: usize,
    pub b: &'a [[rqhat::Poly; 22]; 9],
    pub r_ntt: &'a [rqhat::Poly; 22],
    pub y_ntt: &'a [rqhat::Poly; 22],
    pub b_y: &'a [rqhat::Poly; 6],
}
#[derive(Copy, Clone)]
#[expect(non_snake_case, reason = "tN names the proof component in the reference vectors")]
pub struct VerifierInput<'a> {
    pub t: &'a [rqhat::Poly; 6],
    pub tN: &'a [rqhat::Poly; 2],
    pub alpha: &'a [rqhat::Poly; 6],
    pub m_alpha1: usize,
    pub m_alpha2: usize,
    pub c_ntt: &'a rqhat::Poly,
    pub z_ntt: &'a [rqhat::Poly; 22],
    pub b: &'a [[rqhat::Poly; 22]; 9],
    pub b_z: &'a [rqhat::Poly; 6],
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub fn prove(out: Proof<'_>, input: ProverInput<'_>) {
    assert!(input.m_alpha1 <= input.m_alpha2 && input.m_alpha2 <= out.alpha.len());
    let mut alpha_b_y: [rqhat::Poly; 6] = [rqhat::Poly { poly: [0; 128] }; 6];
    let mut alpha_b_y_2: [rqhat::Poly; 6] = [rqhat::Poly { poly: [0; 128] }; 6];
    out.tN[0] = rqhat::inner_product_nomodqhat_b(&input.b[7], input.r_ntt, 7);
    for i in input.m_alpha1..input.m_alpha2 {
        alpha_b_y[i] = rqhat::mul(&out.alpha[i - input.m_alpha1], &input.b_y[i]);
        alpha_b_y_2[i] = rqhat::mul(&alpha_b_y[i], &input.b_y[i]);
        for j in 0usize..32 {
            let x: i64 = 3 as i64
                * input.m[32 * i + j];
            for k in 0usize..4 {
                let ref mut fresh0 = out.tN[0]
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_add(k) as usize];
                *fresh0 = (*fresh0 as u64)
                    .wrapping_add(
                        (3 as u64)
                            .wrapping_mul(QHAT)
                            .wrapping_sub(
                                (x
                                    * alpha_b_y_2[i as usize]
                                        .poly[j
                                        .wrapping_mul(
                                            (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)
                                                as usize,
                                        )
                                        .wrapping_add(k) as usize]) as u64,
                            ),
                    ) as i64;
            }
        }
    }
    let buf = rqhat::inner_product_nomodqhat_b(&input.b[8], input.y_ntt, 8);
    out.tN[0] = rqhat::add(&out.tN[0], &buf);
    out.tN[1] = rqhat::inner_product_nomodqhat_b(&input.b[8], input.r_ntt, 8);
    for i in input.m_alpha1..input.m_alpha2 {
        for j in 0usize..32 {
            let x_0: i64 = 3 as i64
                * input.m[32 * i + j]
                * input.m[32 * i + j]
                - 1 as i64;
            for k in 0usize..4 {
                let ref mut fresh1 = out.tN[1]
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_add(k) as usize];
                *fresh1 = (*fresh1 as u64)
                    .wrapping_add(
                        QHAT
                            .wrapping_add(
                                (x_0
                                    * alpha_b_y[i as usize]
                                        .poly[j
                                        .wrapping_mul(
                                            (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)
                                                as usize,
                                        )
                                        .wrapping_add(k) as usize]) as u64,
                            ),
                    ) as i64;
            }
        }
    }
    rqhat::reduce(&mut out.tN[1]);
    *out.v = rqhat::inner_product_nomodqhat_b(&input.b[7], input.y_ntt, 7);
    for i in input.m_alpha1..input.m_alpha2 {
        let buf = rqhat::mul(&alpha_b_y_2[i], &input.b_y[i]);
        rqhat::add_assign_nomodqhat(out.v, &buf);
    }
    rqhat::reduce(out.v);
}
pub fn open(input: &VerifierInput<'_>) -> rqhat::Poly {
    let f = rqhat::inner_product_nomodqhat_b(&input.b[8], input.z_ntt, 8);
    let buf = rqhat::mul(input.c_ntt, &input.tN[1]);
    let f = rqhat::sub(&f, &buf);
    let mut f_sum = rqhat::mul(input.c_ntt, &f);
    for i in input.m_alpha1..input.m_alpha2 {
        let buf = rqhat::mul(input.c_ntt, &input.t[i]);
        let f = rqhat::sub(&input.b_z[i], &buf);
        let fc = rqhat::add(&f, input.c_ntt);
        let buf = rqhat::mul(&f, &fc);
        let fc = rqhat::sub(&f, input.c_ntt);
        let buf = rqhat::mul(&buf, &fc);
        let buf = rqhat::mul(&input.alpha[i - input.m_alpha1], &buf);
        rqhat::add_assign_nomodqhat(&mut f_sum, &buf);
    }
    let f = rqhat::inner_product_nomodqhat_b(&input.b[7], input.z_ntt, 7);
    let buf = rqhat::mul(input.c_ntt, &input.tN[0]);
    for i in 0usize..128 {
        f_sum.poly[i as usize] = rqhat::reduce_coeff(
            ((f_sum.poly[i as usize] + f.poly[i as usize]) as u64)
                .wrapping_add(QHAT)
                .wrapping_sub(buf.poly[i as usize] as u64),
        ) as i64;
    }
    f_sum
}
