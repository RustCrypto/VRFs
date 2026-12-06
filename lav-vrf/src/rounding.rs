use crate::{
    lanes::lanes_mp::lanes_mp_ver,
    lanes_plus::{
        lanes_plus::{lanes_plus_gen, lanes_plus_ver},
        lanes_plus_rq::lanes_plus_rounding_mulq0_to_crt,
    },
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use crate::{
    lanes::lanes_mp::lanes_mp_prove,
    lanes_plus::{
        lanes_plus::{lanes_plus_com, lanes_plus_prove},
        lanes_plus_rq::{
            lanes_plus_crt_to_rq, lanes_plus_rq_crt_inner_product_nomodq,
            lanes_plus_rq_crt_sub_assign_nomodq, lanes_plus_rq_to_crt,
        },
    },
};

pub use crate::{
    lanes::lanes::{LANES_COM_PUB, LANES_COM_SEC, LANES_PP, LANES_PROOF, LANES_Rqhat, LANES_Rqhat_16},
    lanes_plus::{
        lanes_plus::{
            LANES_PLUS_COM_PUB, LANES_PLUS_COM_SEC, LANES_PLUS_PP, LANES_PLUS_PROOF, LANES_PLUS_RHO,
            LANES_PLUS_ULP,
        },
        lanes_plus_rq::{LANES_PLUS_Rq, LANES_PLUS_Rq_CRT},
    },
    prg::aes256ctr::Aes256Ctr as aes256ctr_ctx,
};

pub type size_t = usize;
pub type int8_t = i8;
pub type int16_t = i16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint64_t = u64;
pub type R_PP = LANES_PLUS_PP;
#[derive(Copy, Clone)]
pub struct R_ULP<'a> {
    pub B_crt: &'a [LANES_PLUS_Rq_CRT],
    pub v: &'a LANES_PLUS_Rq,
}
#[derive(Clone, Default)]
pub struct R_PROOF {
    pub t: LANES_PLUS_COM_PUB,
    pub pi: LANES_PLUS_PROOF,
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn ct_neq(x: uint64_t, y: uint64_t) -> uint64_t {
    return x.wrapping_sub(y) | y.wrapping_sub(x);
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
static mut lanes_plus_q0: uint64_t = 61 as uint64_t;
pub fn r_gen(pp: &mut R_PP, ctx: &mut aes256ctr_ctx) {
    lanes_plus_gen(pp, ctx);
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
static mut q0_decomp: [[int8_t; 4]; 61] = [
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        -(1 as ::core::ffi::c_int) as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        0 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
    [
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
        1 as ::core::ffi::c_int as int8_t,
    ],
];
static g: [int8_t; 4] = [
    1 as ::core::ffi::c_int as int8_t,
    3 as ::core::ffi::c_int as int8_t,
    9 as ::core::ffi::c_int as int8_t,
    17 as ::core::ffi::c_int as int8_t,
];
fn set_lanes_plus_ulp(
    b_crt: &mut LANES_PLUS_Rq_CRT,
    t_crt: &mut LANES_PLUS_Rq_CRT,
    g1: &mut [[i64; 32]; 32],
    g2: &mut [[i64; 128]; 32],
    v: &LANES_PLUS_Rq,
) {
    *b_crt = LANES_PLUS_Rq_CRT::default();
    b_crt.poly_q0[0] = 60;
    b_crt.poly_p[0] = 773_725_730;
    lanes_plus_rounding_mulq0_to_crt(t_crt, v);
    let gadget = g.map(i64::from);
    for i in 0..32 {
        g1[i].fill(0);
        g1[i][i] = 1;
        g2[i].fill(0);
        g2[i][4 * i..4 * i + 4].copy_from_slice(&gadget);
    }
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub unsafe fn r_prove(
    out: &mut R_PROOF,
    pp: &R_PP,
    ulp: &R_ULP<'_>,
    s: &[LANES_PLUS_Rq],
    ctx: &mut aes256ctr_ctx,
    rho: Option<&LANES_PLUS_RHO<'_>>,
) {
    let mut e: LANES_PLUS_Rq = LANES_PLUS_Rq { poly: [0; 32] };
    let mut e_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut q0_v_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut b: [int64_t; 128] = [0; 128];
    let mut G: [[int64_t; 128]; 32] = [[0; 128]; 32];
    let mut neg_I_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut I_d: [[int64_t; 32]; 32] = [[0; 32]; 32];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    assert_eq!(s.len(), ulp.B_crt.len());
    assert!(!s.is_empty());
    let mut s_crt = vec![LANES_PLUS_Rq_CRT::default(); s.len()];
    for (dst, src) in s_crt.iter_mut().zip(s) {
        lanes_plus_rq_to_crt(dst, src);
    }
    lanes_plus_rq_crt_inner_product_nomodq(&mut e_crt, ulp.B_crt, &s_crt);
    drop(s_crt);
    set_lanes_plus_ulp(&mut neg_I_crt, &mut q0_v_crt, &mut I_d, &mut G, ulp.v);
    lanes_plus_rq_crt_sub_assign_nomodq(&mut e_crt, &q0_v_crt);
    lanes_plus_crt_to_rq(&mut e, &e_crt);
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as size_t {
        b[i as usize] = 0 as int64_t;
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        k = 0 as size_t;
        while (k as uint64_t) < lanes_plus_q0 {
            j = 0 as size_t;
            while j < 4 as size_t {
                b[(4 as size_t).wrapping_mul(i).wrapping_add(j) as usize] = (b[(4
                    as size_t)
                    .wrapping_mul(i)
                    .wrapping_add(j) as usize] as uint64_t)
                    .wrapping_add(
                        (1 as uint64_t
                            ^ ct_neq(e.poly[i as usize] as uint64_t, k as uint64_t)
                                >> 63 as ::core::ffi::c_int)
                            .wrapping_neg()
                            & q0_decomp[k as usize][j as usize] as uint64_t,
                    ) as int64_t as int64_t;
                j = j.wrapping_add(1);
            }
            k = k.wrapping_add(1);
        }
        e.poly[i as usize] = (e.poly[i as usize] as uint64_t)
            .wrapping_sub(
                lanes_plus_q0.wrapping_sub(1 as uint64_t).wrapping_div(2 as uint64_t),
            ) as int64_t as int64_t;
        i = i.wrapping_add(1);
    }
    let mut lanes_plus_com_sec: LANES_PLUS_COM_SEC = LANES_PLUS_COM_SEC {
        lanes_com_sec: LANES_COM_SEC {
            r: [LANES_Rqhat_16 { poly: [0; 128] }; 22],
        },
        m: &e,
        r: s,
        v: &b,
        u: LANES_PLUS_Rq { poly: [0; 32] },
    };
    lanes_plus_com(&mut out.t, &mut lanes_plus_com_sec, pp, ctx);
    let lanes_plus_ulp = LANES_PLUS_ULP {
        A_crt: ulp.B_crt,
        B_crt: &neg_I_crt,
        t_crt: &q0_v_crt,
        G1: &I_d,
        G2: &G,
    };
    lanes_plus_prove(
        &mut out.pi,
        pp,
        lanes_mp_prove,
        &lanes_plus_ulp,
        &out.t,
        &lanes_plus_com_sec,
        ctx,
        rho,
    );
}
pub fn r_ver(
    pp: &R_PP,
    ulp: &R_ULP<'_>,
    in_0: &R_PROOF,
    rho: Option<&LANES_PLUS_RHO<'_>>,
) -> ::core::ffi::c_int {
    if ulp.B_crt.is_empty() {
        return 0;
    }
    let mut q0_v_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut G: [[int64_t; 128]; 32] = [[0; 128]; 32];
    let mut neg_I_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut I_d: [[int64_t; 32]; 32] = [[0; 32]; 32];
    set_lanes_plus_ulp(&mut neg_I_crt, &mut q0_v_crt, &mut I_d, &mut G, ulp.v);
    let lanes_plus_ulp = LANES_PLUS_ULP {
        A_crt: ulp.B_crt,
        B_crt: &neg_I_crt,
        t_crt: &q0_v_crt,
        G1: &I_d,
        G2: &G,
    };
    // SAFETY: the statement borrows its matrices, LANES+ checks the proof
    // dimensions, and lanes_mp_ver accepts the LANES verifier's input.
    unsafe { lanes_plus_ver(pp, lanes_mp_ver, &lanes_plus_ulp, &in_0.t, &in_0.pi, rho) }
}
