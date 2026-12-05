#[cfg(target_arch = "aarch64")]
pub use ::core::arch::aarch64::int64x2_t as __m128i;
#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::__m128i;
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::__m128i;
unsafe extern "C" {
    fn lanes_rqhat_ntt(a: *mut LANES_Rqhat);
    fn lanes_rqhat_intt(a: *mut LANES_Rqhat);
    fn lanes_rqhat_mul(
        out: *mut LANES_Rqhat,
        a: *const LANES_Rqhat,
        b: *const LANES_Rqhat,
    );
    fn lanes_rqhat_modqhat(a: *mut LANES_Rqhat);
    fn lanes_rqhat_add(
        out: *mut LANES_Rqhat,
        a: *const LANES_Rqhat,
        b: *const LANES_Rqhat,
    );
    fn lanes_rqhat_inner_product_B0(
        out: *mut LANES_Rqhat,
        B0vec: *const LANES_Rqhat,
        x: *const LANES_Rqhat,
        index: size_t,
    );
    fn lanes_rqhat_inner_product_nomodqhat_b(
        out: *mut LANES_Rqhat,
        bvec: *const LANES_Rqhat,
        x: *const LANES_Rqhat,
        index: size_t,
    );
    fn lanes_rqhat_inner_product_b(
        out: *mut LANES_Rqhat,
        bvec: *const LANES_Rqhat,
        x: *const LANES_Rqhat,
        index: size_t,
    );
    fn lanes_r_pspm(
        u: *mut LANES_Rqhat_16,
        c: *const LANES_Rqhat_16,
        a: *const LANES_Rqhat_16,
    );
    fn lanes_r_add(
        out: *mut LANES_Rqhat_16,
        a: *const LANES_Rqhat_16,
        b: *const LANES_Rqhat_16,
    );
    fn gaussian_sampler_s1(
        sample: *mut int16_t,
        slen: uint32_t,
        ctx: *mut aes256ctr_ctx,
    );
    fn gaussian_sampler_s2(
        sample: *mut int16_t,
        slen: uint32_t,
        ctx: *mut aes256ctr_ctx,
    );
    fn lanes_sampler_rqhat(out: *mut int64_t, len: size_t, ctx: *mut aes256ctr_ctx);
    fn lanes_sampler_rqhat_1d(
        out: *mut LANES_Rqhat,
        len: size_t,
        ctx: *mut aes256ctr_ctx,
    );
    fn lanes_sampler_c(out: *mut LANES_Rqhat_16, ctx: *mut aes256ctr_ctx);
    fn malloc(_: size_t) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type int16_t = i16;
pub type uint32_t = u32;
pub type int64_t = i64;
pub type uint64_t = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct aes256ctr_ctx {
    pub rkeys: [__m128i; 16],
    pub n: __m128i,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_Rqhat {
    pub poly: [int64_t; 128],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_Rqhat_16 {
    pub poly: [int16_t; 128],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PP {
    pub B0: [[LANES_Rqhat; 22]; 7],
    pub b: [[LANES_Rqhat; 22]; 9],
}
#[derive(Copy, Clone)]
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
#[repr(C)]
pub struct LANES_ULP {
    pub A: *const [int64_t; 192],
    pub Am: size_t,
    pub u: *const int64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PROOF {
    pub tN: [LANES_Rqhat; 3],
    pub w: [LANES_Rqhat; 7],
    pub alpha: [LANES_Rqhat; 6],
    pub gamma: *mut int64_t,
    pub h: LANES_Rqhat,
    pub v: LANES_Rqhat,
    pub v_prime: LANES_Rqhat,
    pub c: LANES_Rqhat_16,
    pub z: [LANES_Rqhat_16; 22],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_MP_PROVE_IN {
    pub m: *const int64_t,
    pub m_alpha1: size_t,
    pub m_alpha2: size_t,
    pub b: *const [LANES_Rqhat; 22],
    pub r_ntt: *const LANES_Rqhat,
    pub ctx: *mut aes256ctr_ctx,
    pub y_ntt: *const LANES_Rqhat,
    pub b_y: *const LANES_Rqhat,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_MP_PROOF {
    pub tN: *mut LANES_Rqhat,
    pub alpha: *mut LANES_Rqhat,
    pub v: *mut LANES_Rqhat,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_MP_VER {
    pub t: *const LANES_Rqhat,
    pub tN: *const LANES_Rqhat,
    pub alpha: *const LANES_Rqhat,
    pub v: *const LANES_Rqhat,
    pub m_alpha1: size_t,
    pub m_alpha2: size_t,
    pub c_ntt: *const LANES_Rqhat,
    pub z_ntt: *const LANES_Rqhat,
    pub b: *const [LANES_Rqhat; 22],
    pub b_z: *const LANES_Rqhat,
}
static mut lanes_qhat: uint64_t = 67112897 as uint64_t;
#[inline]
unsafe extern "C" fn check_rqhat_equal(
    mut a: *const LANES_Rqhat,
    mut b: *const LANES_Rqhat,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 128 as size_t {
        if (*a).poly[i as usize] != (*b).poly[i as usize] {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn con_add(x: uint64_t, q: uint64_t) -> uint64_t {
    return x.wrapping_add((x >> 63 as ::core::ffi::c_int).wrapping_neg() & q);
}
static mut lanes_plantard_factor: uint64_t = 21302177 as uint64_t;
#[inline]
unsafe extern "C" fn lanes_plantard(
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
unsafe extern "C" fn lanes_plantard_const(
    a: uint64_t,
    b: uint64_t,
    q: uint64_t,
) -> uint64_t {
    return lanes_plantard(a, b, 1 as uint64_t, q);
}
#[inline]
unsafe extern "C" fn lanes_modqhat_plantard(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard(a, b, 4458602998682878017 as uint64_t, lanes_qhat);
}
#[inline]
unsafe extern "C" fn lanes_modqhat_plantard_const(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, b, lanes_qhat);
}
#[inline]
unsafe extern "C" fn lanes_modqhat(a: uint64_t) -> uint64_t {
    return lanes_modqhat_plantard_const(a, 274861388769 as uint64_t);
}
#[inline]
unsafe extern "C" fn lanes_modqhat_plantard_convert(a: uint64_t) -> uint64_t {
    return lanes_modqhat_plantard_const(a, 5855145954016288630 as uint64_t);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_gen(mut out: *mut LANES_PP, mut ctx: *mut aes256ctr_ctx) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    i = 0 as size_t;
    while i < 7 as size_t {
        j = 0 as size_t;
        while j < 7 as size_t {
            k = 0 as size_t;
            while k < 128 as size_t {
                (*out).B0[i as usize][j as usize].poly[k as usize] = 0 as int64_t;
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        j = 0 as size_t;
        while j < 128 as size_t {
            (*out).B0[i as usize][i as usize].poly[j as usize] = lanes_plantard_factor
                as int64_t;
            j = j
                .wrapping_add(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                );
        }
        lanes_sampler_rqhat_1d(
            (&raw mut *(&raw mut (*out).B0 as *mut [LANES_Rqhat; 22]).offset(i as isize)
                as *mut LANES_Rqhat)
                .offset(7 as ::core::ffi::c_int as isize),
            (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) as size_t,
            ctx,
        );
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (6 as ::core::ffi::c_int + 3 as ::core::ffi::c_int) as size_t {
        j = 0 as size_t;
        while j
            < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int + 3 as ::core::ffi::c_int
                - 6 as ::core::ffi::c_int) as size_t
        {
            k = 0 as size_t;
            while k < 128 as size_t {
                (*out).b[i as usize][j as usize].poly[k as usize] = 0 as int64_t;
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        j = 0 as size_t;
        while j < 128 as size_t {
            (*out)
                .b[i as usize][(7 as size_t).wrapping_add(i) as usize]
                .poly[j as usize] = lanes_plantard_factor as int64_t;
            j = j
                .wrapping_add(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                );
        }
        lanes_sampler_rqhat_1d(
            (&raw mut *(&raw mut (*out).b as *mut [LANES_Rqhat; 22]).offset(i as isize)
                as *mut LANES_Rqhat)
                .offset(
                    (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int + 3 as ::core::ffi::c_int) as isize,
                )
                .offset(-(6 as ::core::ffi::c_int as isize)),
            6 as size_t,
            ctx,
        );
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_com(
    mut pub_0: *mut LANES_COM_PUB,
    mut sec: *mut LANES_COM_SEC,
    mut pp: *const LANES_PP,
    mut m: *const int64_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut r_ntt: [LANES_Rqhat; 22] = [LANES_Rqhat { poly: [0; 128] }; 22];
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        gaussian_sampler_s1(
            &raw mut (*(&raw mut (*sec).r as *mut LANES_Rqhat_16).offset(i as isize))
                .poly as *mut int16_t,
            128 as uint32_t,
            ctx,
        );
        j = 0 as size_t;
        while j < 128 as size_t {
            r_ntt[i as usize].poly[j as usize] = con_add(
                (*sec).r[i as usize].poly[j as usize] as uint64_t,
                lanes_qhat,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_ntt((&raw mut r_ntt as *mut LANES_Rqhat).offset(i as isize));
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 7 as size_t {
        lanes_rqhat_inner_product_B0(
            (&raw mut (*pub_0).t0 as *mut LANES_Rqhat).offset(i as isize),
            &raw const *(&raw const (*pp).B0 as *const [LANES_Rqhat; 22])
                .offset(i as isize) as *const LANES_Rqhat,
            &raw mut r_ntt as *mut LANES_Rqhat,
            i,
        );
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        lanes_rqhat_inner_product_nomodqhat_b(
            (&raw mut (*pub_0).t as *mut LANES_Rqhat).offset(i as isize),
            &raw const *(&raw const (*pp).b as *const [LANES_Rqhat; 22])
                .offset(i as isize) as *const LANES_Rqhat,
            &raw mut r_ntt as *mut LANES_Rqhat,
            i,
        );
        j = 0 as size_t;
        while j < 32 as size_t {
            (*pub_0)
                .t[i as usize]
                .poly[j
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                ) as usize] = ((*pub_0)
                .t[i as usize]
                .poly[j
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                ) as usize] as uint64_t)
                .wrapping_add(
                    lanes_modqhat_plantard_convert(
                        con_add(
                            *m
                                .offset(
                                    i.wrapping_mul(32 as size_t).wrapping_add(j) as isize,
                                ) as uint64_t,
                            lanes_qhat,
                        ),
                    ),
                ) as int64_t as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_modqhat(
            (&raw mut (*pub_0).t as *mut LANES_Rqhat).offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_prove(
    mut out: *mut LANES_PROOF,
    mut pp: *const LANES_PP,
    mut lanes_mp_prove: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
    >,
    mut ulp: *const LANES_ULP,
    mut com_sec: *const LANES_COM_SEC,
    mut m: *const int64_t,
    m_alpha1: size_t,
    m_alpha2: size_t,
    mut ctx: *mut aes256ctr_ctx,
) {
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
    lanes_sampler_rqhat(
        (&raw mut g.poly as *mut int64_t).offset(1 as ::core::ffi::c_int as isize),
        (128 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
        ctx,
    );
    lanes_rqhat_ntt(&raw mut g);
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        j = 0 as size_t;
        while j < 128 as size_t {
            r_ntt[i as usize].poly[j as usize] = con_add(
                (*com_sec).r[i as usize].poly[j as usize] as uint64_t,
                lanes_qhat,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_ntt((&raw mut r_ntt as *mut LANES_Rqhat).offset(i as isize));
        i = i.wrapping_add(1);
    }
    lanes_rqhat_inner_product_nomodqhat_b(
        &raw mut (*out).tN as *mut LANES_Rqhat,
        &raw const *(&raw const (*pp).b as *const [LANES_Rqhat; 22])
            .offset(6 as ::core::ffi::c_int as isize) as *const LANES_Rqhat,
        &raw mut r_ntt as *mut LANES_Rqhat,
        6 as size_t,
    );
    lanes_rqhat_add(
        &raw mut (*out).tN as *mut LANES_Rqhat,
        &raw mut (*out).tN as *mut LANES_Rqhat,
        &raw mut g,
    );
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        gaussian_sampler_s2(
            &raw mut (*(&raw mut y as *mut LANES_Rqhat_16).offset(i as isize)).poly
                as *mut int16_t,
            128 as uint32_t,
            ctx,
        );
        j = 0 as size_t;
        while j < 128 as size_t {
            y_ntt[i as usize].poly[j as usize] = con_add(
                y[i as usize].poly[j as usize] as uint64_t,
                lanes_qhat,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_ntt((&raw mut y_ntt as *mut LANES_Rqhat).offset(i as isize));
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 7 as size_t {
        lanes_rqhat_inner_product_B0(
            (&raw mut (*out).w as *mut LANES_Rqhat).offset(i as isize),
            &raw const *(&raw const (*pp).B0 as *const [LANES_Rqhat; 22])
                .offset(i as isize) as *const LANES_Rqhat,
            &raw mut y_ntt as *mut LANES_Rqhat,
            i,
        );
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        lanes_rqhat_inner_product_b(
            (&raw mut b_y as *mut LANES_Rqhat).offset(i as isize),
            &raw const *(&raw const (*pp).b as *const [LANES_Rqhat; 22])
                .offset(i as isize) as *const LANES_Rqhat,
            &raw mut y_ntt as *mut LANES_Rqhat,
            i,
        );
        i = i.wrapping_add(1);
    }
    let mut mp_prove_in: LANES_MP_PROVE_IN = LANES_MP_PROVE_IN {
        m: m,
        m_alpha1: m_alpha1,
        m_alpha2: m_alpha2,
        b: &raw const (*pp).b as *const [LANES_Rqhat; 22],
        r_ntt: &raw mut r_ntt as *mut LANES_Rqhat,
        ctx: ctx,
        y_ntt: &raw mut y_ntt as *mut LANES_Rqhat,
        b_y: &raw mut b_y as *mut LANES_Rqhat,
    };
    let mut mp_prove: LANES_MP_PROOF = LANES_MP_PROOF {
        tN: (&raw mut (*out).tN as *mut LANES_Rqhat)
            .offset(1 as ::core::ffi::c_int as isize),
        alpha: &raw mut (*out).alpha as *mut LANES_Rqhat,
        v: &raw mut (*out).v,
    };
    lanes_mp_prove
        .expect(
            "non-null function pointer",
        )(
        &raw mut mp_prove as *mut ::core::ffi::c_void,
        &raw mut mp_prove_in as *const ::core::ffi::c_void,
    );
    (*out).gamma = malloc(
        (*ulp).Am.wrapping_mul(::core::mem::size_of::<int64_t>() as size_t),
    ) as *mut int64_t;
    lanes_sampler_rqhat((*out).gamma, (*ulp).Am, ctx);
    i = 0 as size_t;
    while i < (6 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
        l_phi[i as usize] = lanes_modqhat_plantard(
            con_add(
                (*(*ulp).A.offset(0 as ::core::ffi::c_int as isize))[i as usize]
                    as uint64_t,
                lanes_qhat,
            ),
            *(*out).gamma.offset(0 as ::core::ffi::c_int as isize) as uint64_t,
        ) as int64_t;
        j = 1 as size_t;
        while j < (*ulp).Am {
            l_phi[i as usize] = lanes_modqhat(
                (l_phi[i as usize] as uint64_t)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            con_add(
                                (*(*ulp).A.offset(j as isize))[i as usize] as uint64_t,
                                lanes_qhat,
                            ),
                            *(*out).gamma.offset(j as isize) as uint64_t,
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
        (*out).h.poly[i as usize] = g.poly[i as usize];
        i = i.wrapping_add(1);
    }
    u_gamma = lanes_modqhat_plantard(
        con_add(
            *(*ulp).u.offset(0 as ::core::ffi::c_int as isize) as uint64_t,
            lanes_qhat,
        ),
        *(*out).gamma.offset(0 as ::core::ffi::c_int as isize) as uint64_t,
    ) as int64_t;
    i = 1 as size_t;
    while i < (*ulp).Am {
        u_gamma = lanes_modqhat(
            (u_gamma as uint64_t)
                .wrapping_add(
                    lanes_modqhat_plantard(
                        con_add(*(*ulp).u.offset(i as isize) as uint64_t, lanes_qhat),
                        *(*out).gamma.offset(i as isize) as uint64_t,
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
                con_add(*m.offset(i as isize) as uint64_t, lanes_qhat),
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
                                *m
                                    .offset(
                                        j.wrapping_mul(32 as size_t).wrapping_add(i) as isize,
                                    ) as uint64_t,
                                lanes_qhat,
                            ),
                        ),
                    ),
                ) as int64_t as int64_t;
            j = j.wrapping_add(1);
        }
        (*out)
            .h
            .poly[i
            .wrapping_mul(
                (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
            ) as usize] = lanes_modqhat(
            (((*out)
                .h
                .poly[i
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                ) as usize] + x) as uint64_t)
                .wrapping_add(lanes_qhat)
                .wrapping_sub(u_gamma as uint64_t),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    lanes_rqhat_inner_product_nomodqhat_b(
        &raw mut (*out).v_prime,
        &raw const *(&raw const (*pp).b as *const [LANES_Rqhat; 22])
            .offset(6 as ::core::ffi::c_int as isize) as *const LANES_Rqhat,
        &raw mut y_ntt as *mut LANES_Rqhat,
        6 as size_t,
    );
    i = 0 as size_t;
    while i < 6 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            k = 0 as size_t;
            while k < (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t {
                (*out)
                    .v_prime
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                    )
                    .wrapping_add(k) as usize] = ((*out)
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
    lanes_rqhat_modqhat(&raw mut (*out).v_prime);
    lanes_sampler_c(&raw mut (*out).c, ctx);
    i = 0 as size_t;
    while i
        < (6 as ::core::ffi::c_int + 7 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int) as size_t
    {
        lanes_r_pspm(
            (&raw mut (*out).z as *mut LANES_Rqhat_16).offset(i as isize),
            &raw mut (*out).c,
            (&raw const (*com_sec).r as *const LANES_Rqhat_16).offset(i as isize),
        );
        lanes_r_add(
            (&raw mut (*out).z as *mut LANES_Rqhat_16).offset(i as isize),
            (&raw mut y as *mut LANES_Rqhat_16).offset(i as isize),
            (&raw mut (*out).z as *mut LANES_Rqhat_16).offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
}
static mut z_norm2_bound: uint64_t = 403616040 as uint64_t;
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_ver(
    mut pp: *const LANES_PP,
    mut lanes_mp_ver: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
    mut ulp: *const LANES_ULP,
    mut com_pub: *const LANES_COM_PUB,
    mut pi: *const LANES_PROOF,
    m_alpha1: size_t,
    m_alpha2: size_t,
) -> ::core::ffi::c_int {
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
                += ((*pi).z[i as usize].poly[j as usize] as ::core::ffi::c_int
                    * (*pi).z[i as usize].poly[j as usize] as ::core::ffi::c_int)
                    as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    if z_norm2 as uint64_t >= z_norm2_bound {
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
                (*pi).z[i as usize].poly[j as usize] as uint64_t,
                lanes_qhat,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        lanes_rqhat_ntt((&raw mut z_ntt as *mut LANES_Rqhat).offset(i as isize));
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 128 as size_t {
        c_ntt.poly[i as usize] = con_add(
            (*pi).c.poly[i as usize] as uint64_t,
            lanes_qhat,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    lanes_rqhat_ntt(&raw mut c_ntt);
    i = 0 as size_t;
    while i < 7 as size_t {
        lanes_rqhat_inner_product_B0(
            &raw mut B0z,
            &raw const *(&raw const (*pp).B0 as *const [LANES_Rqhat; 22])
                .offset(i as isize) as *const LANES_Rqhat,
            &raw mut z_ntt as *mut LANES_Rqhat,
            i,
        );
        lanes_rqhat_mul(
            &raw mut buf,
            &raw mut c_ntt,
            (&raw const (*com_pub).t0 as *const LANES_Rqhat).offset(i as isize),
        );
        lanes_rqhat_add(
            &raw mut buf,
            (&raw const (*pi).w as *const LANES_Rqhat).offset(i as isize),
            &raw mut buf,
        );
        if check_rqhat_equal(&raw mut B0z, &raw mut buf) == 0 {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 6 as size_t {
        lanes_rqhat_inner_product_b(
            (&raw mut b_z as *mut LANES_Rqhat).offset(i as isize),
            &raw const *(&raw const (*pp).b as *const [LANES_Rqhat; 22])
                .offset(i as isize) as *const LANES_Rqhat,
            &raw mut z_ntt as *mut LANES_Rqhat,
            i,
        );
        i = i.wrapping_add(1);
    }
    let mut mp_ver: LANES_MP_VER = LANES_MP_VER {
        t: &raw const (*com_pub).t as *const LANES_Rqhat,
        tN: (&raw const (*pi).tN as *const LANES_Rqhat)
            .offset(1 as ::core::ffi::c_int as isize),
        alpha: &raw const (*pi).alpha as *const LANES_Rqhat,
        v: &raw const (*pi).v,
        m_alpha1: m_alpha1,
        m_alpha2: m_alpha2,
        c_ntt: &raw mut c_ntt,
        z_ntt: &raw mut z_ntt as *mut LANES_Rqhat,
        b: &raw const (*pp).b as *const [LANES_Rqhat; 22],
        b_z: &raw mut b_z as *mut LANES_Rqhat,
    };
    if lanes_mp_ver
        .expect(
            "non-null function pointer",
        )(&raw mut mp_ver as *const ::core::ffi::c_void) == 0
    {
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as size_t;
    while i < 128 as size_t {
        h_intt.poly[i as usize] = (*pi).h.poly[i as usize];
        i = i.wrapping_add(1);
    }
    lanes_rqhat_intt(&raw mut h_intt);
    if h_intt.poly[0 as ::core::ffi::c_int as usize] != 0 {
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as size_t;
    while i < (6 as ::core::ffi::c_int * 32 as ::core::ffi::c_int) as size_t {
        l_phi[i as usize] = lanes_modqhat_plantard(
            con_add(
                (*(*ulp).A.offset(0 as ::core::ffi::c_int as isize))[i as usize]
                    as uint64_t,
                lanes_qhat,
            ),
            *(*pi).gamma.offset(0 as ::core::ffi::c_int as isize) as uint64_t,
        ) as int64_t;
        j = 1 as size_t;
        while j < (*ulp).Am {
            l_phi[i as usize] = lanes_modqhat(
                (l_phi[i as usize] as uint64_t)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            con_add(
                                (*(*ulp).A.offset(j as isize))[i as usize] as uint64_t,
                                lanes_qhat,
                            ),
                            *(*pi).gamma.offset(j as isize) as uint64_t,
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
            *(*ulp).u.offset(0 as ::core::ffi::c_int as isize) as uint64_t,
            lanes_qhat,
        ),
        *(*pi).gamma.offset(0 as ::core::ffi::c_int as isize) as uint64_t,
    ) as int64_t;
    i = 1 as size_t;
    while i < (*ulp).Am {
        u_gamma = lanes_modqhat(
            (u_gamma as uint64_t)
                .wrapping_add(
                    lanes_modqhat_plantard(
                        con_add(*(*ulp).u.offset(i as isize) as uint64_t, lanes_qhat),
                        *(*pi).gamma.offset(i as isize) as uint64_t,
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
            ) as usize] = lanes_qhat.wrapping_sub(u_gamma as uint64_t) as int64_t;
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
                            (*com_pub)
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
    lanes_rqhat_inner_product_nomodqhat_b(
        &raw mut v_prime_lhs,
        &raw const *(&raw const (*pp).b as *const [LANES_Rqhat; 22])
            .offset(6 as ::core::ffi::c_int as isize) as *const LANES_Rqhat,
        &raw mut z_ntt as *mut LANES_Rqhat,
        6 as size_t,
    );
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
    lanes_rqhat_modqhat(&raw mut v_prime_lhs);
    i = 0 as size_t;
    while i < 128 as size_t {
        v_prime_rhs.poly[i as usize] = lanes_modqhat(
            ((tau.poly[i as usize]
                + (*pi).tN[0 as ::core::ffi::c_int as usize].poly[i as usize])
                as uint64_t)
                .wrapping_add(lanes_qhat)
                .wrapping_sub((*pi).h.poly[i as usize] as uint64_t),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    lanes_rqhat_mul(&raw mut v_prime_rhs, &raw mut c_ntt, &raw mut v_prime_rhs);
    lanes_rqhat_add(
        &raw mut v_prime_rhs,
        &raw const (*pi).v_prime,
        &raw mut v_prime_rhs,
    );
    if check_rqhat_equal(&raw mut v_prime_lhs, &raw mut v_prime_rhs) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
