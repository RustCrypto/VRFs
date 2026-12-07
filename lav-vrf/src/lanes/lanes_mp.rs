use super::LANES_QHAT;

pub use super::lanes_rqhat::LanesRqhat;
use super::lanes_rqhat::{
    lanes_rqhat_add, lanes_rqhat_add_assign_nomodqhat, lanes_rqhat_inner_product_nomodqhat_b,
    lanes_rqhat_mul, lanes_rqhat_sub,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use super::{lanes_rqhat::lanes_rqhat_modqhat, lanes_sampler::lanes_sampler_rqhat_1d};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use crate::prg::aes256ctr::Aes256Ctr;

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[expect(non_snake_case, reason = "tN names the proof component in the reference vectors")]
pub struct LanesMpProof<'a> {
    pub tN: &'a mut [LanesRqhat; 2],
    pub alpha: &'a mut [LanesRqhat; 6],
    pub v: &'a mut LanesRqhat,
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub struct LanesMpProverInput<'a> {
    pub m: &'a [i64; 192],
    pub m_alpha1: usize,
    pub m_alpha2: usize,
    pub b: &'a [[LanesRqhat; 22]; 9],
    pub r_ntt: &'a [LanesRqhat; 22],
    pub ctx: &'a mut Aes256Ctr,
    pub y_ntt: &'a [LanesRqhat; 22],
    pub b_y: &'a [LanesRqhat; 6],
}
#[derive(Copy, Clone)]
#[expect(non_snake_case, reason = "tN names the proof component in the reference vectors")]
pub struct LanesMpVerifierInput<'a> {
    pub t: &'a [LanesRqhat; 6],
    pub tN: &'a [LanesRqhat; 2],
    pub alpha: &'a [LanesRqhat; 6],
    pub v: &'a LanesRqhat,
    pub m_alpha1: usize,
    pub m_alpha2: usize,
    pub c_ntt: &'a LanesRqhat,
    pub z_ntt: &'a [LanesRqhat; 22],
    pub b: &'a [[LanesRqhat; 22]; 9],
    pub b_z: &'a [LanesRqhat; 6],
}
#[inline]
fn check_rqhat_equal(a: &LanesRqhat, b: &LanesRqhat) -> i32 {
    i32::from(a.poly == b.poly)
}
#[inline]
fn lanes_plantard(
    a: u64,
    b: u64,
    r: u64,
    q: u64,
) -> u64 {
    let c: u64 = a.wrapping_mul(b).wrapping_mul(r);
    return (c >> 32 as ::core::ffi::c_int).wrapping_add(1 as u64).wrapping_mul(q)
        >> 32 as ::core::ffi::c_int;
}
#[inline]
fn lanes_plantard_const(
    a: u64,
    b: u64,
    q: u64,
) -> u64 {
    return lanes_plantard(a, b, 1 as u64, q);
}
#[inline]
fn lanes_modqhat_plantard_const(a: u64, b: u64) -> u64 {
    return lanes_plantard_const(a, b, LANES_QHAT);
}
#[inline]
fn lanes_modqhat(a: u64) -> u64 {
    return lanes_modqhat_plantard_const(a, 274861388769 as u64);
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub fn lanes_mp_prove(out: LanesMpProof<'_>, input: LanesMpProverInput<'_>) {
    assert!(input.m_alpha1 <= input.m_alpha2 && input.m_alpha2 <= out.alpha.len());
    let mut alpha_b_y: [LanesRqhat; 6] = [LanesRqhat { poly: [0; 128] }; 6];
    let mut alpha_b_y_2: [LanesRqhat; 6] = [LanesRqhat { poly: [0; 128] }; 6];
    lanes_sampler_rqhat_1d(&mut out.alpha[..input.m_alpha2 - input.m_alpha1], input.ctx);
    out.tN[0] = lanes_rqhat_inner_product_nomodqhat_b(&input.b[7], input.r_ntt, 7);
    for i in input.m_alpha1..input.m_alpha2 {
        alpha_b_y[i] = lanes_rqhat_mul(&out.alpha[i - input.m_alpha1], &input.b_y[i]);
        alpha_b_y_2[i] = lanes_rqhat_mul(&alpha_b_y[i], &input.b_y[i]);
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
                            .wrapping_mul(LANES_QHAT)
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
    let buf = lanes_rqhat_inner_product_nomodqhat_b(&input.b[8], input.y_ntt, 8);
    out.tN[0] = lanes_rqhat_add(&out.tN[0], &buf);
    out.tN[1] = lanes_rqhat_inner_product_nomodqhat_b(&input.b[8], input.r_ntt, 8);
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
                        LANES_QHAT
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
    lanes_rqhat_modqhat(&mut out.tN[1]);
    *out.v = lanes_rqhat_inner_product_nomodqhat_b(&input.b[7], input.y_ntt, 7);
    for i in input.m_alpha1..input.m_alpha2 {
        let buf = lanes_rqhat_mul(&alpha_b_y_2[i], &input.b_y[i]);
        lanes_rqhat_add_assign_nomodqhat(out.v, &buf);
    }
    lanes_rqhat_modqhat(out.v);
}
pub fn lanes_mp_ver(input: &LanesMpVerifierInput<'_>) -> ::core::ffi::c_int {
    if input.m_alpha1 > input.m_alpha2 || input.m_alpha2 > input.alpha.len() {
        return 0;
    }
    let f = lanes_rqhat_inner_product_nomodqhat_b(&input.b[8], input.z_ntt, 8);
    let buf = lanes_rqhat_mul(input.c_ntt, &input.tN[1]);
    let f = lanes_rqhat_sub(&f, &buf);
    let mut f_sum = lanes_rqhat_mul(input.c_ntt, &f);
    for i in input.m_alpha1..input.m_alpha2 {
        let buf = lanes_rqhat_mul(input.c_ntt, &input.t[i]);
        let f = lanes_rqhat_sub(&input.b_z[i], &buf);
        let fc = lanes_rqhat_add(&f, input.c_ntt);
        let buf = lanes_rqhat_mul(&f, &fc);
        let fc = lanes_rqhat_sub(&f, input.c_ntt);
        let buf = lanes_rqhat_mul(&buf, &fc);
        let buf = lanes_rqhat_mul(&input.alpha[i - input.m_alpha1], &buf);
        lanes_rqhat_add_assign_nomodqhat(&mut f_sum, &buf);
    }
    let f = lanes_rqhat_inner_product_nomodqhat_b(&input.b[7], input.z_ntt, 7);
    let buf = lanes_rqhat_mul(input.c_ntt, &input.tN[0]);
    for i in 0usize..128 {
        f_sum.poly[i as usize] = lanes_modqhat(
            ((f_sum.poly[i as usize] + f.poly[i as usize]) as u64)
                .wrapping_add(LANES_QHAT)
                .wrapping_sub(buf.poly[i as usize] as u64),
        ) as i64;
    }
    if check_rqhat_equal(&f_sum, input.v) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
