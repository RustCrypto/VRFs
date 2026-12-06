use super::{
    LANES_QHAT,
    lanes_rqhat::{
        lanes_rqhat_add, lanes_rqhat_inner_product_B0, lanes_rqhat_inner_product_b,
        lanes_rqhat_inner_product_nomodqhat_b, lanes_rqhat_intt, lanes_rqhat_modqhat,
        lanes_rqhat_mul, lanes_rqhat_ntt,
    },
    lanes_sampler::lanes_sampler_rqhat_1d,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use super::{
    lanes_rqhat::{lanes_r_add_assign, lanes_r_pspm},
    lanes_sampler::{lanes_sampler_c, lanes_sampler_rqhat},
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use crate::prg::gaussian_avx::{gaussian_sampler_s1, gaussian_sampler_s2};

pub use super::{
    lanes_mp::{LANES_MP_PROOF, LANES_MP_PROVE_IN, LANES_MP_VER},
    lanes_rqhat::{LANES_Rqhat, LANES_Rqhat_16},
};
pub use crate::prg::aes256ctr::Aes256Ctr as aes256ctr_ctx;

pub type size_t = usize;
pub type int16_t = i16;
pub type uint32_t = u32;
pub type int64_t = i64;
pub type uint64_t = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PP {
    pub B0: [[LANES_Rqhat; 22]; 7],
    pub b: [[LANES_Rqhat; 22]; 9],
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct LANES_COM_PUB {
    pub t0: [LANES_Rqhat; 7],
    pub t: [LANES_Rqhat; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_COM_SEC {
    pub r: [LANES_Rqhat_16; 22],
}
#[derive(Copy, Clone)]
pub struct LANES_ULP<'a> {
    pub A: &'a [[i64; 192]],
    pub u: &'a [i64],
}
#[derive(Clone, Default)]
pub struct LANES_PROOF {
    pub tN: [LANES_Rqhat; 3],
    pub w: [LANES_Rqhat; 7],
    pub alpha: [LANES_Rqhat; 6],
    pub gamma: Vec<int64_t>,
    pub h: LANES_Rqhat,
    pub v: LANES_Rqhat,
    pub v_prime: LANES_Rqhat,
    pub c: LANES_Rqhat_16,
    pub z: [LANES_Rqhat_16; 22],
}
#[inline]
fn check_rqhat_equal(
    a: &LANES_Rqhat,
    b: &LANES_Rqhat,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 128 as size_t {
        if a.poly[i as usize] != b.poly[i as usize] {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int;
}
#[inline]
fn con_add(x: uint64_t, q: uint64_t) -> uint64_t {
    return x.wrapping_add((x >> 63 as ::core::ffi::c_int).wrapping_neg() & q);
}
const PLANTARD_FACTOR: i64 = 21_302_177;
#[inline]
fn lanes_plantard(
    a: uint64_t,
    b: uint64_t,
    r: uint64_t,
    q: uint64_t,
) -> uint64_t {
    let mut c: uint64_t = a.wrapping_mul(b).wrapping_mul(r);
    return (c >> 32 as ::core::ffi::c_int).wrapping_add(1 as uint64_t).wrapping_mul(q)
        >> 32 as ::core::ffi::c_int;
}
#[inline]
fn lanes_plantard_const(
    a: uint64_t,
    b: uint64_t,
    q: uint64_t,
) -> uint64_t {
    return lanes_plantard(a, b, 1 as uint64_t, q);
}
#[inline]
fn lanes_modqhat_plantard(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard(a, b, 4458602998682878017 as uint64_t, LANES_QHAT);
}
#[inline]
fn lanes_modqhat_plantard_const(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, b, LANES_QHAT);
}
#[inline]
fn lanes_modqhat(a: uint64_t) -> uint64_t {
    return lanes_modqhat_plantard_const(a, 274861388769 as uint64_t);
}
#[inline]
fn lanes_modqhat_plantard_convert(a: uint64_t) -> uint64_t {
    return lanes_modqhat_plantard_const(a, 5855145954016288630 as uint64_t);
}
pub fn lanes_gen(out: &mut LANES_PP, ctx: &mut aes256ctr_ctx) {
    for (i, row) in out.B0.iter_mut().enumerate() {
        row[..7].fill(LANES_Rqhat::default());
        for coeff in row[i].poly.iter_mut().step_by(4) {
            *coeff = PLANTARD_FACTOR;
        }
        lanes_sampler_rqhat_1d(&mut row[7..], ctx);
    }
    for (i, row) in out.b.iter_mut().enumerate() {
        row[..16].fill(LANES_Rqhat::default());
        for coeff in row[7 + i].poly.iter_mut().step_by(4) {
            *coeff = PLANTARD_FACTOR;
        }
        lanes_sampler_rqhat_1d(&mut row[16..], ctx);
    }
}
/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub unsafe fn lanes_com(
    pub_0: &mut LANES_COM_PUB,
    sec: &mut LANES_COM_SEC,
    pp: &LANES_PP,
    m: &[i64; 192],
    ctx: &mut aes256ctr_ctx,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut r_ntt: [LANES_Rqhat; 22] = [LANES_Rqhat { poly: [0; 128] }; 22];
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        // SAFETY: the caller guarantees AVX2 and FMA.
        unsafe { gaussian_sampler_s1(&mut sec.r[i].poly, ctx) };
        j = 0 as size_t;
        while j < 128 as size_t {
            r_ntt[i as usize].poly[j as usize] = con_add(
                sec.r[i as usize].poly[j as usize] as uint64_t,
                LANES_QHAT,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_ntt(&mut r_ntt[i]);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 7 as size_t {
        pub_0.t0[i] = lanes_rqhat_inner_product_B0(&pp.B0[i], &r_ntt, i);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        pub_0.t[i] = lanes_rqhat_inner_product_nomodqhat_b(&pp.b[i], &r_ntt, i);
        j = 0 as size_t;
        while j < 32 as size_t {
            pub_0
                .t[i as usize]
                .poly[j
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                ) as usize] = (pub_0
                .t[i as usize]
                .poly[j
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                ) as usize] as uint64_t)
                .wrapping_add(
                    lanes_modqhat_plantard_convert(
                        con_add(
                            m[32 * i + j] as uint64_t,
                            LANES_QHAT,
                        ),
                    ),
                ) as int64_t as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_modqhat(&mut pub_0.t[i]);
        i = i.wrapping_add(1);
    }
}
/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub unsafe fn lanes_prove(
    out: &mut LANES_PROOF,
    pp: &LANES_PP,
    lanes_mp_prove: fn(LANES_MP_PROOF<'_>, LANES_MP_PROVE_IN<'_>),
    ulp: &LANES_ULP<'_>,
    com_sec: &LANES_COM_SEC,
    m: &[i64; 192],
    m_alpha1: size_t,
    m_alpha2: size_t,
    ctx: &mut aes256ctr_ctx,
) {
    assert!(!ulp.A.is_empty() && ulp.A.len() == ulp.u.len());
    assert!(m_alpha1 <= m_alpha2 && m_alpha2 <= out.alpha.len());
    let mut g: LANES_Rqhat = LANES_Rqhat { poly: [0; 128] };
    let mut r_ntt: [LANES_Rqhat; 22] = [LANES_Rqhat { poly: [0; 128] }; 22];
    let mut y: [LANES_Rqhat_16; 22] = [LANES_Rqhat_16 { poly: [0; 128] }; 22];
    let mut y_ntt: [LANES_Rqhat; 22] = [LANES_Rqhat { poly: [0; 128] }; 22];
    let mut b_y: [LANES_Rqhat; 6] = [LANES_Rqhat { poly: [0; 128] }; 6];
    let mut l_phi: [int64_t; 192] = [0; 192];
    let mut u_gamma: int64_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    g.poly[0 as ::core::ffi::c_int as usize] = 0 as int64_t;
    lanes_sampler_rqhat(&mut g.poly[1..], ctx);
    lanes_rqhat_ntt(&mut g);
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        j = 0 as size_t;
        while j < 128 as size_t {
            r_ntt[i as usize].poly[j as usize] = con_add(
                com_sec.r[i as usize].poly[j as usize] as uint64_t,
                LANES_QHAT,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_ntt(&mut r_ntt[i]);
        i = i.wrapping_add(1);
    }
    out.tN[0] = lanes_rqhat_inner_product_nomodqhat_b(&pp.b[6], &r_ntt, 6);
    out.tN[0] = lanes_rqhat_add(&out.tN[0], &g);
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        // SAFETY: the caller guarantees AVX2 and FMA.
        unsafe { gaussian_sampler_s2(&mut y[i].poly, ctx) };
        j = 0 as size_t;
        while j < 128 as size_t {
            y_ntt[i as usize].poly[j as usize] = con_add(
                y[i as usize].poly[j as usize] as uint64_t,
                LANES_QHAT,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_ntt(&mut y_ntt[i]);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 7 as size_t {
        out.w[i] = lanes_rqhat_inner_product_B0(&pp.B0[i], &y_ntt, i);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        b_y[i] = lanes_rqhat_inner_product_b(&pp.b[i], &y_ntt, i);
        i = i.wrapping_add(1);
    }
    let mp_prove_in = LANES_MP_PROVE_IN {
        m,
        m_alpha1,
        m_alpha2,
        b: &pp.b,
        r_ntt: &r_ntt,
        ctx,
        y_ntt: &y_ntt,
        b_y: &b_y,
    };
    let mp_prove = LANES_MP_PROOF {
        tN: out.tN.last_chunk_mut().unwrap(),
        alpha: &mut out.alpha,
        v: &mut out.v,
    };
    lanes_mp_prove(mp_prove, mp_prove_in);
    out.gamma.resize(ulp.A.len(), 0);
    lanes_sampler_rqhat(&mut out.gamma, ctx);
    i = 0 as size_t;
    while i < (6 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
        l_phi[i as usize] = lanes_modqhat_plantard(
            con_add(
                ulp.A[0][i as usize]
                    as uint64_t,
                LANES_QHAT,
            ),
            out.gamma[0] as uint64_t,
        ) as int64_t;
        j = 1 as size_t;
        while j < ulp.A.len() {
            l_phi[i as usize] = lanes_modqhat(
                (l_phi[i as usize] as uint64_t)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            con_add(
                                ulp.A[j][i as usize] as uint64_t,
                                LANES_QHAT,
                            ),
                            out.gamma[j] as uint64_t,
                        ),
                    ),
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        l_phi[i as usize] = lanes_modqhat_plantard_convert(
            (32 as int64_t * l_phi[i as usize]) as uint64_t,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 128 as size_t {
        out.h.poly[i as usize] = g.poly[i as usize];
        i = i.wrapping_add(1);
    }
    u_gamma = lanes_modqhat_plantard(
        con_add(
            ulp.u[0] as uint64_t,
            LANES_QHAT,
        ),
        out.gamma[0] as uint64_t,
    ) as int64_t;
    i = 1 as size_t;
    while i < ulp.A.len() {
        u_gamma = lanes_modqhat(
            (u_gamma as uint64_t)
                .wrapping_add(
                    lanes_modqhat_plantard(
                        con_add(ulp.u[i] as uint64_t, LANES_QHAT),
                        out.gamma[i] as uint64_t,
                    ),
                ),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    u_gamma = lanes_modqhat_plantard_convert(u_gamma as uint64_t) as int64_t;
    i = 0 as size_t;
    while i < 32 as size_t {
        let mut x: int64_t = lanes_modqhat_plantard(
            l_phi[i as usize] as uint64_t,
            lanes_modqhat_plantard_convert(
                con_add(m[i] as uint64_t, LANES_QHAT),
            ),
        ) as int64_t;
        j = 1 as size_t;
        while j < 6 as size_t {
            x = (x as uint64_t)
                .wrapping_add(
                    lanes_modqhat_plantard(
                        l_phi[j.wrapping_mul(32 as size_t).wrapping_add(i) as usize]
                            as uint64_t,
                        lanes_modqhat_plantard_convert(
                            con_add(
                                m[32 * j + i] as uint64_t,
                                LANES_QHAT,
                            ),
                        ),
                    ),
                ) as int64_t as int64_t;
            j = j.wrapping_add(1);
        }
        out
            .h
            .poly[i
            .wrapping_mul(
                (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
            ) as usize] = lanes_modqhat(
            ((out
                .h
                .poly[i
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                ) as usize] + x) as uint64_t)
                .wrapping_add(LANES_QHAT)
                .wrapping_sub(u_gamma as uint64_t),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    out.v_prime = lanes_rqhat_inner_product_nomodqhat_b(&pp.b[6], &y_ntt, 6);
    i = 0 as size_t;
    while i < 6 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            k = 0 as size_t;
            while k < (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t {
                out
                    .v_prime
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                    )
                    .wrapping_add(k) as usize] = (out
                    .v_prime
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                    )
                    .wrapping_add(k) as usize] as uint64_t)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            l_phi[i.wrapping_mul(32 as size_t).wrapping_add(j) as usize]
                                as uint64_t,
                            b_y[i as usize]
                                .poly[j
                                .wrapping_mul(
                                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)
                                        as size_t,
                                )
                                .wrapping_add(k) as usize] as uint64_t,
                        ),
                    ) as int64_t as int64_t;
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    lanes_rqhat_modqhat(&mut out.v_prime);
    lanes_sampler_c(&mut out.c, ctx);
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        lanes_r_pspm(&mut out.z[i], &out.c, &com_sec.r[i]);
        lanes_r_add_assign(&mut out.z[i], &y[i]);
        i = i.wrapping_add(1);
    }
}
const Z_NORM2_BOUND: u64 = 403_616_040;
pub fn lanes_ver(
    pp: &LANES_PP,
    lanes_mp_ver: fn(&LANES_MP_VER<'_>) -> ::core::ffi::c_int,
    ulp: &LANES_ULP<'_>,
    com_pub: &LANES_COM_PUB,
    pi: &LANES_PROOF,
    m_alpha1: size_t,
    m_alpha2: size_t,
) -> ::core::ffi::c_int {
    if ulp.A.is_empty()
        || pi.gamma.len() != ulp.A.len()
        || ulp.u.len() != ulp.A.len()
        || m_alpha1 > m_alpha2
        || m_alpha2 > pi.alpha.len()
    {
        return 0;
    }
    let mut c_ntt: LANES_Rqhat = LANES_Rqhat { poly: [0; 128] };
    let mut B0z: LANES_Rqhat = LANES_Rqhat { poly: [0; 128] };
    let mut buf: LANES_Rqhat = LANES_Rqhat { poly: [0; 128] };
    let mut h_intt: LANES_Rqhat = LANES_Rqhat { poly: [0; 128] };
    let mut l_phi: [int64_t; 192] = [0; 192];
    let mut u_gamma: int64_t = 0;
    let mut tau: LANES_Rqhat = LANES_Rqhat { poly: [0; 128] };
    let mut v_prime_lhs: LANES_Rqhat = LANES_Rqhat { poly: [0; 128] };
    let mut v_prime_rhs: LANES_Rqhat = LANES_Rqhat { poly: [0; 128] };
    let mut z_ntt: [LANES_Rqhat; 22] = [LANES_Rqhat { poly: [0; 128] }; 22];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    let mut b_z: [LANES_Rqhat; 6] = [LANES_Rqhat { poly: [0; 128] }; 6];
    let mut z_norm2: int64_t = 0 as int64_t;
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        j = 0 as size_t;
        while j < 128 as size_t {
            z_norm2
                += (pi.z[i as usize].poly[j as usize] as ::core::ffi::c_int
                    * pi.z[i as usize].poly[j as usize] as ::core::ffi::c_int)
                    as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    if z_norm2 as uint64_t >= Z_NORM2_BOUND {
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        j = 0 as size_t;
        while j < 128 as size_t {
            z_ntt[i as usize].poly[j as usize] = con_add(
                pi.z[i as usize].poly[j as usize] as uint64_t,
                LANES_QHAT,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_ntt(&mut z_ntt[i]);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 128 as size_t {
        c_ntt.poly[i as usize] = con_add(
            pi.c.poly[i as usize] as uint64_t,
            LANES_QHAT,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    lanes_rqhat_ntt(&mut c_ntt);
    i = 0 as size_t;
    while i < 7 as size_t {
        B0z = lanes_rqhat_inner_product_B0(&pp.B0[i], &z_ntt, i);
        buf = lanes_rqhat_mul(&c_ntt, &com_pub.t0[i]);
        buf = lanes_rqhat_add(&pi.w[i], &buf);
        if check_rqhat_equal(&B0z, &buf) == 0 {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        b_z[i] = lanes_rqhat_inner_product_b(&pp.b[i], &z_ntt, i);
        i = i.wrapping_add(1);
    }
    let mp_ver = LANES_MP_VER {
        t: &com_pub.t,
        tN: pi.tN.last_chunk().unwrap(),
        alpha: &pi.alpha,
        v: &pi.v,
        m_alpha1,
        m_alpha2,
        c_ntt: &c_ntt,
        z_ntt: &z_ntt,
        b: &pp.b,
        b_z: &b_z,
    };
    if lanes_mp_ver(&mp_ver) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as size_t;
    while i < 128 as size_t {
        h_intt.poly[i as usize] = pi.h.poly[i as usize];
        i = i.wrapping_add(1);
    }
    lanes_rqhat_intt(&mut h_intt);
    if h_intt.poly[0 as ::core::ffi::c_int as usize] != 0 {
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as size_t;
    while i < (6 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
        l_phi[i as usize] = lanes_modqhat_plantard(
            con_add(
                ulp.A[0][i as usize]
                    as uint64_t,
                LANES_QHAT,
            ),
            pi.gamma[0] as uint64_t,
        ) as int64_t;
        j = 1 as size_t;
        while j < ulp.A.len() {
            l_phi[i as usize] = lanes_modqhat(
                (l_phi[i as usize] as uint64_t)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            con_add(
                                ulp.A[j][i as usize] as uint64_t,
                                LANES_QHAT,
                            ),
                            pi.gamma[j] as uint64_t,
                        ),
                    ),
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        l_phi[i as usize] = lanes_modqhat_plantard_convert(
            (32 as int64_t * l_phi[i as usize]) as uint64_t,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    u_gamma = lanes_modqhat_plantard(
        con_add(
            ulp.u[0] as uint64_t,
            LANES_QHAT,
        ),
        pi.gamma[0] as uint64_t,
    ) as int64_t;
    i = 1 as size_t;
    while i < ulp.A.len() {
        u_gamma = lanes_modqhat(
            (u_gamma as uint64_t)
                .wrapping_add(
                    lanes_modqhat_plantard(
                        con_add(ulp.u[i] as uint64_t, LANES_QHAT),
                        pi.gamma[i] as uint64_t,
                    ),
                ),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    u_gamma = lanes_modqhat_plantard_convert(u_gamma as uint64_t) as int64_t;
    i = 0 as size_t;
    while i < 128 as size_t {
        tau.poly[i as usize] = 0 as int64_t;
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        tau
            .poly[i
            .wrapping_mul(
                (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
            ) as usize] = LANES_QHAT.wrapping_sub(u_gamma as uint64_t) as int64_t;
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            k = 0 as size_t;
            while k < (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t {
                tau
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                    )
                    .wrapping_add(k) as usize] = (tau
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                    )
                    .wrapping_add(k) as usize] as uint64_t)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            l_phi[i.wrapping_mul(32 as size_t).wrapping_add(j) as usize]
                                as uint64_t,
                            com_pub
                                .t[i as usize]
                                .poly[j
                                .wrapping_mul(
                                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)
                                        as size_t,
                                )
                                .wrapping_add(k) as usize] as uint64_t,
                        ),
                    ) as int64_t as int64_t;
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    v_prime_lhs = lanes_rqhat_inner_product_nomodqhat_b(&pp.b[6], &z_ntt, 6);
    i = 0 as size_t;
    while i < 6 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            k = 0 as size_t;
            while k < (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t {
                v_prime_lhs
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                    )
                    .wrapping_add(k) as usize] = (v_prime_lhs
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                    )
                    .wrapping_add(k) as usize] as uint64_t)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            l_phi[i.wrapping_mul(32 as size_t).wrapping_add(j) as usize]
                                as uint64_t,
                            b_z[i as usize]
                                .poly[j
                                .wrapping_mul(
                                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)
                                        as size_t,
                                )
                                .wrapping_add(k) as usize] as uint64_t,
                        ),
                    ) as int64_t as int64_t;
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    lanes_rqhat_modqhat(&mut v_prime_lhs);
    i = 0 as size_t;
    while i < 128 as size_t {
        v_prime_rhs.poly[i as usize] = lanes_modqhat(
            ((tau.poly[i as usize]
                + pi.tN[0 as ::core::ffi::c_int as usize].poly[i as usize])
                as uint64_t)
                .wrapping_add(LANES_QHAT)
                .wrapping_sub(pi.h.poly[i as usize] as uint64_t),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    v_prime_rhs = lanes_rqhat_mul(&c_ntt, &v_prime_rhs);
    v_prime_rhs = lanes_rqhat_add(&pi.v_prime, &v_prime_rhs);
    if check_rqhat_equal(&v_prime_lhs, &v_prime_rhs) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
