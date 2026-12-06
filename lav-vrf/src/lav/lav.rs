use super::lav_sampler::{lav_sampler_g_crt, lav_sampler_rq_crt_1d, lav_sampler_ternary_1d};
use crate::{
    lanes_plus::lanes_plus_rq::{
        lanes_plus_crt_to_rounding, lanes_plus_crt_to_rq, lanes_plus_rounding_mulq0_to_crt,
        lanes_plus_rq_crt_inner_product_nomodq_ntt, lanes_plus_rq_crt_inner_product_ntt,
        lanes_plus_rq_crt_mul_ntt, lanes_plus_rq_crt_sub, lanes_plus_rq_to_crt, rp_intt, rp_ntt,
    },
    rounding::{r_gen, r_ver},
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use crate::{lanes_plus::lanes_plus_rq::lanes_plus_rq_crt_inner_product_nomodq, rounding::r_prove};

pub use crate::{
    lanes::lanes::{LANES_COM_PUB, LANES_PP, LANES_PROOF, LANES_Rqhat, LANES_Rqhat_16},
    lanes_plus::{
        lanes_plus::{LANES_PLUS_COM_PUB, LANES_PLUS_PP, LANES_PLUS_PROOF, LANES_PLUS_RHO},
        lanes_plus_rq::{LANES_PLUS_Rq, LANES_PLUS_Rq_CRT},
    },
    prg::aes256ctr::Aes256Ctr as aes256ctr_ctx,
    rounding::{R_PP, R_PROOF, R_ULP},
};

pub type size_t = usize;
pub type int16_t = i16;
pub type uint16_t = u16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint64_t = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LAV_PP {
    pub pp_prime: R_PP,
    pub A_crt: [[LANES_PLUS_Rq_CRT; 40]; 48],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LAV_SK {
    pub s: [LANES_PLUS_Rq; 40],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LAV_PK {
    pub t: [LANES_PLUS_Rq; 48],
}
/// A LaV output and its proof. The proof owns its coefficient buffers.
#[derive(Clone, Default)]
pub struct LAV_VRF {
    pub v: LANES_PLUS_Rq,
    pub sigma: R_PROOF,
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn ct_lt(x: uint64_t, y: uint64_t) -> uint64_t {
    return x.wrapping_sub(y);
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn norm_check(
    mut z: *const LANES_PLUS_Rq,
    len: size_t,
    bound: uint64_t,
) -> uint64_t {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut ret: uint64_t = 0 as uint64_t;
    i = 0 as size_t;
    while i < len {
        j = 0 as size_t;
        while j < 32 as size_t {
            ret
                |= ct_lt(bound, (*z.offset(i as isize)).poly[j as usize] as uint64_t)
                    | ct_lt(
                        (*z.offset(i as isize)).poly[j as usize] as uint64_t,
                        bound.wrapping_neg(),
                    );
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return ret;
}
static mut lav_k: size_t = 26 as size_t;
pub unsafe fn lav_paramgen(mut pp: *mut LAV_PP, mut ctx: *mut aes256ctr_ctx) {
    let mut i: size_t = 0;
    r_gen(&raw mut (*pp).pp_prime, ctx);
    i = 0 as size_t;
    while i < 48 as size_t {
        lav_sampler_rq_crt_1d(
            &raw mut *(&raw mut (*pp).A_crt as *mut [LANES_PLUS_Rq_CRT; 40])
                .offset(i as isize) as *mut LANES_PLUS_Rq_CRT,
            40 as size_t,
            ctx,
        );
        i = i.wrapping_add(1);
    }
}
pub unsafe fn lav_keygen(
    mut pk: *mut LAV_PK,
    mut sk: *mut LAV_SK,
    mut pp: *const LAV_PP,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut s_crt_ntt: [LANES_PLUS_Rq_CRT; 40] = [LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    }; 40];
    let mut As_crt_ntt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    lav_sampler_ternary_1d(&raw mut (*sk).s as *mut LANES_PLUS_Rq, 40 as size_t, ctx);
    i = 0 as size_t;
    while i < 40 as size_t {
        lanes_plus_rq_to_crt(
            (&raw mut s_crt_ntt as *mut LANES_PLUS_Rq_CRT).offset(i as isize),
            (&raw mut (*sk).s as *mut LANES_PLUS_Rq).offset(i as isize),
        );
        rp_ntt(
            &raw mut (*(&raw mut s_crt_ntt as *mut LANES_PLUS_Rq_CRT).offset(i as isize))
                .poly_p as *mut int64_t,
        );
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 48 as size_t {
        lanes_plus_rq_crt_inner_product_ntt(
            &raw mut As_crt_ntt,
            &raw const *(&raw const (*pp).A_crt as *const [LANES_PLUS_Rq_CRT; 40])
                .offset(i as isize) as *const LANES_PLUS_Rq_CRT,
            &raw mut s_crt_ntt as *mut LANES_PLUS_Rq_CRT,
            40 as size_t,
        );
        rp_intt(&raw mut As_crt_ntt.poly_p as *mut int64_t);
        lanes_plus_crt_to_rounding(
            (&raw mut (*pk).t as *mut LANES_PLUS_Rq).offset(i as isize),
            &raw mut As_crt_ntt,
        );
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe fn power2round(
    mut a0: *mut int64_t,
    a: int64_t,
    D: size_t,
) -> int64_t {
    let mut a1: int64_t = 0;
    a1 = a + ((1 as ::core::ffi::c_int) << D.wrapping_sub(1 as size_t)) as int64_t
        - 1 as int64_t >> D;
    *a0 = a - (a1 << D);
    return a1;
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn eval_callback(
    out: &mut [u8],
    extra: *const ::core::ffi::c_void,
    y_crt: &[LANES_PLUS_Rq_CRT],
) {
    let A_crt = extra.cast::<[LANES_PLUS_Rq_CRT; 40]>();
    let mut Ay_crt_ntt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut w: LANES_PLUS_Rq = LANES_PLUS_Rq { poly: [0; 32] };
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut tmp: int64_t = 0;
    let mut y_crt_ntt: [LANES_PLUS_Rq_CRT; 40] = [LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    }; 40];
    i = 0 as size_t;
    while i < 40 as size_t {
        y_crt_ntt[i] = y_crt[i];
        rp_ntt(
            &raw mut (*(&raw mut y_crt_ntt as *mut LANES_PLUS_Rq_CRT).offset(i as isize))
                .poly_p as *mut int64_t,
        );
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 48 as size_t {
        lanes_plus_rq_crt_inner_product_ntt(
            &raw mut Ay_crt_ntt,
            A_crt.add(i).cast::<LANES_PLUS_Rq_CRT>(),
            &raw mut y_crt_ntt as *mut LANES_PLUS_Rq_CRT,
            40 as size_t,
        );
        rp_intt(&raw mut Ay_crt_ntt.poly_p as *mut int64_t);
        lanes_plus_crt_to_rq(&raw mut w, &raw mut Ay_crt_ntt);
        j = 0 as size_t;
        while j < 32 as size_t {
            let high = power2round(&raw mut tmp, w.poly[j], lav_k) as u16;
            let offset = 2 * (32 * i + j);
            out[offset..offset + 2].copy_from_slice(&high.to_le_bytes());
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe fn compute_w2(
    mut w2: *mut LANES_PLUS_Rq,
    mut A_crt: *const [LANES_PLUS_Rq_CRT; 40],
    mut z: *const LANES_PLUS_Rq,
    mut c: *const LANES_PLUS_Rq,
    mut q0t_crt_ntt: *const LANES_PLUS_Rq_CRT,
) {
    let mut z_crt_ntt: [LANES_PLUS_Rq_CRT; 40] = [LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    }; 40];
    let mut c_crt_ntt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut c_q0t_crt_ntt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut w2_crt_ntt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    i = 0 as size_t;
    while i < 40 as size_t {
        lanes_plus_rq_to_crt(
            (&raw mut z_crt_ntt as *mut LANES_PLUS_Rq_CRT).offset(i as isize),
            z.offset(i as isize),
        );
        rp_ntt(
            &raw mut (*(&raw mut z_crt_ntt as *mut LANES_PLUS_Rq_CRT).offset(i as isize))
                .poly_p as *mut int64_t,
        );
        i = i.wrapping_add(1);
    }
    lanes_plus_rq_to_crt(&raw mut c_crt_ntt, c);
    rp_ntt(&raw mut c_crt_ntt.poly_p as *mut int64_t);
    i = 0 as size_t;
    while i < 48 as size_t {
        lanes_plus_rq_crt_inner_product_nomodq_ntt(
            &raw mut w2_crt_ntt,
            &raw const *A_crt.offset(i as isize) as *const LANES_PLUS_Rq_CRT,
            &raw mut z_crt_ntt as *mut LANES_PLUS_Rq_CRT,
            40 as size_t,
        );
        lanes_plus_rq_crt_mul_ntt(
            &raw mut c_q0t_crt_ntt,
            &raw mut c_crt_ntt,
            q0t_crt_ntt.offset(i as isize),
        );
        lanes_plus_rq_crt_sub(
            &raw mut w2_crt_ntt,
            &raw mut w2_crt_ntt,
            &raw mut c_q0t_crt_ntt,
        );
        rp_intt(&raw mut w2_crt_ntt.poly_p as *mut int64_t);
        lanes_plus_crt_to_rq(w2.offset(i as isize), &raw mut w2_crt_ntt);
        i = i.wrapping_add(1);
    }
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
static mut w2_hat_bound: uint64_t = 33523200 as uint64_t;

/// Evaluates the VRF, replacing the value and proof in `out`.
///
/// # Safety
///
/// The CPU must support AVX2 and FMA. The parameter and key pointers must be
/// valid for reads and `ctx` must be valid for exclusive access. When `mlen`
/// is nonzero, `m` must be readable for `mlen` bytes.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub unsafe fn lav_eval(
    out: &mut LAV_VRF,
    mut pp: *const LAV_PP,
    mut pk: *const LAV_PK,
    mut sk: *const LAV_SK,
    mut m: *const ::core::ffi::c_uchar,
    mlen: size_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut b_crt: [LANES_PLUS_Rq_CRT; 40] = [LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    }; 40];
    let mut s_crt: [LANES_PLUS_Rq_CRT; 40] = [LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    }; 40];
    let mut bs_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut q0t_crt_ntt: [LANES_PLUS_Rq_CRT; 48] = [LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    }; 48];
    let mut w2_hat_2k: [LANES_PLUS_Rq; 48] = [LANES_PLUS_Rq { poly: [0; 32] }; 48];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    lav_sampler_g_crt(&raw mut b_crt as *mut LANES_PLUS_Rq_CRT, m, mlen);
    i = 0 as size_t;
    while i < 40 as size_t {
        lanes_plus_rq_to_crt(
            (&raw mut s_crt as *mut LANES_PLUS_Rq_CRT).offset(i as isize),
            (&raw const (*sk).s as *const LANES_PLUS_Rq).offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
    lanes_plus_rq_crt_inner_product_nomodq(
        &raw mut bs_crt,
        &raw mut b_crt as *mut LANES_PLUS_Rq_CRT,
        &raw mut s_crt as *mut LANES_PLUS_Rq_CRT,
        40 as size_t,
    );
    lanes_plus_crt_to_rounding(&raw mut out.v, &raw mut bs_crt);
    let mut ulp: R_ULP = R_ULP {
        B_crt: &raw mut b_crt as *mut LANES_PLUS_Rq_CRT,
        v: &raw mut out.v,
        dim: 40 as size_t,
    };
    let rho = LANES_PLUS_RHO {
        rho_len: (2 as ::core::ffi::c_int * 48 as ::core::ffi::c_int
            * 32 as ::core::ffi::c_int) as size_t,
        extra: &raw const (*pp).A_crt as *const [LANES_PLUS_Rq_CRT; 40]
            as *const ::core::ffi::c_void,
        callback: eval_callback,
    };
    i = 0 as size_t;
    while i < 48 as size_t {
        lanes_plus_rounding_mulq0_to_crt(
            (&raw mut q0t_crt_ntt as *mut LANES_PLUS_Rq_CRT).offset(i as isize),
            (&raw const (*pk).t as *const LANES_PLUS_Rq).offset(i as isize),
        );
        rp_ntt(
            &raw mut (*(&raw mut q0t_crt_ntt as *mut LANES_PLUS_Rq_CRT)
                .offset(i as isize))
                .poly_p as *mut int64_t,
        );
        i = i.wrapping_add(1);
    }
    loop {
        r_prove(
            &mut out.sigma,
            &raw const (*pp).pp_prime,
            &raw mut ulp,
            &raw const (*sk).s as *const LANES_PLUS_Rq,
            ctx,
            Some(&rho),
        );
        compute_w2(
            &raw mut w2_hat_2k as *mut LANES_PLUS_Rq,
            &raw const (*pp).A_crt as *const [LANES_PLUS_Rq_CRT; 40],
            out.sigma.pi.z.as_ptr(),
            &mut out.sigma.pi.c,
            &raw mut q0t_crt_ntt as *mut LANES_PLUS_Rq_CRT,
        );
        i = 0 as size_t;
        while i < 48 as size_t {
            j = 0 as size_t;
            while j < 32 as size_t {
                power2round(
                    (&raw mut (*(&raw mut w2_hat_2k as *mut LANES_PLUS_Rq)
                        .offset(i as isize))
                        .poly as *mut int64_t)
                        .offset(j as isize),
                    w2_hat_2k[i as usize].poly[j as usize],
                    lav_k,
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if !(norm_check(
            &raw mut w2_hat_2k as *mut LANES_PLUS_Rq,
            48 as size_t,
            w2_hat_bound,
        ) >> 63 as ::core::ffi::c_int != 0)
        {
            break;
        }
    };
}
unsafe fn ver_callback(
    out: &mut [u8],
    extra: *const ::core::ffi::c_void,
    _: &[LANES_PLUS_Rq_CRT],
) {
    let w2_prime = extra.cast::<LANES_PLUS_Rq>();
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut tmp: int64_t = 0;
    i = 0 as size_t;
    while i < 48 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            let high = power2round(&raw mut tmp, (*w2_prime.add(i)).poly[j], lav_k) as u16;
            let offset = 2 * (32 * i + j);
            out[offset..offset + 2].copy_from_slice(&high.to_le_bytes());
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
pub unsafe fn lav_verify(
    mut pp: *const LAV_PP,
    mut pk: *const LAV_PK,
    mut m: *const ::core::ffi::c_uchar,
    mlen: size_t,
    in_0: &LAV_VRF,
) -> ::core::ffi::c_int {
    let mut b_crt: [LANES_PLUS_Rq_CRT; 40] = [LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    }; 40];
    let mut q0t_crt_ntt: [LANES_PLUS_Rq_CRT; 48] = [LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    }; 48];
    let mut w2_prime: [LANES_PLUS_Rq; 48] = [LANES_PLUS_Rq { poly: [0; 32] }; 48];
    let mut i: size_t = 0;
    if in_0.sigma.pi.z.len() != b_crt.len() {
        return 0;
    }
    lav_sampler_g_crt(&raw mut b_crt as *mut LANES_PLUS_Rq_CRT, m, mlen);
    i = 0 as size_t;
    while i < 48 as size_t {
        lanes_plus_rounding_mulq0_to_crt(
            (&raw mut q0t_crt_ntt as *mut LANES_PLUS_Rq_CRT).offset(i as isize),
            (&raw const (*pk).t as *const LANES_PLUS_Rq).offset(i as isize),
        );
        rp_ntt(
            &raw mut (*(&raw mut q0t_crt_ntt as *mut LANES_PLUS_Rq_CRT)
                .offset(i as isize))
                .poly_p as *mut int64_t,
        );
        i = i.wrapping_add(1);
    }
    compute_w2(
        &raw mut w2_prime as *mut LANES_PLUS_Rq,
        &raw const (*pp).A_crt as *const [LANES_PLUS_Rq_CRT; 40],
        in_0.sigma.pi.z.as_ptr(),
        &raw const in_0.sigma.pi.c,
        &raw mut q0t_crt_ntt as *mut LANES_PLUS_Rq_CRT,
    );
    let mut ulp: R_ULP = R_ULP {
        B_crt: &raw mut b_crt as *mut LANES_PLUS_Rq_CRT,
        v: &raw const in_0.v,
        dim: 40 as size_t,
    };
    let rho = LANES_PLUS_RHO {
        rho_len: (2 as ::core::ffi::c_int * 48 as ::core::ffi::c_int
            * 32 as ::core::ffi::c_int) as size_t,
        extra: &raw mut w2_prime as *mut LANES_PLUS_Rq as *const ::core::ffi::c_void,
        callback: ver_callback,
    };
    return r_ver(
        &raw const (*pp).pp_prime,
        &raw mut ulp,
        &in_0.sigma,
        Some(&rho),
    );
}
