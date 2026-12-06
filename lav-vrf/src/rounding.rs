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
        LANES_PLUS_Q0,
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

pub fn r_gen(pp: &mut R_PP, ctx: &mut aes256ctr_ctx) {
    lanes_plus_gen(pp, ctx);
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
const Q0_DECOMP: &[[i8; 4]; LANES_PLUS_Q0 as usize] = &[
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
const GADGET: [i64; 4] = [1, 3, 9, 17];

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn decompose_q0(coeff: i64) -> [i64; 4] {
    use ctutils::CtLookup;

    // The coefficient depends on the secret key. Scan every row and return zeros on a miss.
    Q0_DECOMP.ct_lookup(coeff).unwrap_or_default().map(i64::from)
}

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
    for i in 0..32 {
        g1[i].fill(0);
        g1[i][i] = 1;
        g2[i].fill(0);
        g2[i][4 * i..4 * i + 4].copy_from_slice(&GADGET);
    }
}
/// Requires AVX2, FMA, and SSE4.1.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2,fma,sse4.1")]
pub fn r_prove(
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
    let mut G: [[int64_t; 128]; 32] = [[0; 128]; 32];
    let mut neg_I_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut I_d: [[int64_t; 32]; 32] = [[0; 32]; 32];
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
    let mut b = [0; 128];
    for (coeff, digits) in e.poly.iter_mut().zip(b.chunks_exact_mut(4)) {
        digits.copy_from_slice(&decompose_q0(*coeff));
        *coeff = coeff.wrapping_sub((LANES_PLUS_Q0 / 2) as i64);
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
        &mut out.pi, pp, lanes_mp_prove, &lanes_plus_ulp, &out.t, &lanes_plus_com_sec,
        ctx, rho,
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
    lanes_plus_ver(pp, lanes_mp_ver, &lanes_plus_ulp, &in_0.t, &in_0.pi, rho)
}

#[cfg(all(test, any(target_arch = "x86", target_arch = "x86_64")))]
mod tests {
    use super::{Q0_DECOMP, decompose_q0};

    #[test]
    fn q0_decomposition_matches_reference_scan() {
        for (i, row) in Q0_DECOMP.iter().enumerate() {
            assert_eq!(decompose_q0(i as i64), row.map(i64::from));
        }
        for coeff in [i64::MIN, -1, Q0_DECOMP.len() as i64, 1 << 32, i64::MAX] {
            assert_eq!(decompose_q0(coeff), [0; 4]);
        }
    }
}
