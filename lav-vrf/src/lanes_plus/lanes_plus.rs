use super::lanes_plus_rq::{
    lanes_plus_r_add, lanes_plus_r_mul, lanes_plus_rq_crt_add_assign_nomodq,
    lanes_plus_rq_crt_inner_product_nomodq, lanes_plus_rq_crt_mul, lanes_plus_rq_crt_sub_assign,
    lanes_plus_rq_to_crt,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use super::lanes_plus_rq::lanes_plus_rq_crt_add_assign;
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
pub struct LANES_PLUS_COM_SEC<'a> {
    pub lanes_com_sec: LANES_COM_SEC,
    pub m: &'a LANES_PLUS_Rq,
    pub r: &'a [LANES_PLUS_Rq],
    pub v: &'a [int64_t; 128],
    pub u: LANES_PLUS_Rq,
}
#[derive(Copy, Clone)]
pub struct LANES_PLUS_ULP<'a> {
    pub A_crt: &'a [LANES_PLUS_Rq_CRT],
    pub B_crt: &'a LANES_PLUS_Rq_CRT,
    pub t_crt: &'a LANES_PLUS_Rq_CRT,
    pub G1: &'a [[int64_t; 32]; 32],
    pub G2: &'a [[int64_t; 128]; 32],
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
pub struct LANES_PLUS_RHO<'a> {
    pub rho_len: usize,
    pub callback: &'a dyn Fn(&mut [u8], &[LANES_PLUS_Rq_CRT]),
}
#[inline]
fn ct_lt(x: uint64_t, y: uint64_t) -> uint64_t {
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
static lanes_plus_q0: uint64_t = 61 as uint64_t;
#[inline]
fn norm_check(z: &[LANES_PLUS_Rq], bound: uint64_t) -> uint64_t {
    let mut ret = 0;
    for poly in z {
        for &coeff in &poly.poly {
            let x = coeff as u64;
            ret |= ct_lt(bound, x) | ct_lt(x, bound.wrapping_neg());
        }
    }
    ret
}
pub fn lanes_plus_gen(pp: &mut LANES_PLUS_PP, ctx: &mut aes256ctr_ctx) {
    // SAFETY: lanes_gen writes the fixed parameter arrays and advances this RNG.
    unsafe { lanes_gen(pp, ctx) };
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn build_lanes_m(s: &mut [i64; 192], u: &LANES_PLUS_Rq, m: &LANES_PLUS_Rq, v: &[i64; 128]) {
    s[..32].copy_from_slice(&u.poly);
    s[32..64].copy_from_slice(&m.poly);
    s[64..].copy_from_slice(v);
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub unsafe fn lanes_plus_com(
    pub_0: &mut LANES_PLUS_COM_PUB,
    sec: &mut LANES_PLUS_COM_SEC<'_>,
    pp: &LANES_PLUS_PP,
    ctx: &mut aes256ctr_ctx,
) {
    let mut s = [0; 192];
    gaussian_sampler_phieta_m(sec.u.poly.as_mut_ptr(), 32, ctx);
    build_lanes_m(&mut s, &sec.u, sec.m, sec.v);
    lanes_com(pub_0, &mut sec.lanes_com_sec, pp, s.as_ptr(), ctx);
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn rej(
    z: &[LANES_PLUS_Rq],
    c: &[LANES_PLUS_Rq],
    sigma_6: u64,
    ctx: &mut aes256ctr_ctx,
    rej_bernoulli: unsafe fn(i64, *mut aes256ctr_ctx) -> u64,
) -> u64 {
    assert_eq!(z.len(), c.len());
    let mut x = 0u64;
    for (z, c) in z.iter().zip(c) {
        for (&z, &c) in z.poly.iter().zip(&c.poly) {
            x = x.wrapping_add((c * c - 2 * z * c) as u64);
        }
    }
    (norm_check(z, sigma_6) | rej_bernoulli(x as i64, ctx)) >> 63
}
#[inline]
fn hash(
    c: &mut LANES_PLUS_Rq,
    pp: &LANES_PLUS_PP,
    ulp: &LANES_PLUS_ULP<'_>,
    com_pub: &LANES_PLUS_COM_PUB,
    w_crt: &LANES_PLUS_Rq_CRT,
    rho: Option<&LANES_PLUS_RHO<'_>>,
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
                    pp.B0[i as usize][j as usize].poly[k as usize] as uint32_t,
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
                    pp.b[i as usize][j as usize].poly[k as usize] as uint32_t,
                );
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < ulp.A_crt.len() {
        j = 0 as size_t;
        while j < 32 as size_t {
            transcript.push(ulp.A_crt[i].poly_q0[j as usize] as u8);
            store_32(
                &mut transcript,
                ulp.A_crt[i].poly_p[j as usize] as uint32_t,
            );
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        transcript.push(ulp.B_crt.poly_q0[i as usize] as u8);
        store_32(&mut transcript, ulp.B_crt.poly_p[i as usize] as uint32_t);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        transcript.push(ulp.t_crt.poly_q0[i as usize] as u8);
        store_32(&mut transcript, ulp.t_crt.poly_p[i as usize] as uint32_t);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            store_40(&mut transcript, ulp.G1[i][j as usize] as uint64_t);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < (4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
            store_40(&mut transcript, ulp.G2[i][j as usize] as uint64_t);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 7 as size_t {
        j = 0 as size_t;
        while j < 128 as size_t {
            store_32(&mut transcript, com_pub.t0[i as usize].poly[j as usize] as uint32_t);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        j = 0 as size_t;
        while j < 128 as size_t {
            store_32(&mut transcript, com_pub.t[i as usize].poly[j as usize] as uint32_t);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        transcript.push(w_crt.poly_q0[i as usize] as u8);
        store_32(&mut transcript, w_crt.poly_p[i as usize] as uint32_t);
        i = i.wrapping_add(1);
    }
    if let Some(rho) = rho {
        let offset = transcript.len();
        let len = offset
            .checked_add(rho.rho_len)
            .expect("LaV transcript length overflow");
        transcript.resize(len, 0);
        (rho.callback)(&mut transcript[offset..], rho_in);
    }
    Shake256::digest_xof(&transcript, &mut hash_out);
    i = 0 as size_t;
    while i < 32 as size_t {
        let mut x: int8_t = (hash_out[i as usize] as ::core::ffi::c_int
            & 15 as ::core::ffi::c_int) as int8_t;
        let mut y: int8_t = (hash_out[i as usize] as ::core::ffi::c_int
            >> 4 as ::core::ffi::c_int & 1 as ::core::ffi::c_int) as int8_t;
        c.poly[i as usize] = ((1 as ::core::ffi::c_int
            - 2 as ::core::ffi::c_int * y as ::core::ffi::c_int)
            * (x as ::core::ffi::c_int + 1 as ::core::ffi::c_int)) as int64_t;
        i = i.wrapping_add(1);
    }
}
fn set_ulp_prime_fixed(
    l: &mut [[i64; 192]; 64],
    u: &mut [i64; 64],
    g1: &[[i64; 32]; 32],
    g2: &[[i64; 128]; 32],
) {
    l.fill([0; 192]);
    for i in 0..32 {
        l[i][i] = 1;
        l[32 + i][32..64].copy_from_slice(&g1[i]);
        for (dst, &x) in l[32 + i][64..].iter_mut().zip(&g2[i]) {
            *dst = -x;
        }
    }
    u[32..].fill(0);
}
#[inline]
fn set_ulp_prime(
    l: &mut [[i64; 192]; 64],
    u: &mut [i64; 64],
    c: &LANES_PLUS_Rq,
    f: &LANES_PLUS_Rq,
) {
    for i in 0..32 {
        for j in (32 - i)..32 {
            l[j - (32 - i)][32 + i] = -c.poly[j];
        }
        for j in i..32 {
            l[j][32 + i] = c.poly[j - i];
        }
    }
    u[..32].copy_from_slice(&f.poly);
}
static phieta_m_sigma_6: uint64_t = 6256029 as uint64_t;
static phieta_sigma_6: uint64_t = 1318888 as uint64_t;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub unsafe fn lanes_plus_prove(
    out: &mut LANES_PLUS_PROOF,
    pp: &LANES_PLUS_PP,
    mp_prove: unsafe fn(*mut LANES_MP_PROOF, *const LANES_MP_PROVE_IN),
    ulp: &LANES_PLUS_ULP<'_>,
    com_pub: &LANES_PLUS_COM_PUB,
    com_sec: &LANES_PLUS_COM_SEC<'_>,
    ctx: &mut aes256ctr_ctx,
    rho: Option<&LANES_PLUS_RHO<'_>>,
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
    let mut L: [[int64_t; 192]; 64] = [[0; 192]; 64];
    let mut lanes_u: [int64_t; 64] = [0; 64];
    let mut lanes_s: [int64_t; 192] = [0; 192];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut rej_res: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let dim_r = ulp.A_crt.len();
    assert_eq!(dim_r, com_sec.r.len());
    out.z.resize(dim_r, LANES_PLUS_Rq::default());
    let mut y = vec![LANES_PLUS_Rq::default(); dim_r];
    let mut y_crt = vec![LANES_PLUS_Rq_CRT::default(); dim_r];
    let mut cr = vec![LANES_PLUS_Rq::default(); dim_r];
    lanes_plus_rq_to_crt(&mut u_crt, &com_sec.u);
    lanes_plus_rq_crt_mul(&mut Bu_crt, ulp.B_crt, &u_crt);
    set_ulp_prime_fixed(&mut L, &mut lanes_u, ulp.G1, ulp.G2);
    build_lanes_m(&mut lanes_s, &com_sec.u, com_sec.m, com_sec.v);
    loop {
        i = 0 as size_t;
        while i < dim_r {
            gaussian_sampler_phieta(y[i].poly.as_mut_ptr(), 32, ctx);
            lanes_plus_rq_to_crt(&mut y_crt[i], &y[i]);
            i = i.wrapping_add(1);
        }
        lanes_plus_rq_crt_inner_product_nomodq(&mut w_crt, ulp.A_crt, &y_crt);
        lanes_plus_rq_crt_add_assign(&mut w_crt, &Bu_crt);
        hash(&mut out.c, pp, ulp, com_pub, &w_crt, rho, &y_crt);
        i = 0 as size_t;
        while i < dim_r {
            cr[i] = lanes_plus_r_mul(&out.c, &com_sec.r[i]);
            lanes_plus_r_add(&mut out.z[i], &y[i], &cr[i]);
            i = i.wrapping_add(1);
        }
        let cm = lanes_plus_r_mul(&out.c, com_sec.m);
        lanes_plus_r_add(&mut out.f, &com_sec.u, &cm);
        rej_res = rej(
            &out.z,
            &cr,
            phieta_sigma_6,
            ctx,
            rej_phieta,
        ) as ::core::ffi::c_int;
        if !(rej_res != 0) {
            rej_res = rej(
                core::slice::from_ref(&out.f),
                core::slice::from_ref(&cm),
                phieta_m_sigma_6,
                ctx,
                rej_phieta_m,
            ) as ::core::ffi::c_int;
            if !(rej_res != 0) {
                set_ulp_prime(&mut L, &mut lanes_u, &out.c, &out.f);
                let ulp_prime = LANES_ULP {
                    A: L.as_ptr(),
                    Am: L.len(),
                    u: lanes_u.as_ptr(),
                };
                lanes_prove(
                    &mut out.lanes_proof,
                    pp,
                    mp_prove,
                    &ulp_prime,
                    &com_sec.lanes_com_sec,
                    lanes_s.as_ptr(),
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
    pp: &LANES_PLUS_PP,
    mp_ver: unsafe fn(*const LANES_MP_VER) -> ::core::ffi::c_int,
    ulp: &LANES_PLUS_ULP<'_>,
    com_pub: &LANES_PLUS_COM_PUB,
    in_0: &LANES_PLUS_PROOF,
    rho: Option<&LANES_PLUS_RHO<'_>>,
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
    if in_0.z.len() != ulp.A_crt.len() {
        return 0;
    }
    if norm_check(&in_0.z, phieta_sigma_6) >> 63 as ::core::ffi::c_int
        != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    if norm_check(core::slice::from_ref(&in_0.f), phieta_m_sigma_6)
        >> 63 as ::core::ffi::c_int != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut z_crt = vec![LANES_PLUS_Rq_CRT::default(); ulp.A_crt.len()];
    i = 0 as size_t;
    while i < ulp.A_crt.len() {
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
    offset = lanes_plus_r_mul(&offset, &in_0.c);
    lanes_plus_r_add(&mut f_prime, &in_0.f, &offset);
    lanes_plus_rq_to_crt(&mut f_crt, &f_prime);
    lanes_plus_rq_to_crt(&mut c_crt, &in_0.c);
    lanes_plus_rq_crt_inner_product_nomodq(&mut w_prime_crt, ulp.A_crt, &z_crt);
    drop(z_crt);
    lanes_plus_rq_crt_mul(&mut buf_crt, ulp.B_crt, &f_crt);
    lanes_plus_rq_crt_add_assign_nomodq(&mut w_prime_crt, &buf_crt);
    lanes_plus_rq_crt_mul(&mut buf_crt, &c_crt, ulp.t_crt);
    lanes_plus_rq_crt_sub_assign(&mut w_prime_crt, &buf_crt);
    hash(&mut c_prime, pp, ulp, com_pub, &w_prime_crt, rho, &[]);
    i = 0 as size_t;
    while i < 32 as size_t {
        if in_0.c.poly[i as usize] != c_prime.poly[i as usize] {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    set_ulp_prime_fixed(&mut L, &mut lanes_u, ulp.G1, ulp.G2);
    set_ulp_prime(&mut L, &mut lanes_u, &in_0.c, &in_0.f);
    let ulp_prime = LANES_ULP {
        A: L.as_ptr(),
        Am: L.len(),
        u: lanes_u.as_ptr(),
    };
    return lanes_ver(
        pp,
        mp_ver,
        &ulp_prime,
        com_pub,
        &in_0.lanes_proof,
        (6 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) as size_t,
        6 as size_t,
    );
}
