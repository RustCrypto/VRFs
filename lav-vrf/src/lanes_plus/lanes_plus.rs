use super::lanes_plus_rq::{
    lanes_plus_r_add, lanes_plus_r_mul, lanes_plus_rq_crt_add_nomodq,
    lanes_plus_rq_crt_inner_product_nomodq, lanes_plus_rq_crt_mul, lanes_plus_rq_crt_sub,
    lanes_plus_rq_to_crt,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use super::lanes_plus_rq::lanes_plus_rq_crt_add;
use crate::lanes::lanes::{LANES_MP_VER, lanes_gen, lanes_ver};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use crate::{
    lanes::lanes::{LANES_MP_PROOF, LANES_MP_PROVE_IN, lanes_com, lanes_prove},
    prg::gaussian_avx::{
        gaussian_sampler_phieta, gaussian_sampler_phieta_m, rej_phieta, rej_phieta_m,
    },
};
use shake::{ExtendableOutput, Shake256};

pub use super::lanes_plus_rq::{LANES_PLUS_Rq, LANES_PLUS_Rq_CRT};
pub use crate::lanes::lanes::{
    LANES_COM_PUB, LANES_COM_SEC, LANES_PP, LANES_PROOF, LANES_Rqhat, LANES_Rqhat_16, LANES_ULP,
};
pub use crate::prg::aes256ctr::Aes256Ctr as aes256ctr_ctx;

pub type size_t = usize;
pub type int8_t = i8;
pub type uint8_t = u8;
pub type int16_t = i16;
pub type int32_t = i32;
pub type uint32_t = u32;
pub type int64_t = i64;
pub type uint64_t = u64;
pub type LANES_PLUS_PP = LANES_PP;
pub type LANES_PLUS_COM_PUB = LANES_COM_PUB;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PLUS_COM_SEC {
    pub lanes_com_sec: LANES_COM_SEC,
    pub m: *const LANES_PLUS_Rq,
    pub r: *const LANES_PLUS_Rq,
    pub v: *const int64_t,
    pub u: LANES_PLUS_Rq,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PLUS_ULP {
    pub A_crt: *const LANES_PLUS_Rq_CRT,
    pub B_crt: *const LANES_PLUS_Rq_CRT,
    pub t_crt: *const LANES_PLUS_Rq_CRT,
    pub G1: *const [int64_t; 32],
    pub G2: *const [int64_t; 128],
    pub dim_r: size_t,
}
#[derive(Clone, Default)]
pub struct LANES_PLUS_PROOF {
    pub lanes_proof: LANES_PROOF,
    pub c: LANES_PLUS_Rq,
    pub z: Vec<LANES_PLUS_Rq>,
    pub f: LANES_PLUS_Rq,
}
/// Optional callback to append `rho_len` bytes to the LANES+ transcript.
#[derive(Copy, Clone)]
pub struct LANES_PLUS_RHO {
    pub rho_len: size_t,
    pub extra: *const ::core::ffi::c_void,
    pub callback: unsafe fn(&mut [u8], *const ::core::ffi::c_void, &[LANES_PLUS_Rq_CRT]),
}
#[inline]
unsafe fn ct_lt(x: uint64_t, y: uint64_t) -> uint64_t {
    return x.wrapping_sub(y);
}
#[inline]
fn store_32(buf: &mut Vec<u8>, x: u32) {
    buf.extend_from_slice(&x.to_le_bytes());
}
#[inline]
fn store_40(buf: &mut Vec<u8>, x: u64) {
    buf.extend_from_slice(&x.to_le_bytes()[..5]);
}
static mut lanes_plus_q0: uint64_t = 61 as uint64_t;
#[inline]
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
pub unsafe fn lanes_plus_gen(
    mut pp: *mut LANES_PLUS_PP,
    mut ctx: *mut aes256ctr_ctx,
) {
    lanes_gen(pp as *mut LANES_PP, ctx);
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn build_lanes_m(
    mut s: *mut int64_t,
    mut u: *const LANES_PLUS_Rq,
    mut m: *const LANES_PLUS_Rq,
    mut v: *const int64_t,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        *s.offset(i as isize) = (*u).poly[i as usize];
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        *s.offset((32 as size_t).wrapping_add(i) as isize) = (*m).poly[i as usize];
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
        *s
            .offset(
                ((2 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t)
                    .wrapping_add(i) as isize,
            ) = *v.offset(i as isize);
        i = i.wrapping_add(1);
    }
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub unsafe fn lanes_plus_com(
    mut pub_0: *mut LANES_PLUS_COM_PUB,
    mut sec: *mut LANES_PLUS_COM_SEC,
    mut pp: *const LANES_PLUS_PP,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut s: [int64_t; 192] = [0; 192];
    let mut i: size_t = 0;
    gaussian_sampler_phieta_m(
        &raw mut (*sec).u.poly as *mut int64_t,
        32 as uint32_t,
        ctx,
    );
    build_lanes_m(&raw mut s as *mut int64_t, &raw mut (*sec).u, (*sec).m, (*sec).v);
    lanes_com(
        pub_0 as *mut LANES_COM_PUB,
        &raw mut (*sec).lanes_com_sec,
        pp as *const LANES_PP,
        &raw mut s as *mut int64_t,
        ctx,
    );
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn rej(
    mut z: *const LANES_PLUS_Rq,
    mut c: *const LANES_PLUS_Rq,
    len: size_t,
    sigma_6: uint64_t,
    mut ctx: *mut aes256ctr_ctx,
    rej_bernoulli: unsafe fn(int64_t, *mut aes256ctr_ctx) -> uint64_t,
) -> uint64_t {
    let mut ret: uint64_t = 0 as uint64_t;
    let mut x: uint64_t = 0 as uint64_t;
    let mut i: uint64_t = 0;
    let mut j: uint64_t = 0;
    i = 0 as uint64_t;
    while i < len as uint64_t {
        j = 0 as uint64_t;
        while j < 32 as uint64_t {
            x = x
                .wrapping_add(
                    ((*c.offset(i as isize)).poly[j as usize]
                        * (*c.offset(i as isize)).poly[j as usize]
                        - 2 as int64_t * (*z.offset(i as isize)).poly[j as usize]
                            * (*c.offset(i as isize)).poly[j as usize]) as uint64_t,
                );
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    ret = norm_check(z, len, sigma_6)
        | rej_bernoulli(x as int64_t, ctx);
    return ret >> 63 as ::core::ffi::c_int;
}
#[inline]
unsafe fn hash(
    mut c: *mut LANES_PLUS_Rq,
    mut pp: *const LANES_PLUS_PP,
    mut ulp: *const LANES_PLUS_ULP,
    mut com_pub: *const LANES_PLUS_COM_PUB,
    mut w_crt: *const LANES_PLUS_Rq_CRT,
    dim_r: size_t,
    rho: Option<&LANES_PLUS_RHO>,
    rho_in: &[LANES_PLUS_Rq_CRT],
) {
    let mut transcript = Vec::new();
    let mut hash_out: [::core::ffi::c_uchar; 32] = [0; 32];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    i = 0 as size_t;
    while i < 7 as size_t {
        j = 0 as size_t;
        while j
            < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int + 3 as ::core::ffi::c_int) as size_t
        {
            k = 0 as size_t;
            while k < 128 as size_t {
                store_32(
                    &mut transcript,
                    (*pp).B0[i as usize][j as usize].poly[k as usize] as uint32_t,
                );
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (6 as ::core::ffi::c_int + 3 as ::core::ffi::c_int) as size_t {
        j = 0 as size_t;
        while j
            < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int + 3 as ::core::ffi::c_int) as size_t
        {
            k = 0 as size_t;
            while k < 128 as size_t {
                store_32(
                    &mut transcript,
                    (*pp).b[i as usize][j as usize].poly[k as usize] as uint32_t,
                );
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < dim_r {
        j = 0 as size_t;
        while j < 32 as size_t {
            transcript.push((*(*ulp).A_crt.offset(i as isize)).poly_q0[j as usize] as u8);
            store_32(
                &mut transcript,
                (*(*ulp).A_crt.offset(i as isize)).poly_p[j as usize] as uint32_t,
            );
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        transcript.push((*(*ulp).B_crt).poly_q0[i as usize] as u8);
        store_32(&mut transcript, (*(*ulp).B_crt).poly_p[i as usize] as uint32_t);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        transcript.push((*(*ulp).t_crt).poly_q0[i as usize] as u8);
        store_32(&mut transcript, (*(*ulp).t_crt).poly_p[i as usize] as uint32_t);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            store_40(&mut transcript, (*(*ulp).G1.offset(i as isize))[j as usize] as uint64_t);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < (4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
            store_40(&mut transcript, (*(*ulp).G2.offset(i as isize))[j as usize] as uint64_t);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 7 as size_t {
        j = 0 as size_t;
        while j < 128 as size_t {
            store_32(&mut transcript, (*com_pub).t0[i as usize].poly[j as usize] as uint32_t);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        j = 0 as size_t;
        while j < 128 as size_t {
            store_32(&mut transcript, (*com_pub).t[i as usize].poly[j as usize] as uint32_t);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        transcript.push((*w_crt).poly_q0[i as usize] as u8);
        store_32(&mut transcript, (*w_crt).poly_p[i as usize] as uint32_t);
        i = i.wrapping_add(1);
    }
    if let Some(rho) = rho {
        let offset = transcript.len();
        let len = offset
            .checked_add(rho.rho_len)
            .expect("LaV transcript length overflow");
        transcript.resize(len, 0);
        (rho.callback)(&mut transcript[offset..], rho.extra, rho_in);
    }
    Shake256::digest_xof(&transcript, &mut hash_out);
    i = 0 as size_t;
    while i < 32 as size_t {
        let mut x: int8_t = (hash_out[i as usize] as ::core::ffi::c_int
            & 15 as ::core::ffi::c_int) as int8_t;
        let mut y: int8_t = (hash_out[i as usize] as ::core::ffi::c_int
            >> 4 as ::core::ffi::c_int & 1 as ::core::ffi::c_int) as int8_t;
        (*c).poly[i as usize] = ((1 as ::core::ffi::c_int
            - 2 as ::core::ffi::c_int * y as ::core::ffi::c_int)
            * (x as ::core::ffi::c_int + 1 as ::core::ffi::c_int)) as int64_t;
        i = i.wrapping_add(1);
    }
}
unsafe fn set_ulp_prime_fixed(
    mut L: *mut [int64_t; 192],
    mut u: *mut int64_t,
    mut G1: *const [int64_t; 32],
    mut G2: *const [int64_t; 128],
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as size_t {
        j = 0 as size_t;
        while j < (6 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
            (*L.offset(i as isize))[j as usize] = 0 as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        (*L.offset(i as isize))[i as usize] = 1 as int64_t;
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            (*L
                .offset(
                    i.wrapping_add(32 as size_t) as isize,
                ))[j.wrapping_add(32 as size_t) as usize] = (*G1
                .offset(i as isize))[j as usize];
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < (4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
            (*L
                .offset(
                    i.wrapping_add(32 as size_t) as isize,
                ))[j
                .wrapping_add(
                    (32 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as size_t,
                ) as usize] = -(*G2.offset(i as isize))[j as usize];
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        *u.offset(i.wrapping_add(32 as size_t) as isize) = 0 as int64_t;
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe fn set_ulp_prime(
    mut L: *mut [int64_t; 192],
    mut u: *mut int64_t,
    mut c: *const LANES_PLUS_Rq,
    mut f: *const LANES_PLUS_Rq,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        j = (32 as size_t).wrapping_sub(i);
        while j < 32 as size_t {
            (*L
                .offset(
                    j.wrapping_sub((32 as size_t).wrapping_sub(i)) as isize,
                ))[i.wrapping_add(32 as size_t) as usize] = -(*c).poly[j as usize];
            j = j.wrapping_add(1);
        }
        j = i;
        while j < 32 as size_t {
            (*L.offset(j as isize))[i.wrapping_add(32 as size_t) as usize] = (*c)
                .poly[j.wrapping_sub(i) as usize];
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        *u.offset(i as isize) = (*f).poly[i as usize];
        i = i.wrapping_add(1);
    }
}
static mut phieta_m_sigma_6: uint64_t = 6256029 as uint64_t;
static mut phieta_sigma_6: uint64_t = 1318888 as uint64_t;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub unsafe fn lanes_plus_prove(
    out: &mut LANES_PLUS_PROOF,
    mut pp: *const LANES_PLUS_PP,
    mp_prove: unsafe fn(*mut LANES_MP_PROOF, *const LANES_MP_PROVE_IN),
    mut ulp: *const LANES_PLUS_ULP,
    mut com_pub: *const LANES_PLUS_COM_PUB,
    mut com_sec: *const LANES_PLUS_COM_SEC,
    mut ctx: *mut aes256ctr_ctx,
    rho: Option<&LANES_PLUS_RHO>,
) {
    let mut u_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut w_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut Bu_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut cm: LANES_PLUS_Rq = LANES_PLUS_Rq { poly: [0; 32] };
    let mut L: [[int64_t; 192]; 64] = [[0; 192]; 64];
    let mut lanes_u: [int64_t; 64] = [0; 64];
    let mut lanes_s: [int64_t; 192] = [0; 192];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut rej_res: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let dim_r = (*ulp).dim_r;
    out.z.resize(dim_r, LANES_PLUS_Rq::default());
    let mut y = vec![LANES_PLUS_Rq::default(); dim_r];
    let mut y_crt = vec![LANES_PLUS_Rq_CRT::default(); dim_r];
    let mut cr = vec![LANES_PLUS_Rq::default(); dim_r];
    lanes_plus_rq_to_crt(&raw mut u_crt, &raw const (*com_sec).u);
    lanes_plus_rq_crt_mul(&raw mut Bu_crt, (*ulp).B_crt, &raw mut u_crt);
    set_ulp_prime_fixed(
        &raw mut L as *mut [int64_t; 192],
        &raw mut lanes_u as *mut int64_t,
        (*ulp).G1 as *const [int64_t; 32],
        (*ulp).G2 as *const [int64_t; 128],
    );
    build_lanes_m(
        &raw mut lanes_s as *mut int64_t,
        &raw const (*com_sec).u,
        (*com_sec).m,
        (*com_sec).v,
    );
    loop {
        i = 0 as size_t;
        while i < (*ulp).dim_r {
            gaussian_sampler_phieta(y[i].poly.as_mut_ptr(), 32, ctx);
            lanes_plus_rq_to_crt(&mut y_crt[i], &y[i]);
            i = i.wrapping_add(1);
        }
        lanes_plus_rq_crt_inner_product_nomodq(
            &raw mut w_crt,
            (*ulp).A_crt,
            y_crt.as_ptr(),
            (*ulp).dim_r,
        );
        lanes_plus_rq_crt_add(&raw mut w_crt, &raw mut w_crt, &raw mut Bu_crt);
        hash(
            &raw mut out.c,
            pp,
            ulp,
            com_pub,
            &raw mut w_crt,
            (*ulp).dim_r,
            rho,
            &y_crt,
        );
        i = 0 as size_t;
        while i < (*ulp).dim_r {
            lanes_plus_r_mul(&mut cr[i], &out.c, (*com_sec).r.offset(i as isize));
            lanes_plus_r_add(&mut out.z[i], &y[i], &cr[i]);
            i = i.wrapping_add(1);
        }
        lanes_plus_r_mul(&raw mut cm, &raw mut out.c, (*com_sec).m);
        lanes_plus_r_add(&raw mut out.f, &raw const (*com_sec).u, &raw mut cm);
        rej_res = rej(
            out.z.as_ptr(),
            cr.as_ptr(),
            (*ulp).dim_r,
            phieta_sigma_6,
            ctx,
            rej_phieta,
        ) as ::core::ffi::c_int;
        if !(rej_res != 0) {
            rej_res = rej(
                &raw mut out.f,
                &raw mut cm,
                1 as size_t,
                phieta_m_sigma_6,
                ctx,
                rej_phieta_m,
            ) as ::core::ffi::c_int;
            if !(rej_res != 0) {
                set_ulp_prime(
                    &raw mut L as *mut [int64_t; 192],
                    &raw mut lanes_u as *mut int64_t,
                    &raw mut out.c,
                    &raw mut out.f,
                );
                let mut ulp_prime: LANES_ULP = LANES_ULP {
                    A: &raw mut L as *mut [int64_t; 192] as *const [int64_t; 192],
                    Am: (32 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as size_t,
                    u: &raw mut lanes_u as *mut int64_t,
                };
                lanes_prove(
                    &mut out.lanes_proof,
                    pp as *const LANES_PP,
                    mp_prove,
                    &raw mut ulp_prime,
                    &raw const (*com_sec).lanes_com_sec,
                    &raw mut lanes_s as *mut int64_t,
                    (6 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) as size_t,
                    6 as size_t,
                    ctx,
                );
            }
        }
        if !(rej_res != 0) {
            break;
        }
    }
}
pub unsafe fn lanes_plus_ver(
    mut pp: *const LANES_PLUS_PP,
    mp_ver: unsafe fn(*const LANES_MP_VER) -> ::core::ffi::c_int,
    mut ulp: *const LANES_PLUS_ULP,
    mut com_pub: *const LANES_PLUS_COM_PUB,
    in_0: &LANES_PLUS_PROOF,
    rho: Option<&LANES_PLUS_RHO>,
) -> ::core::ffi::c_int {
    let mut f_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut c_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut w_prime_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut c_prime: LANES_PLUS_Rq = LANES_PLUS_Rq { poly: [0; 32] };
    let mut offset: LANES_PLUS_Rq = LANES_PLUS_Rq { poly: [0; 32] };
    let mut f_prime: LANES_PLUS_Rq = LANES_PLUS_Rq { poly: [0; 32] };
    let mut L: [[int64_t; 192]; 64] = [[0; 192]; 64];
    let mut lanes_u: [int64_t; 64] = [0; 64];
    let mut i: size_t = 0;
    let mut buf_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    if in_0.z.len() != (*ulp).dim_r {
        return 0;
    }
    if norm_check(in_0.z.as_ptr(), (*ulp).dim_r, phieta_sigma_6) >> 63 as ::core::ffi::c_int
        != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    if norm_check(&raw const in_0.f, 1 as size_t, phieta_m_sigma_6)
        >> 63 as ::core::ffi::c_int != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut z_crt = vec![LANES_PLUS_Rq_CRT::default(); (*ulp).dim_r];
    i = 0 as size_t;
    while i < (*ulp).dim_r {
        lanes_plus_rq_to_crt(&mut z_crt[i], &in_0.z[i]);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        offset.poly[i as usize] = lanes_plus_q0
            .wrapping_sub(1 as uint64_t)
            .wrapping_div(2 as uint64_t) as int64_t;
        i = i.wrapping_add(1);
    }
    lanes_plus_r_mul(&raw mut offset, &raw mut offset, &raw const in_0.c);
    lanes_plus_r_add(&raw mut f_prime, &raw const in_0.f, &raw mut offset);
    lanes_plus_rq_to_crt(&raw mut f_crt, &raw mut f_prime);
    lanes_plus_rq_to_crt(&raw mut c_crt, &raw const in_0.c);
    lanes_plus_rq_crt_inner_product_nomodq(
        &raw mut w_prime_crt,
        (*ulp).A_crt,
        z_crt.as_ptr(),
        (*ulp).dim_r,
    );
    drop(z_crt);
    lanes_plus_rq_crt_mul(&raw mut buf_crt, (*ulp).B_crt, &raw mut f_crt);
    lanes_plus_rq_crt_add_nomodq(
        &raw mut w_prime_crt,
        &raw mut w_prime_crt,
        &raw mut buf_crt,
    );
    lanes_plus_rq_crt_mul(&raw mut buf_crt, &raw mut c_crt, (*ulp).t_crt);
    lanes_plus_rq_crt_sub(&raw mut w_prime_crt, &raw mut w_prime_crt, &raw mut buf_crt);
    hash(
        &raw mut c_prime,
        pp,
        ulp,
        com_pub,
        &raw mut w_prime_crt,
        (*ulp).dim_r,
        rho,
        &[],
    );
    i = 0 as size_t;
    while i < 32 as size_t {
        if in_0.c.poly[i as usize] != c_prime.poly[i as usize] {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    set_ulp_prime_fixed(
        &raw mut L as *mut [int64_t; 192],
        &raw mut lanes_u as *mut int64_t,
        (*ulp).G1 as *const [int64_t; 32],
        (*ulp).G2 as *const [int64_t; 128],
    );
    set_ulp_prime(
        &raw mut L as *mut [int64_t; 192],
        &raw mut lanes_u as *mut int64_t,
        &raw const in_0.c,
        &raw const in_0.f,
    );
    let mut ulp_prime: LANES_ULP = LANES_ULP {
        A: &raw mut L as *mut [int64_t; 192] as *const [int64_t; 192],
        Am: (32 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as size_t,
        u: &raw mut lanes_u as *mut int64_t,
    };
    return lanes_ver(
        pp as *const LANES_PP,
        mp_ver,
        &raw mut ulp_prime,
        com_pub as *const LANES_COM_PUB,
        &in_0.lanes_proof,
        (6 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) as size_t,
        6 as size_t,
    );
}
