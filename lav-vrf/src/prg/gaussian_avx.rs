use crate::prg::aes256ctr::Aes256Ctr;

#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, __m128d, __m256i, __m256d, _mm_add_epi64, _mm_storel_epi64, _mm_setzero_pd,
    _mm_castsi128_pd, _mm_castpd_si128, _mm_cvtpd_epi32, _mm_set_sd, _mm_set_epi64x,
    _mm_slli_epi64, _mm_floor_pd,
    _mm_add_sd, _mm_mul_sd, _mm_sub_sd, _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd,
    _mm256_fmadd_pd, _mm256_floor_pd, _mm256_castpd_si256, _mm256_castsi256_pd,
    _mm256_add_epi64, _mm256_sub_epi64, _mm256_cmpeq_epi64, _mm256_and_si256,
    _mm256_or_si256, _mm256_mul_epu32, _mm256_sllv_epi64, _mm256_set_epi64x,
    _mm256_slli_epi64, _mm256_srli_epi64, _mm256_setzero_si256, _mm256_loadu_si256,
    _mm256_storeu_si256, _mm256_setzero_pd, _mm_setzero_si128,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, __m128d, __m256i, __m256d, _mm_add_epi64, _mm_storel_epi64, _mm_setzero_pd,
    _mm_castsi128_pd, _mm_castpd_si128, _mm_cvtpd_epi32, _mm_set_sd,
    _mm_set_epi64x, _mm_slli_epi64, _mm_floor_pd, _mm_add_sd, _mm_mul_sd, _mm_sub_sd,
    _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd, _mm256_fmadd_pd, _mm256_floor_pd,
    _mm256_castpd_si256, _mm256_castsi256_pd, _mm256_add_epi64, _mm256_sub_epi64,
    _mm256_cmpeq_epi64, _mm256_and_si256, _mm256_or_si256, _mm256_mul_epu32,
    _mm256_sllv_epi64, _mm256_set_epi64x, _mm256_slli_epi64, _mm256_srli_epi64,
    _mm256_setzero_si256, _mm256_loadu_si256, _mm256_storeu_si256, _mm256_setzero_pd,
    _mm_setzero_si128,
};
pub type size_t = usize;
pub type uint8_t = u8;
pub type int16_t = i16;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type int64_t = i64;
pub type uint64_t = u64;
#[inline]
fn con_sub(x: uint64_t, q: uint64_t) -> uint64_t {
    return x
        .wrapping_sub(
            (1 as uint64_t ^ x.wrapping_sub(q) >> 63 as ::core::ffi::c_int)
                .wrapping_neg() & q,
        );
}
static V_CDT: [[__m256i; 2]; 9] = unsafe { [
    [
        ::core::mem::transmute([
            2200310400551559144_i64,
            2200310400551559144_i64,
            2200310400551559144_i64,
            2200310400551559144_i64,
        ]),
        ::core::mem::transmute([
            3327841033070651387_i64,
            3327841033070651387_i64,
            3327841033070651387_i64,
            3327841033070651387_i64,
        ]),
    ],
    [
        ::core::mem::transmute([
            7912151619254726620_i64,
            7912151619254726620_i64,
            7912151619254726620_i64,
            7912151619254726620_i64,
        ]),
        ::core::mem::transmute([
            380075531178589176_i64,
            380075531178589176_i64,
            380075531178589176_i64,
            380075531178589176_i64,
        ]),
    ],
    [
        ::core::mem::transmute([
            5167367257772081627_i64,
            5167367257772081627_i64,
            5167367257772081627_i64,
            5167367257772081627_i64,
        ]),
        ::core::mem::transmute([
            11604843442081400_i64,
            11604843442081400_i64,
            11604843442081400_i64,
            11604843442081400_i64,
        ]),
    ],
    [
        ::core::mem::transmute([
            5081592746475748971_i64,
            5081592746475748971_i64,
            5081592746475748971_i64,
            5081592746475748971_i64,
        ]),
        ::core::mem::transmute([
            90134450315532_i64,
            90134450315532_i64,
            90134450315532_i64,
            90134450315532_i64,
        ]),
    ],
    [
        ::core::mem::transmute([
            6522074513864805092_i64,
            6522074513864805092_i64,
            6522074513864805092_i64,
            6522074513864805092_i64,
        ]),
        ::core::mem::transmute([
            175786317361_i64,
            175786317361_i64,
            175786317361_i64,
            175786317361_i64,
        ]),
    ],
    [
        ::core::mem::transmute([
            2579734681240182346_i64,
            2579734681240182346_i64,
            2579734681240182346_i64,
            2579734681240182346_i64,
        ]),
        ::core::mem::transmute([
            85801740 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            85801740 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            85801740 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            85801740 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        ]),
    ],
    [
        ::core::mem::transmute([
            8175784047440310133_i64,
            8175784047440310133_i64,
            8175784047440310133_i64,
            8175784047440310133_i64,
        ]),
        ::core::mem::transmute([
            10472 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            10472 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            10472 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            10472 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        ]),
    ],
    [
        ::core::mem::transmute([
            2947787991558061753_i64,
            2947787991558061753_i64,
            2947787991558061753_i64,
            2947787991558061753_i64,
        ]),
        ::core::mem::transmute([
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        ]),
    ],
    [
        ::core::mem::transmute([
            22489665999543_i64,
            22489665999543_i64,
            22489665999543_i64,
            22489665999543_i64,
        ]),
        ::core::mem::transmute([
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        ]),
    ],
] };
static V_CDT_LOW_MASK: __m256i = unsafe {
    ::core::mem::transmute([
        0x7fffffffffffffff_i64,
        0x7fffffffffffffff_i64,
        0x7fffffffffffffff_i64,
        0x7fffffffffffffff_i64,
    ])
};
static V_K_S1: __m256i = unsafe {
    ::core::mem::transmute([
        7 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        7 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        7 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        7 as ::core::ffi::c_int as ::core::ffi::c_longlong,
    ])
};
static V_K_S2: __m256i = unsafe {
    ::core::mem::transmute([
        308 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        308 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        308 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        308 as ::core::ffi::c_int as ::core::ffi::c_longlong,
    ])
};
static V_K_PHIETA_M: __m256i = unsafe {
    ::core::mem::transmute([
        1227652 as ::core::ffi::c_longlong,
        1227652 as ::core::ffi::c_longlong,
        1227652 as ::core::ffi::c_longlong,
        1227652 as ::core::ffi::c_longlong,
    ])
};
static V_K_PHIETA: __m256i = unsafe {
    ::core::mem::transmute([
        258812 as ::core::ffi::c_longlong,
        258812 as ::core::ffi::c_longlong,
        258812 as ::core::ffi::c_longlong,
        258812 as ::core::ffi::c_longlong,
    ])
};
static EXP_COFF: [__m256i; 10] = unsafe {
    [
        ::core::mem::transmute([
            0x3e833b70ffa2c5d4_i64,
            0x3e833b70ffa2c5d4_i64,
            0x3e833b70ffa2c5d4_i64,
            0x3e833b70ffa2c5d4_i64,
        ]),
        ::core::mem::transmute([
            0x3eb4a480fda7e6e1_i64,
            0x3eb4a480fda7e6e1_i64,
            0x3eb4a480fda7e6e1_i64,
            0x3eb4a480fda7e6e1_i64,
        ]),
        ::core::mem::transmute([
            0x3ef01b254493363f_i64,
            0x3ef01b254493363f_i64,
            0x3ef01b254493363f_i64,
            0x3ef01b254493363f_i64,
        ]),
        ::core::mem::transmute([
            0x3f242e0e0aa273cc_i64,
            0x3f242e0e0aa273cc_i64,
            0x3f242e0e0aa273cc_i64,
            0x3f242e0e0aa273cc_i64,
        ]),
        ::core::mem::transmute([
            0x3f55d8a2334ed31b_i64,
            0x3f55d8a2334ed31b_i64,
            0x3f55d8a2334ed31b_i64,
            0x3f55d8a2334ed31b_i64,
        ]),
        ::core::mem::transmute([
            0x3f83b2aa56db0f1a_i64,
            0x3f83b2aa56db0f1a_i64,
            0x3f83b2aa56db0f1a_i64,
            0x3f83b2aa56db0f1a_i64,
        ]),
        ::core::mem::transmute([
            0x3fac6b08e11fc57e_i64,
            0x3fac6b08e11fc57e_i64,
            0x3fac6b08e11fc57e_i64,
            0x3fac6b08e11fc57e_i64,
        ]),
        ::core::mem::transmute([
            0x3fcebfbdff556072_i64,
            0x3fcebfbdff556072_i64,
            0x3fcebfbdff556072_i64,
            0x3fcebfbdff556072_i64,
        ]),
        ::core::mem::transmute([
            0x3fe62e42fefa7fe6_i64,
            0x3fe62e42fefa7fe6_i64,
            0x3fe62e42fefa7fe6_i64,
            0x3fe62e42fefa7fe6_i64,
        ]),
        ::core::mem::transmute([
            0x3ff0000000000000_i64,
            0x3ff0000000000000_i64,
            0x3ff0000000000000_i64,
            0x3ff0000000000000_i64,
        ]),
    ]
};
static V_INT64_DOUBLE: __m256d = unsafe {
    ::core::mem::transmute([
        0x10000000000000_i64 as ::core::ffi::c_double,
        0x10000000000000_i64 as ::core::ffi::c_double,
        0x10000000000000_i64 as ::core::ffi::c_double,
        0x10000000000000_i64 as ::core::ffi::c_double,
    ])
};
static V_DOUBLE_INT64: __m256d = unsafe {
    ::core::mem::transmute([
        0x18000000000000_i64 as ::core::ffi::c_double,
        0x18000000000000_i64 as ::core::ffi::c_double,
        0x18000000000000_i64 as ::core::ffi::c_double,
        0x18000000000000_i64 as ::core::ffi::c_double,
    ])
};
static V_EXP_MANTISSA_MASK: __m256i = unsafe {
    ::core::mem::transmute([
        ((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong,
        ((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong,
        ((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong,
        ((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong,
    ])
};
static V_RES_MANTISSA: __m256i = unsafe {
    ::core::mem::transmute([
        (1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
    ])
};
static V_RES_EXPONENT: __m256i = unsafe {
    ::core::mem::transmute([
        (8 as ::core::ffi::c_int * 9 as ::core::ffi::c_int
            - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_longlong,
        (8 as ::core::ffi::c_int * 9 as ::core::ffi::c_int
            - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_longlong,
        (8 as ::core::ffi::c_int * 9 as ::core::ffi::c_int
            - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_longlong,
        (8 as ::core::ffi::c_int * 9 as ::core::ffi::c_int
            - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_longlong,
    ])
};
static V_R_MANTISSA_MASK: __m256i = unsafe {
    ::core::mem::transmute([
        ((1 as ::core::ffi::c_longlong)
            << 52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong,
        ((1 as ::core::ffi::c_longlong)
            << 52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong,
        ((1 as ::core::ffi::c_longlong)
            << 52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong,
        ((1 as ::core::ffi::c_longlong)
            << 52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong,
    ])
};
static V_1: __m256i = unsafe {
    ::core::mem::transmute([
        1 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        1 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        1 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        1 as ::core::ffi::c_int as ::core::ffi::c_longlong,
    ])
};
static V_DOUBLE_ONE: __m256i = unsafe {
    ::core::mem::transmute([
        (1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
    ])
};
static V_K_S1_2_INV: __m256d = unsafe {
    ::core::mem::transmute([
        -1.0f64
            / (7 as ::core::ffi::c_int * 7 as ::core::ffi::c_int)
                as ::core::ffi::c_double,
        -1.0f64
            / (7 as ::core::ffi::c_int * 7 as ::core::ffi::c_int)
                as ::core::ffi::c_double,
        -1.0f64
            / (7 as ::core::ffi::c_int * 7 as ::core::ffi::c_int)
                as ::core::ffi::c_double,
        -1.0f64
            / (7 as ::core::ffi::c_int * 7 as ::core::ffi::c_int)
                as ::core::ffi::c_double,
    ])
};
static V_K_S2_2_INV: __m256d = unsafe {
    ::core::mem::transmute([
        -1.0f64
            / (308 as ::core::ffi::c_int * 308 as ::core::ffi::c_int)
                as ::core::ffi::c_double,
        -1.0f64
            / (308 as ::core::ffi::c_int * 308 as ::core::ffi::c_int)
                as ::core::ffi::c_double,
        -1.0f64
            / (308 as ::core::ffi::c_int * 308 as ::core::ffi::c_int)
                as ::core::ffi::c_double,
        -1.0f64
            / (308 as ::core::ffi::c_int * 308 as ::core::ffi::c_int)
                as ::core::ffi::c_double,
    ])
};
static V_K_PHIETA_M_2_INV: __m256d = unsafe {
    ::core::mem::transmute([
        -1.0f64
            / (1227652 as ::core::ffi::c_longlong * 1227652 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double,
        -1.0f64
            / (1227652 as ::core::ffi::c_longlong * 1227652 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double,
        -1.0f64
            / (1227652 as ::core::ffi::c_longlong * 1227652 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double,
        -1.0f64
            / (1227652 as ::core::ffi::c_longlong * 1227652 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double,
    ])
};
static V_K_PHIETA_2_INV: __m256d = unsafe {
    ::core::mem::transmute([
        -1.0f64
            / (258812 as ::core::ffi::c_longlong * 258812 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double,
        -1.0f64
            / (258812 as ::core::ffi::c_longlong * 258812 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double,
        -1.0f64
            / (258812 as ::core::ffi::c_longlong * 258812 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double,
        -1.0f64
            / (258812 as ::core::ffi::c_longlong * 258812 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double,
    ])
};
static REJ_V_K_PHIETA_M_2_INV: __m128d = unsafe {
    ::core::mem::transmute([
        -(-1.0f64
            / (1227652 as ::core::ffi::c_longlong * 1227652 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double),
        0 as ::core::ffi::c_int as ::core::ffi::c_double,
    ])
};
static REJ_V_K_PHIETA_2_INV: __m128d = unsafe {
    ::core::mem::transmute([
        -(-1.0f64
            / (258812 as ::core::ffi::c_longlong * 258812 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double),
        0 as ::core::ffi::c_int as ::core::ffi::c_double,
    ])
};
static REJ_V_MU: __m128d = unsafe {
    ::core::mem::transmute([
        (12.0f64 / 12 as ::core::ffi::c_int as ::core::ffi::c_double
            + 1.0f64
                / (2.0f64 * 12 as ::core::ffi::c_int as ::core::ffi::c_double
                    * 12 as ::core::ffi::c_int as ::core::ffi::c_double))
            / 0.6931471805599453f64,
        0 as ::core::ffi::c_int as ::core::ffi::c_double,
    ])
};
#[inline]
#[target_feature(enable = "avx2,fma")]
unsafe fn cdt_sampler(r: &[u8; 64]) -> __m256i {
    let mut x: __m256i = _mm256_setzero_si256();
    let mut r1_lt_cdt0: __m256i = _mm256_setzero_si256();
    let mut r2_lt_cdt1: __m256i = _mm256_setzero_si256();
    let mut r2_eq_cdt1: __m256i = _mm256_setzero_si256();
    let mut b: __m256i = _mm256_setzero_si256();
    let mut i: uint32_t = 0;
    // SAFETY: each half of the 64-byte input holds one unaligned SIMD load.
    let r1 = unsafe { _mm256_loadu_si256(r.as_ptr().cast()) };
    let r2 = unsafe { _mm256_loadu_si256(r[32..].as_ptr().cast()) };
    let r1 = _mm256_and_si256(r1, V_CDT_LOW_MASK);
    let r2 = _mm256_and_si256(r2, V_CDT_LOW_MASK);
    i = 0 as uint32_t;
    while i < 9 as uint32_t {
        r1_lt_cdt0 = _mm256_sub_epi64(
            r1,
            V_CDT[i as usize][0 as ::core::ffi::c_int as usize],
        );
        r2_lt_cdt1 = _mm256_sub_epi64(
            r2,
            V_CDT[i as usize][1 as ::core::ffi::c_int as usize],
        );
        r2_eq_cdt1 = _mm256_cmpeq_epi64(
            r2,
            V_CDT[i as usize][1 as ::core::ffi::c_int as usize],
        );
        b = _mm256_and_si256(r1_lt_cdt0, r2_eq_cdt1);
        b = _mm256_or_si256(b, r2_lt_cdt1);
        b = _mm256_srli_epi64(b, 63 as ::core::ffi::c_int);
        x = _mm256_add_epi64(x, b);
        i = i.wrapping_add(1);
    }
    return x;
}
#[inline]
#[target_feature(enable = "avx2,fma")]
unsafe fn bernoulli_sampler(
    mut x: __m256i,
    r: &[u8; 36],
    v_k_2_inv: __m256d,
) -> __m256i {
    let mut vx: __m256d = _mm256_setzero_pd();
    let mut vx_1: __m256d = _mm256_setzero_pd();
    let mut vx_2: __m256d = _mm256_setzero_pd();
    let mut vsum: __m256d = _mm256_setzero_pd();
    let mut vt: __m256i = _mm256_setzero_si256();
    let mut k: __m256i = _mm256_setzero_si256();
    let mut vres: __m256i = _mm256_setzero_si256();
    let mut vres_mantissa: __m256i = _mm256_setzero_si256();
    let mut vres_exponent: __m256i = _mm256_setzero_si256();
    let mut vr_mantissa: __m256i = _mm256_setzero_si256();
    let mut vr_exponent: __m256i = _mm256_setzero_si256();
    let mut vr_exponent2: __m256i = _mm256_setzero_si256();
    let mut vres_eq_1: __m256i = _mm256_setzero_si256();
    let mut vr_lt_vres_mantissa: __m256i = _mm256_setzero_si256();
    let mut vr_lt_vres_exponent: __m256i = _mm256_setzero_si256();
    x = _mm256_or_si256(x, _mm256_castpd_si256(V_INT64_DOUBLE));
    vx = _mm256_sub_pd(_mm256_castsi256_pd(x), V_INT64_DOUBLE);
    vx = _mm256_mul_pd(vx, v_k_2_inv);
    vx_1 = _mm256_floor_pd(vx);
    vx_2 = _mm256_add_pd(vx_1, V_DOUBLE_INT64);
    vt = _mm256_sub_epi64(
        _mm256_castpd_si256(vx_2),
        _mm256_castpd_si256(V_DOUBLE_INT64),
    );
    vt = _mm256_slli_epi64(vt, 52 as ::core::ffi::c_int);
    vx_2 = _mm256_sub_pd(vx, vx_1);
    vsum = _mm256_fmadd_pd(
        _mm256_castsi256_pd(EXP_COFF[0 as ::core::ffi::c_int as usize]),
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[1 as ::core::ffi::c_int as usize]),
    );
    vsum = _mm256_fmadd_pd(
        vsum,
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[2 as ::core::ffi::c_int as usize]),
    );
    vsum = _mm256_fmadd_pd(
        vsum,
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[3 as ::core::ffi::c_int as usize]),
    );
    vsum = _mm256_fmadd_pd(
        vsum,
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[4 as ::core::ffi::c_int as usize]),
    );
    vsum = _mm256_fmadd_pd(
        vsum,
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[5 as ::core::ffi::c_int as usize]),
    );
    vsum = _mm256_fmadd_pd(
        vsum,
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[6 as ::core::ffi::c_int as usize]),
    );
    vsum = _mm256_fmadd_pd(
        vsum,
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[7 as ::core::ffi::c_int as usize]),
    );
    vsum = _mm256_fmadd_pd(
        vsum,
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[8 as ::core::ffi::c_int as usize]),
    );
    vsum = _mm256_fmadd_pd(
        vsum,
        vx_2,
        _mm256_castsi256_pd(EXP_COFF[9 as ::core::ffi::c_int as usize]),
    );
    vres = _mm256_add_epi64(vt, _mm256_castpd_si256(vsum));
    vres_mantissa = _mm256_and_si256(vres, V_EXP_MANTISSA_MASK);
    vres_mantissa = _mm256_or_si256(vres_mantissa, V_RES_MANTISSA);
    vres_exponent = _mm256_srli_epi64(vres, 52 as ::core::ffi::c_int);
    vres_exponent = _mm256_add_epi64(vres_exponent, V_RES_EXPONENT);
    vres_exponent = _mm256_sllv_epi64(V_1, vres_exponent);
    // SAFETY: the first 32 of the 36 input bytes hold the four mantissas.
    vr_mantissa = unsafe { _mm256_loadu_si256(r.as_ptr().cast()) };
    vr_exponent = _mm256_srli_epi64(
        vr_mantissa,
        52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
    );
    vr_mantissa = _mm256_and_si256(vr_mantissa, V_R_MANTISSA_MASK);
    vr_exponent2 = _mm256_set_epi64x(
        r[35] as ::core::ffi::c_longlong,
        r[34] as ::core::ffi::c_longlong,
        r[33] as ::core::ffi::c_longlong,
        r[32] as ::core::ffi::c_longlong,
    );
    vr_exponent2 = _mm256_slli_epi64(
        vr_exponent2,
        64 as ::core::ffi::c_int - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
    );
    vr_exponent = _mm256_or_si256(vr_exponent, vr_exponent2);
    vres_eq_1 = _mm256_cmpeq_epi64(vres, V_DOUBLE_ONE);
    vr_lt_vres_mantissa = _mm256_sub_epi64(vr_mantissa, vres_mantissa);
    vr_lt_vres_exponent = _mm256_sub_epi64(vr_exponent, vres_exponent);
    k = _mm256_and_si256(vr_lt_vres_mantissa, vr_lt_vres_exponent);
    k = _mm256_or_si256(k, vres_eq_1);
    k
}
#[inline]
fn mod7(a: u64) -> u64 {
    let c = (a as u16).wrapping_mul(9363);
    u64::from((((c >> 8) + 1) * 7) >> 8)
}

#[inline]
fn barrett(x: u64, b: u64, shift: usize, q: u64) -> u64 {
    con_sub(x.wrapping_sub((x.wrapping_mul(b) >> shift).wrapping_mul(q)), q)
}

fn uniform_samples_and_signs<const WIDTH: usize>(
    bytes: &[u8],
    uniform_words: usize,
    limit: u64,
    reduce: impl Fn(u64) -> u64,
) -> Option<([u64; 8], u8)> {
    let (draws, tail) = bytes.split_at(uniform_words * WIDTH);
    let mut draws = draws.chunks_exact(WIDTH);
    let mut samples = [0; 8];
    for sample in &mut samples {
        loop {
            let mut word = [0; 8];
            word[..WIDTH].copy_from_slice(draws.next()?);
            let x = u64::from_le_bytes(word);
            if x < limit {
                *sample = reduce(x);
                break;
            }
        }
    }
    Some((samples, tail[0]))
}

#[target_feature(enable = "avx2,fma")]
unsafe fn gaussian_sampler<const BYTES: usize, const WIDTH: usize, T>(
    out: &mut [T],
    ctx: &mut Aes256Ctr,
    k: __m256i,
    k_2_inv: __m256d,
    uniform_words: usize,
    limit: u64,
    reduce: impl Fn(u64) -> u64,
    cast: impl Fn(u64) -> T,
) {
    let mut random = [0; BYTES];
    let mut written = 0;
    while written < out.len() {
        ctx.fill(&mut random);
        // Two 100-byte CDT/Bernoulli inputs, then uniform draws, then a sign byte.
        let (halves, tail) = random.split_at(200);
        let Some((uniform, mut signs)) =
            uniform_samples_and_signs::<WIDTH>(tail, uniform_words, limit, &reduce)
        else {
            // Too few accepted words. Discard the batch before consuming its sign bits.
            continue;
        };
        for (bytes, words) in halves.chunks_exact(100).zip(uniform.chunks_exact(4)) {
            let (cdt, bernoulli) = bytes.split_at(64);
            let x = _mm256_mul_epu32(cdt_sampler(cdt.try_into().unwrap()), k);
            // SAFETY: each chunk contains exactly four u64 lanes.
            let y = unsafe { _mm256_loadu_si256(words.as_ptr().cast()) };
            let z = _mm256_add_epi64(x, y);
            let b_in = _mm256_mul_epu32(_mm256_add_epi64(z, x), y);
            let b = bernoulli_sampler(b_in, bernoulli.try_into().unwrap(), k_2_inv);
            let mut values = [0u64; 4];
            let mut masks = [0u64; 4];
            // SAFETY: each output array holds exactly one 32-byte unaligned store.
            unsafe {
                _mm256_storeu_si256(values.as_mut_ptr().cast(), z);
                _mm256_storeu_si256(masks.as_mut_ptr().cast(), b);
            }
            for (z, mask) in values.into_iter().zip(masks) {
                let sign = u64::from(signs & 1);
                signs >>= 1;
                // Accept zero for only one of its two possible signs.
                if (mask >> 63 != 0) & ((z | sign) != 0) {
                    let sign_mask = sign.wrapping_neg();
                    out[written] = cast((z ^ sign_mask).wrapping_sub(sign_mask));
                    written += 1;
                    if written == out.len() {
                        return;
                    }
                }
            }
        }
    }
}

/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub unsafe fn gaussian_sampler_s1(out: &mut [i16], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<256, 1, _>(
        out, ctx, V_K_S1, V_K_S1_2_INV, 34, 252,
        mod7, |x| x as i16,
    );
}

/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub unsafe fn gaussian_sampler_s2(out: &mut [i16], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<256, 3, _>(
        out, ctx, V_K_S2, V_K_S2_2_INV, 17, 16_777_068,
        |x| barrett(x, 54471, 24, 308), |x| x as i16,
    );
}

/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub unsafe fn gaussian_sampler_phieta_m(out: &mut [i64], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<320, 5, _>(
        out, ctx, V_K_PHIETA_M, V_K_PHIETA_M_2_INV, 15, 1_099_510_911_892,
        |x| barrett(x, 895621, 40, 1227652), |x| x as i64,
    );
}

/// # Safety
///
/// The CPU must support AVX2 and FMA.
#[target_feature(enable = "avx2,fma")]
pub unsafe fn gaussian_sampler_phieta(out: &mut [i64], ctx: &mut Aes256Ctr) {
    gaussian_sampler::<320, 5, _>(
        out, ctx, V_K_PHIETA, V_K_PHIETA_2_INV, 15, 1_099_511_537_224,
        |x| barrett(x, 4248302, 40, 258812), |x| x as i64,
    );
}

#[target_feature(enable = "sse4.1")]
unsafe fn rej_bernoulli_sampler(
    mut x: int64_t,
    r: &[u8; 8],
    v_k_2_inv: __m128d,
) -> uint64_t {
    static EXP_COFF_0: [uint64_t; 10] = [
        0x3e833b70ffa2c5d4_u64,
        0x3eb4a480fda7e6e1_u64,
        0x3ef01b254493363f_u64,
        0x3f242e0e0aa273cc_u64,
        0x3f55d8a2334ed31b_u64,
        0x3f83b2aa56db0f1a_u64,
        0x3fac6b08e11fc57e_u64,
        0x3fcebfbdff556072_u64,
        0x3fe62e42fefa7fe6_u64,
        0x3ff0000000000000_u64,
    ];
    let mut vx: __m128d = _mm_setzero_pd();
    let mut vx_1: __m128d = _mm_setzero_pd();
    let mut vx_2: __m128d = _mm_setzero_pd();
    let mut vsum: __m128d = _mm_setzero_pd();
    let mut vt: __m128i = _mm_setzero_si128();
    let mut vres: __m128i = _mm_setzero_si128();
    let mut res: uint64_t = 0;
    let mut res_mantissa: uint64_t = 0;
    let mut res_exponent: uint64_t = 0;
    let mut r_mantissa: uint64_t = 0;
    let mut r_exponent: uint64_t = 0;
    let mut r1: uint64_t = 0;
    vx = _mm_set_sd(x as f64);
    vx = _mm_mul_sd(vx, v_k_2_inv);
    vx = _mm_sub_sd(vx, REJ_V_MU);
    vx_1 = _mm_floor_pd(vx);
    vt = _mm_cvtpd_epi32(vx_1);
    vt = _mm_slli_epi64(vt, 52 as ::core::ffi::c_int);
    vx_2 = _mm_sub_sd(vx, vx_1);
    vsum = _mm_add_sd(
        _mm_mul_sd(
            _mm_castsi128_pd(
                _mm_set_epi64x(
                    0,
                    EXP_COFF_0[0 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_longlong,
                ),
            ),
            vx_2,
        ),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_set_epi64x(
                0,
                EXP_COFF_0[9 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vres = _mm_add_epi64(vt, _mm_castpd_si128(vsum));
    // SAFETY: this intrinsic writes only the low eight bytes to the u64.
    unsafe { _mm_storel_epi64(core::ptr::from_mut(&mut res).cast(), vres) };
    res_mantissa = res
        & (((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong) as uint64_t
        | ((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int) as uint64_t;
    res_exponent = ((8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int
        - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
        - 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as uint64_t)
        .wrapping_add(res >> 52 as ::core::ffi::c_int);
    r1 = u64::from_le_bytes(*r);
    r_mantissa = r1
        & (((1 as ::core::ffi::c_longlong)
            << 52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong) as uint64_t;
    r_exponent = r1 >> 52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    return (res
        .wrapping_sub(
            ((1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int) as uint64_t,
        )
        | (((1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int) as uint64_t)
            .wrapping_sub(res))
        & (((1 as ::core::ffi::c_longlong) << 63 as ::core::ffi::c_int) as uint64_t
            ^ r_mantissa.wrapping_sub(res_mantissa)
                & r_exponent
                    .wrapping_sub(
                        ((1 as ::core::ffi::c_longlong) << res_exponent) as uint64_t,
                    ));
}
#[target_feature(enable = "sse4.1")]
unsafe fn rej(x: i64, v_k_2_inv: __m128d, ctx: &mut Aes256Ctr) -> u64 {
    let mut r = [0; 64];
    ctx.fill(&mut r);
    rej_bernoulli_sampler(x, r.first_chunk().unwrap(), v_k_2_inv)
}

/// # Safety
///
/// The CPU must support SSE4.1.
#[target_feature(enable = "sse4.1")]
pub unsafe fn rej_phieta_m(x: i64, ctx: &mut Aes256Ctr) -> u64 {
    rej(x, REJ_V_K_PHIETA_M_2_INV, ctx)
}

/// # Safety
///
/// The CPU must support SSE4.1.
#[target_feature(enable = "sse4.1")]
pub unsafe fn rej_phieta(x: i64, ctx: &mut Aes256Ctr) -> u64 {
    rej(x, REJ_V_K_PHIETA_2_INV, ctx)
}

#[cfg(test)]
mod tests {
    use super::uniform_samples_and_signs;

    #[test]
    fn s2_uniform_draws_stop_at_the_sign_byte() {
        const WORDS: usize = 17;
        const LIMIT: u64 = 16_777_068;
        // The S2 tail has seventeen 24-bit draws, one sign byte, and four padding bytes.
        let mut tail = [0; 56];
        tail[..3 * WORDS].fill(0xff);
        tail[3 * WORDS] = 0xa5;
        let expected = core::array::from_fn(|i| 0x01_0200 + i as u64);
        for (draw, x) in tail.chunks_exact_mut(3).take(7).zip(expected) {
            draw.copy_from_slice(&x.to_le_bytes()[..3]);
        }
        assert_eq!(uniform_samples_and_signs::<3>(&tail, WORDS, LIMIT, |x| x), None);

        // The final complete draw supplies the eighth value and leaves the sign byte intact.
        tail[3 * (WORDS - 1)..3 * WORDS].copy_from_slice(&expected[7].to_le_bytes()[..3]);
        assert_eq!(
            uniform_samples_and_signs::<3>(&tail, WORDS, LIMIT, |x| x),
            Some((expected, 0xa5))
        );
    }
}
