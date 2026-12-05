#[cfg(target_arch = "aarch64")]
pub use ::core::arch::aarch64::int64x2_t as __m128i;
#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::__m128i;
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::__m128i;
unsafe extern "C" {
    fn lanes_plus_rq_crt_sub_nomodq(
        out: *mut LANES_PLUS_Rq_CRT,
        a: *const LANES_PLUS_Rq_CRT,
        b: *const LANES_PLUS_Rq_CRT,
    );
    fn lanes_plus_rq_crt_inner_product_nomodq(
        out: *mut LANES_PLUS_Rq_CRT,
        a: *const LANES_PLUS_Rq_CRT,
        b: *const LANES_PLUS_Rq_CRT,
        len: size_t,
    );
    fn lanes_plus_rq_to_crt(out: *mut LANES_PLUS_Rq_CRT, in_0: *const LANES_PLUS_Rq);
    fn lanes_plus_crt_to_rq(out: *mut LANES_PLUS_Rq, in_0: *const LANES_PLUS_Rq_CRT);
    fn lanes_plus_rounding_mulq0_to_crt(
        out: *mut LANES_PLUS_Rq_CRT,
        in_0: *const LANES_PLUS_Rq,
    );
    fn lanes_plus_gen(pp: *mut LANES_PLUS_PP, ctx: *mut aes256ctr_ctx);
    fn lanes_plus_com(
        pub_0: *mut LANES_PLUS_COM_PUB,
        sec: *mut LANES_PLUS_COM_SEC,
        pp: *const LANES_PLUS_PP,
        ctx: *mut aes256ctr_ctx,
    );
    fn lanes_plus_prove(
        out: *mut LANES_PLUS_PROOF,
        pp: *const LANES_PLUS_PP,
        mp_prove: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_void,
            ) -> (),
        >,
        ulp: *const LANES_PLUS_ULP,
        com_pub: *const LANES_PLUS_COM_PUB,
        com_sec: *const LANES_PLUS_COM_SEC,
        ctx: *mut aes256ctr_ctx,
        rho: *mut LANES_PLUS_RHO,
    );
    fn lanes_plus_ver(
        pp: *const LANES_PLUS_PP,
        mp_ver: Option<
            unsafe extern "C" fn(*const ::core::ffi::c_void) -> ::core::ffi::c_int,
        >,
        ulp: *const LANES_PLUS_ULP,
        com_pub: *const LANES_PLUS_COM_PUB,
        in_0: *const LANES_PLUS_PROOF,
        rho: *mut LANES_PLUS_RHO,
    ) -> ::core::ffi::c_int;
    fn lanes_mp_prove(
        mp_out: *mut ::core::ffi::c_void,
        mp_in: *const ::core::ffi::c_void,
    );
    fn lanes_mp_ver(mp: *const ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn malloc(_: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
}
pub type size_t = usize;
pub type int8_t = i8;
pub type int16_t = i16;
pub type int32_t = i32;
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
pub struct LANES_PLUS_Rq {
    pub poly: [int64_t; 32],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PLUS_Rq_CRT {
    pub poly_q0: [int32_t; 32],
    pub poly_p: [int64_t; 32],
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PLUS_PROOF {
    pub lanes_proof: LANES_PROOF,
    pub c: LANES_PLUS_Rq,
    pub z: *mut LANES_PLUS_Rq,
    pub f: LANES_PLUS_Rq,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PLUS_RHO {
    pub rho: *mut ::core::ffi::c_uchar,
    pub rho_len: size_t,
    pub extra: *const ::core::ffi::c_void,
    pub callback: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
    >,
}
pub type R_PP = LANES_PLUS_PP;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct R_ULP {
    pub B_crt: *const LANES_PLUS_Rq_CRT,
    pub v: *const LANES_PLUS_Rq,
    pub dim: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct R_PROOF {
    pub t: LANES_PLUS_COM_PUB,
    pub pi: LANES_PLUS_PROOF,
}
#[inline]
unsafe extern "C" fn ct_neq(x: uint64_t, y: uint64_t) -> uint64_t {
    return x.wrapping_sub(y) | y.wrapping_sub(x);
}
static mut lanes_plus_q0: uint64_t = 61 as uint64_t;
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_gen(mut pp: *mut R_PP, mut ctx: *mut aes256ctr_ctx) {
    lanes_plus_gen(pp as *mut LANES_PLUS_PP, ctx);
}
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
static mut g: [int8_t; 4] = [
    1 as ::core::ffi::c_int as int8_t,
    3 as ::core::ffi::c_int as int8_t,
    9 as ::core::ffi::c_int as int8_t,
    17 as ::core::ffi::c_int as int8_t,
];
unsafe extern "C" fn set_lanes_plus_ulp(
    mut B_crt: *mut LANES_PLUS_Rq_CRT,
    mut t_crt: *mut LANES_PLUS_Rq_CRT,
    mut G1: *mut [int64_t; 32],
    mut G2: *mut [int64_t; 128],
    mut v: *const LANES_PLUS_Rq,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    (*B_crt).poly_q0[0 as ::core::ffi::c_int as usize] = 60 as ::core::ffi::c_int
        as int32_t;
    (*B_crt).poly_p[0 as ::core::ffi::c_int as usize] = 773725730 as int64_t;
    i = 1 as size_t;
    while i < 32 as size_t {
        (*B_crt).poly_q0[i as usize] = 0 as ::core::ffi::c_int as int32_t;
        (*B_crt).poly_p[i as usize] = 0 as int64_t;
        i = i.wrapping_add(1);
    }
    lanes_plus_rounding_mulq0_to_crt(t_crt, v);
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            (*G1.offset(i as isize))[j as usize] = 0 as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        (*G1.offset(i as isize))[i as usize] = 1 as int64_t;
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < (32 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as size_t {
            (*G2.offset(i as isize))[j as usize] = 0 as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        j = 0 as size_t;
        while j < 4 as size_t {
            (*G2
                .offset(
                    i as isize,
                ))[(4 as size_t).wrapping_mul(i).wrapping_add(j) as usize] = g[j
                as usize] as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_prove(
    mut out: *mut R_PROOF,
    mut pp: *const R_PP,
    mut ulp: *const R_ULP,
    mut s: *const LANES_PLUS_Rq,
    mut ctx: *mut aes256ctr_ctx,
    mut rho: *mut LANES_PLUS_RHO,
) {
    let mut e: LANES_PLUS_Rq = LANES_PLUS_Rq { poly: [0; 32] };
    let mut e_crt: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut s_crt: *mut LANES_PLUS_Rq_CRT = ::core::ptr::null_mut::<LANES_PLUS_Rq_CRT>();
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
    s_crt = malloc(
        (*ulp).dim.wrapping_mul(::core::mem::size_of::<LANES_PLUS_Rq_CRT>() as size_t),
    ) as *mut LANES_PLUS_Rq_CRT;
    i = 0 as size_t;
    while i < (*ulp).dim {
        lanes_plus_rq_to_crt(s_crt.offset(i as isize), s.offset(i as isize));
        i = i.wrapping_add(1);
    }
    lanes_plus_rq_crt_inner_product_nomodq(
        &raw mut e_crt,
        (*ulp).B_crt,
        s_crt,
        (*ulp).dim,
    );
    free(s_crt as *mut ::core::ffi::c_void);
    set_lanes_plus_ulp(
        &raw mut neg_I_crt,
        &raw mut q0_v_crt,
        &raw mut I_d as *mut [int64_t; 32],
        &raw mut G as *mut [int64_t; 128],
        (*ulp).v,
    );
    lanes_plus_rq_crt_sub_nomodq(&raw mut e_crt, &raw mut e_crt, &raw mut q0_v_crt);
    lanes_plus_crt_to_rq(&raw mut e, &raw mut e_crt);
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
        m: &raw mut e,
        r: s,
        v: &raw mut b as *mut int64_t,
        u: LANES_PLUS_Rq { poly: [0; 32] },
    };
    lanes_plus_com(
        &raw mut (*out).t,
        &raw mut lanes_plus_com_sec,
        pp as *const LANES_PLUS_PP,
        ctx,
    );
    let mut lanes_plus_ulp: LANES_PLUS_ULP = LANES_PLUS_ULP {
        A_crt: (*ulp).B_crt,
        B_crt: &raw mut neg_I_crt,
        t_crt: &raw mut q0_v_crt,
        G1: &raw mut I_d as *mut [int64_t; 32] as *const [int64_t; 32],
        G2: &raw mut G as *mut [int64_t; 128] as *const [int64_t; 128],
        dim_r: (*ulp).dim,
    };
    lanes_plus_prove(
        &raw mut (*out).pi,
        pp as *const LANES_PLUS_PP,
        Some(
            lanes_mp_prove
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> (),
        ),
        &raw mut lanes_plus_ulp,
        &raw mut (*out).t,
        &raw mut lanes_plus_com_sec,
        ctx,
        rho,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_ver(
    mut pp: *const R_PP,
    mut ulp: *const R_ULP,
    mut in_0: *const R_PROOF,
    mut rho: *mut LANES_PLUS_RHO,
) -> ::core::ffi::c_int {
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
    set_lanes_plus_ulp(
        &raw mut neg_I_crt,
        &raw mut q0_v_crt,
        &raw mut I_d as *mut [int64_t; 32],
        &raw mut G as *mut [int64_t; 128],
        (*ulp).v,
    );
    let mut lanes_plus_ulp: LANES_PLUS_ULP = LANES_PLUS_ULP {
        A_crt: (*ulp).B_crt,
        B_crt: &raw mut neg_I_crt,
        t_crt: &raw mut q0_v_crt,
        G1: &raw mut I_d as *mut [int64_t; 32] as *const [int64_t; 32],
        G2: &raw mut G as *mut [int64_t; 128] as *const [int64_t; 128],
        dim_r: (*ulp).dim,
    };
    return lanes_plus_ver(
        pp as *const LANES_PLUS_PP,
        Some(
            lanes_mp_ver
                as unsafe extern "C" fn(*const ::core::ffi::c_void) -> ::core::ffi::c_int,
        ),
        &raw mut lanes_plus_ulp,
        &raw const (*in_0).t,
        &raw const (*in_0).pi,
        rho,
    );
}
