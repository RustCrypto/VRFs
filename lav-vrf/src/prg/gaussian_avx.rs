#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, __m128d, __m256i, __m256d, _mm_add_epi64, _mm_storel_epi64, _mm_setzero_pd,
    _mm_castsi128_pd, _mm_castpd_si128, _mm_cvtpd_epi32, _mm_slli_epi64, _mm_floor_pd,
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
    _mm_castsi128_pd, _mm_castpd_si128, _mm_cvtpd_epi32, _mm_cvtsi64_sd,
    _mm_cvtsi64_si128, _mm_slli_epi64, _mm_floor_pd, _mm_add_sd, _mm_mul_sd, _mm_sub_sd,
    _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd, _mm256_fmadd_pd, _mm256_floor_pd,
    _mm256_castpd_si256, _mm256_castsi256_pd, _mm256_add_epi64, _mm256_sub_epi64,
    _mm256_cmpeq_epi64, _mm256_and_si256, _mm256_or_si256, _mm256_mul_epu32,
    _mm256_sllv_epi64, _mm256_set_epi64x, _mm256_slli_epi64, _mm256_srli_epi64,
    _mm256_setzero_si256, _mm256_loadu_si256, _mm256_storeu_si256, _mm256_setzero_pd,
    _mm_setzero_si128,
};
extern "C" {
    fn aes256ctr_squeezeblocks(
        out: *mut uint8_t,
        nblocks: size_t,
        state: *mut aes256ctr_ctx,
    );
}
pub type size_t = usize;
pub type uint8_t = u8;
pub type int16_t = i16;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type int64_t = i64;
pub type uint64_t = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct aes256ctr_ctx {
    pub rkeys: [__m128i; 16],
    pub n: __m128i,
}
#[inline]
unsafe extern "C" fn con_sub(x: uint64_t, q: uint64_t) -> uint64_t {
    return x
        .wrapping_sub(
            (1 as uint64_t ^ x.wrapping_sub(q) >> 63 as ::core::ffi::c_int)
                .wrapping_neg() & q,
        );
}
#[inline]
unsafe extern "C" fn ct_lt(x: uint64_t, y: uint64_t) -> uint64_t {
    return x.wrapping_sub(y);
}
#[inline]
unsafe extern "C" fn load_40(mut x: *const ::core::ffi::c_uchar) -> uint64_t {
    return *x as uint64_t
        | (*x.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
            << 8 as ::core::ffi::c_int
        | (*x.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
            << 16 as ::core::ffi::c_int
        | (*x.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
            << 24 as ::core::ffi::c_int
        | (*x.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
            << 32 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn load_24(mut x: *const ::core::ffi::c_uchar) -> uint32_t {
    return *x as uint32_t
        | (*x.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
            << 8 as ::core::ffi::c_int
        | (*x.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
            << 16 as ::core::ffi::c_int;
}
static mut V_CDT: [[__m256i; 2]; 9] = unsafe { [
    [
        ::core::mem::transmute([
            2200310400551559144 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2200310400551559144 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2200310400551559144 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2200310400551559144 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            3327841033070651387 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            3327841033070651387 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            3327841033070651387 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            3327841033070651387 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
    ],
    [
        ::core::mem::transmute([
            7912151619254726620 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            7912151619254726620 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            7912151619254726620 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            7912151619254726620 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            380075531178589176 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            380075531178589176 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            380075531178589176 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            380075531178589176 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
    ],
    [
        ::core::mem::transmute([
            5167367257772081627 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            5167367257772081627 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            5167367257772081627 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            5167367257772081627 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            11604843442081400 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            11604843442081400 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            11604843442081400 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            11604843442081400 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
    ],
    [
        ::core::mem::transmute([
            5081592746475748971 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            5081592746475748971 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            5081592746475748971 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            5081592746475748971 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            90134450315532 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            90134450315532 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            90134450315532 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            90134450315532 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
    ],
    [
        ::core::mem::transmute([
            6522074513864805092 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            6522074513864805092 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            6522074513864805092 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            6522074513864805092 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            175786317361 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            175786317361 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            175786317361 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            175786317361 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
    ],
    [
        ::core::mem::transmute([
            2579734681240182346 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2579734681240182346 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2579734681240182346 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2579734681240182346 as ::core::ffi::c_long as ::core::ffi::c_longlong,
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
            8175784047440310133 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            8175784047440310133 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            8175784047440310133 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            8175784047440310133 as ::core::ffi::c_long as ::core::ffi::c_longlong,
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
            2947787991558061753 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2947787991558061753 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2947787991558061753 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            2947787991558061753 as ::core::ffi::c_long as ::core::ffi::c_longlong,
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
            22489665999543 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            22489665999543 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            22489665999543 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            22489665999543 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        ]),
    ],
] };
static mut V_CDT_LOW_MASK: __m256i = unsafe {
    ::core::mem::transmute([
        0x7fffffffffffffff as ::core::ffi::c_long as ::core::ffi::c_longlong,
        0x7fffffffffffffff as ::core::ffi::c_long as ::core::ffi::c_longlong,
        0x7fffffffffffffff as ::core::ffi::c_long as ::core::ffi::c_longlong,
        0x7fffffffffffffff as ::core::ffi::c_long as ::core::ffi::c_longlong,
    ])
};
static mut V_K_S1: __m256i = unsafe {
    ::core::mem::transmute([
        7 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        7 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        7 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        7 as ::core::ffi::c_int as ::core::ffi::c_longlong,
    ])
};
static mut V_K_S2: __m256i = unsafe {
    ::core::mem::transmute([
        308 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        308 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        308 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        308 as ::core::ffi::c_int as ::core::ffi::c_longlong,
    ])
};
static mut V_K_PHIETA_M: __m256i = unsafe {
    ::core::mem::transmute([
        1227652 as ::core::ffi::c_longlong,
        1227652 as ::core::ffi::c_longlong,
        1227652 as ::core::ffi::c_longlong,
        1227652 as ::core::ffi::c_longlong,
    ])
};
static mut V_K_PHIETA: __m256i = unsafe {
    ::core::mem::transmute([
        258812 as ::core::ffi::c_longlong,
        258812 as ::core::ffi::c_longlong,
        258812 as ::core::ffi::c_longlong,
        258812 as ::core::ffi::c_longlong,
    ])
};
static mut EXP_COFF: [__m256i; 10] = unsafe {
    [
        ::core::mem::transmute([
            0x3e833b70ffa2c5d4 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3e833b70ffa2c5d4 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3e833b70ffa2c5d4 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3e833b70ffa2c5d4 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3eb4a480fda7e6e1 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3eb4a480fda7e6e1 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3eb4a480fda7e6e1 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3eb4a480fda7e6e1 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3ef01b254493363f as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3ef01b254493363f as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3ef01b254493363f as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3ef01b254493363f as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3f242e0e0aa273cc as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f242e0e0aa273cc as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f242e0e0aa273cc as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f242e0e0aa273cc as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3f55d8a2334ed31b as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f55d8a2334ed31b as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f55d8a2334ed31b as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f55d8a2334ed31b as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3f83b2aa56db0f1a as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f83b2aa56db0f1a as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f83b2aa56db0f1a as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3f83b2aa56db0f1a as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3fac6b08e11fc57e as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fac6b08e11fc57e as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fac6b08e11fc57e as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fac6b08e11fc57e as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3fcebfbdff556072 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fcebfbdff556072 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fcebfbdff556072 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fcebfbdff556072 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3fe62e42fefa7fe6 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fe62e42fefa7fe6 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fe62e42fefa7fe6 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3fe62e42fefa7fe6 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
        ::core::mem::transmute([
            0x3ff0000000000000 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3ff0000000000000 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3ff0000000000000 as ::core::ffi::c_long as ::core::ffi::c_longlong,
            0x3ff0000000000000 as ::core::ffi::c_long as ::core::ffi::c_longlong,
        ]),
    ]
};
static mut V_INT64_DOUBLE: __m256d = unsafe {
    ::core::mem::transmute([
        0x10000000000000 as ::core::ffi::c_long as ::core::ffi::c_double,
        0x10000000000000 as ::core::ffi::c_long as ::core::ffi::c_double,
        0x10000000000000 as ::core::ffi::c_long as ::core::ffi::c_double,
        0x10000000000000 as ::core::ffi::c_long as ::core::ffi::c_double,
    ])
};
static mut V_DOUBLE_INT64: __m256d = unsafe {
    ::core::mem::transmute([
        0x18000000000000 as ::core::ffi::c_long as ::core::ffi::c_double,
        0x18000000000000 as ::core::ffi::c_long as ::core::ffi::c_double,
        0x18000000000000 as ::core::ffi::c_long as ::core::ffi::c_double,
        0x18000000000000 as ::core::ffi::c_long as ::core::ffi::c_double,
    ])
};
static mut V_EXP_MANTISSA_MASK: __m256i = unsafe {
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
static mut V_RES_MANTISSA: __m256i = unsafe {
    ::core::mem::transmute([
        (1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
    ])
};
static mut V_RES_EXPONENT: __m256i = unsafe {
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
static mut V_R_MANTISSA_MASK: __m256i = unsafe {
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
static mut V_1: __m256i = unsafe {
    ::core::mem::transmute([
        1 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        1 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        1 as ::core::ffi::c_int as ::core::ffi::c_longlong,
        1 as ::core::ffi::c_int as ::core::ffi::c_longlong,
    ])
};
static mut V_DOUBLE_ONE: __m256i = unsafe {
    ::core::mem::transmute([
        (1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
        (1023 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int,
    ])
};
static mut V_K_S1_2_INV: __m256d = unsafe {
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
static mut V_K_S2_2_INV: __m256d = unsafe {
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
static mut V_K_PHIETA_M_2_INV: __m256d = unsafe {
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
static mut V_K_PHIETA_2_INV: __m256d = unsafe {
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
static mut REJ_V_K_PHIETA_M_2_INV: __m128d = unsafe {
    ::core::mem::transmute([
        -(-1.0f64
            / (1227652 as ::core::ffi::c_longlong * 1227652 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double),
        0 as ::core::ffi::c_int as ::core::ffi::c_double,
    ])
};
static mut REJ_V_K_PHIETA_2_INV: __m128d = unsafe {
    ::core::mem::transmute([
        -(-1.0f64
            / (258812 as ::core::ffi::c_longlong * 258812 as ::core::ffi::c_longlong)
                as ::core::ffi::c_double),
        0 as ::core::ffi::c_int as ::core::ffi::c_double,
    ])
};
static mut REJ_V_MU: __m128d = unsafe {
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
unsafe extern "C" fn cdt_sampler(mut r: *mut ::core::ffi::c_uchar) -> __m256i {
    let mut x: __m256i = _mm256_setzero_si256();
    let mut r1: __m256i = _mm256_setzero_si256();
    let mut r2: __m256i = _mm256_setzero_si256();
    let mut r1_lt_cdt0: __m256i = _mm256_setzero_si256();
    let mut r2_lt_cdt1: __m256i = _mm256_setzero_si256();
    let mut r2_eq_cdt1: __m256i = _mm256_setzero_si256();
    let mut b: __m256i = _mm256_setzero_si256();
    let mut i: uint32_t = 0;
    r1 = _mm256_loadu_si256(r as *mut __m256i);
    r2 = _mm256_loadu_si256(r.offset(32 as ::core::ffi::c_int as isize) as *mut __m256i);
    r1 = _mm256_and_si256(r1, V_CDT_LOW_MASK);
    r2 = _mm256_and_si256(r2, V_CDT_LOW_MASK);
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
unsafe extern "C" fn bernoulli_sampler(
    mut b: *mut uint64_t,
    mut x: __m256i,
    mut r: *mut ::core::ffi::c_uchar,
    v_k_2_inv: __m256d,
) {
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
    vr_mantissa = _mm256_loadu_si256(r as *mut __m256i);
    vr_exponent = _mm256_srli_epi64(
        vr_mantissa,
        52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
    );
    vr_mantissa = _mm256_and_si256(vr_mantissa, V_R_MANTISSA_MASK);
    vr_exponent2 = _mm256_set_epi64x(
        *r.offset(35 as ::core::ffi::c_int as isize) as ::core::ffi::c_longlong,
        *r.offset(34 as ::core::ffi::c_int as isize) as ::core::ffi::c_longlong,
        *r.offset(33 as ::core::ffi::c_int as isize) as ::core::ffi::c_longlong,
        *r.offset(32 as ::core::ffi::c_int as isize) as ::core::ffi::c_longlong,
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
    _mm256_storeu_si256(b as *mut __m256i, k);
}
static mut uniform_sampler_s1_check: uint8_t = 252 as uint8_t;
#[inline]
unsafe extern "C" fn mod7(a: uint16_t) -> uint16_t {
    let mut c: uint16_t = (a as ::core::ffi::c_int * 9363 as ::core::ffi::c_int)
        as uint16_t;
    return (((c as ::core::ffi::c_int >> 8 as ::core::ffi::c_int)
        + 1 as ::core::ffi::c_int) * 7 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int)
        as uint16_t;
}
#[inline]
unsafe extern "C" fn uniform_sampler_s1(
    mut r: *mut ::core::ffi::c_uchar,
    mut y1: *mut __m256i,
    mut y2: *mut __m256i,
) {
    let mut sample: [uint64_t; 8] = [0; 8];
    let mut i: uint32_t = 0 as uint32_t;
    let mut j: uint32_t = 0 as uint32_t;
    let mut x: uint64_t = 0;
    while j < 8 as uint32_t {
        loop {
            let fresh1 = i;
            i = i.wrapping_add(1);
            x = *r.offset(fresh1 as isize) as uint64_t;
            if !(1 as uint64_t
                ^ ct_lt(x, uniform_sampler_s1_check as uint64_t)
                    >> 63 as ::core::ffi::c_int != 0)
            {
                break;
            }
        }
        let fresh2 = j;
        j = j.wrapping_add(1);
        sample[fresh2 as usize] = mod7(x as uint16_t) as uint64_t;
    }
    *y1 = _mm256_loadu_si256(&raw mut sample as *mut uint64_t as *mut __m256i);
    *y2 = _mm256_loadu_si256(
        (&raw mut sample as *mut uint64_t).offset(4 as ::core::ffi::c_int as isize)
            as *mut __m256i,
    );
}
#[inline]
unsafe extern "C" fn barrett(
    x: uint64_t,
    b: uint64_t,
    shift: size_t,
    q: uint64_t,
) -> uint64_t {
    return con_sub(x.wrapping_sub((x.wrapping_mul(b) >> shift).wrapping_mul(q)), q);
}
static mut uniform_sampler_s2_check: uint32_t = 16777068 as uint32_t;
#[inline]
unsafe extern "C" fn mod308(x: uint32_t) -> uint16_t {
    return barrett(x as uint64_t, 54471 as uint64_t, 24 as size_t, 308 as uint64_t)
        as uint16_t;
}
#[inline]
unsafe extern "C" fn uniform_sampler_s2(
    mut r: *mut ::core::ffi::c_uchar,
    mut y1: *mut __m256i,
    mut y2: *mut __m256i,
) {
    let mut sample: [uint64_t; 8] = [0; 8];
    let mut i: uint32_t = 0 as uint32_t;
    let mut j: uint32_t = 0 as uint32_t;
    let mut x: uint64_t = 0;
    while j < 8 as uint32_t {
        loop {
            x = load_24(r) as uint64_t;
            r = r.offset(3 as ::core::ffi::c_int as isize);
            if !(1 as uint64_t
                ^ ct_lt(x, uniform_sampler_s2_check as uint64_t)
                    >> 63 as ::core::ffi::c_int != 0)
            {
                break;
            }
        }
        let fresh4 = j;
        j = j.wrapping_add(1);
        sample[fresh4 as usize] = mod308(x as uint32_t) as uint64_t;
    }
    *y1 = _mm256_loadu_si256(&raw mut sample as *mut uint64_t as *mut __m256i);
    *y2 = _mm256_loadu_si256(
        (&raw mut sample as *mut uint64_t).offset(4 as ::core::ffi::c_int as isize)
            as *mut __m256i,
    );
}
static mut uniform_sampler_phieta_m_check: uint64_t = 1099510911892 as uint64_t;
#[inline]
unsafe extern "C" fn mod1227652(x: uint64_t) -> uint32_t {
    return barrett(x, 895621 as uint64_t, 40 as size_t, 1227652 as uint64_t) as uint32_t;
}
#[inline]
unsafe extern "C" fn uniform_sampler_phieta_m(
    mut r: *mut ::core::ffi::c_uchar,
    mut y1: *mut __m256i,
    mut y2: *mut __m256i,
) {
    let mut sample: [uint64_t; 8] = [0; 8];
    let mut i: uint32_t = 0 as uint32_t;
    let mut j: uint32_t = 0 as uint32_t;
    let mut x: uint64_t = 0;
    while j < 8 as uint32_t {
        loop {
            x = load_40(r);
            r = r.offset(5 as ::core::ffi::c_int as isize);
            if !(1 as uint64_t
                ^ ct_lt(x, uniform_sampler_phieta_m_check) >> 63 as ::core::ffi::c_int
                != 0)
            {
                break;
            }
        }
        let fresh6 = j;
        j = j.wrapping_add(1);
        sample[fresh6 as usize] = mod1227652(x) as uint64_t;
    }
    *y1 = _mm256_loadu_si256(&raw mut sample as *mut uint64_t as *mut __m256i);
    *y2 = _mm256_loadu_si256(
        (&raw mut sample as *mut uint64_t).offset(4 as ::core::ffi::c_int as isize)
            as *mut __m256i,
    );
}
static mut uniform_sampler_phieta_check: uint64_t = 1099511537224 as uint64_t;
#[inline]
unsafe extern "C" fn mod258812(x: uint64_t) -> uint32_t {
    return barrett(x, 4248302 as uint64_t, 40 as size_t, 258812 as uint64_t) as uint32_t;
}
#[inline]
unsafe extern "C" fn uniform_sampler_phieta(
    mut r: *mut ::core::ffi::c_uchar,
    mut y1: *mut __m256i,
    mut y2: *mut __m256i,
) {
    let mut sample: [uint64_t; 8] = [0; 8];
    let mut i: uint32_t = 0 as uint32_t;
    let mut j: uint32_t = 0 as uint32_t;
    let mut x: uint64_t = 0;
    while j < 8 as uint32_t {
        loop {
            x = load_40(r);
            r = r.offset(5 as ::core::ffi::c_int as isize);
            if !(1 as uint64_t
                ^ ct_lt(x, uniform_sampler_phieta_check) >> 63 as ::core::ffi::c_int
                != 0)
            {
                break;
            }
        }
        let fresh8 = j;
        j = j.wrapping_add(1);
        sample[fresh8 as usize] = mod258812(x) as uint64_t;
    }
    *y1 = _mm256_loadu_si256(&raw mut sample as *mut uint64_t as *mut __m256i);
    *y2 = _mm256_loadu_si256(
        (&raw mut sample as *mut uint64_t).offset(4 as ::core::ffi::c_int as isize)
            as *mut __m256i,
    );
}
#[no_mangle]
pub unsafe extern "C" fn gaussian_sampler_s1(
    mut sample: *mut int16_t,
    mut slen: uint32_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut v_x: __m256i = _mm256_setzero_si256();
    let mut v_y1: __m256i = _mm256_setzero_si256();
    let mut v_y2: __m256i = _mm256_setzero_si256();
    let mut v_z: __m256i = _mm256_setzero_si256();
    let mut v_b_in: __m256i = _mm256_setzero_si256();
    let mut z: [uint64_t; 8] = [0; 8];
    let mut b: [uint64_t; 8] = [0; 8];
    let mut r: [::core::ffi::c_uchar; 256] = [0; 256];
    let mut r1: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut i: uint32_t = 8 as uint32_t;
    let mut j: uint32_t = 0 as uint32_t;
    let mut k: uint64_t = 0;
    while j < slen {
        loop {
            if i == 8 as uint32_t {
                aes256ctr_squeezeblocks(
                    &raw mut r as *mut uint8_t,
                    ((2 as ::core::ffi::c_int
                        * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                            + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int)
                        + 34 as ::core::ffi::c_int * 1 as ::core::ffi::c_int
                        + 64 as ::core::ffi::c_int) / 64 as ::core::ffi::c_int)
                        as size_t,
                    ctx,
                );
                uniform_sampler_s1(
                    (&raw mut r as *mut ::core::ffi::c_uchar)
                        .offset(
                            (2 as ::core::ffi::c_int
                                * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                                    + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int))
                                as isize,
                        ),
                    &raw mut v_y1,
                    &raw mut v_y2,
                );
                r1 = &raw mut r as *mut ::core::ffi::c_uchar;
                v_x = cdt_sampler(r1);
                v_x = _mm256_mul_epu32(v_x, V_K_S1);
                v_z = _mm256_add_epi64(v_x, v_y1);
                _mm256_storeu_si256(&raw mut z as *mut uint64_t as *mut __m256i, v_z);
                v_b_in = _mm256_add_epi64(v_z, v_x);
                v_b_in = _mm256_mul_epu32(v_b_in, v_y1);
                bernoulli_sampler(
                    &raw mut b as *mut uint64_t,
                    v_b_in,
                    r1
                        .offset(
                            (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as isize,
                        ),
                    V_K_S1_2_INV,
                );
                r1 = (&raw mut r as *mut ::core::ffi::c_uchar)
                    .offset(
                        (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                            + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int) as isize,
                    );
                v_x = cdt_sampler(r1);
                v_x = _mm256_mul_epu32(v_x, V_K_S1);
                v_z = _mm256_add_epi64(v_x, v_y2);
                _mm256_storeu_si256(
                    (&raw mut z as *mut uint64_t)
                        .offset(4 as ::core::ffi::c_int as isize) as *mut __m256i,
                    v_z,
                );
                v_b_in = _mm256_add_epi64(v_z, v_x);
                v_b_in = _mm256_mul_epu32(v_b_in, v_y2);
                bernoulli_sampler(
                    (&raw mut b as *mut uint64_t)
                        .offset(4 as ::core::ffi::c_int as isize),
                    v_b_in,
                    r1
                        .offset(
                            (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as isize,
                        ),
                    V_K_S1_2_INV,
                );
                i = 0 as uint32_t;
            }
            k = (r[(2 as ::core::ffi::c_int
                * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                    + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int)
                + 34 as ::core::ffi::c_int * 1 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int >> i & 0x1 as ::core::ffi::c_int) as uint64_t;
            i = i.wrapping_add(1);
            if !(1 as uint64_t
                ^ (b[i.wrapping_sub(1 as uint32_t) as usize]
                    & (z[i.wrapping_sub(1 as uint32_t) as usize]
                        | z[i.wrapping_sub(1 as uint32_t) as usize].wrapping_neg()
                        | (k | k.wrapping_neg()))) >> 63 as ::core::ffi::c_int != 0)
            {
                break;
            }
        }
        let fresh0 = j;
        j = j.wrapping_add(1);
        *sample.offset(fresh0 as isize) = z[i.wrapping_sub(1 as uint32_t) as usize]
            .wrapping_mul(
                1 as uint64_t ^ k.wrapping_neg() & 0xfffffffffffffffe as uint64_t,
            ) as int16_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn gaussian_sampler_s2(
    mut sample: *mut int16_t,
    mut slen: uint32_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut v_x: __m256i = _mm256_setzero_si256();
    let mut v_y1: __m256i = _mm256_setzero_si256();
    let mut v_y2: __m256i = _mm256_setzero_si256();
    let mut v_z: __m256i = _mm256_setzero_si256();
    let mut v_b_in: __m256i = _mm256_setzero_si256();
    let mut z: [uint64_t; 8] = [0; 8];
    let mut b: [uint64_t; 8] = [0; 8];
    let mut r: [::core::ffi::c_uchar; 256] = [0; 256];
    let mut r1: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut i: uint32_t = 8 as uint32_t;
    let mut j: uint32_t = 0 as uint32_t;
    let mut k: uint64_t = 0;
    while j < slen {
        loop {
            if i == 8 as uint32_t {
                aes256ctr_squeezeblocks(
                    &raw mut r as *mut uint8_t,
                    ((2 as ::core::ffi::c_int
                        * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                            + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int)
                        + 17 as ::core::ffi::c_int * 3 as ::core::ffi::c_int
                        + 64 as ::core::ffi::c_int) / 64 as ::core::ffi::c_int)
                        as size_t,
                    ctx,
                );
                uniform_sampler_s2(
                    (&raw mut r as *mut ::core::ffi::c_uchar)
                        .offset(
                            (2 as ::core::ffi::c_int
                                * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                                    + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int))
                                as isize,
                        ),
                    &raw mut v_y1,
                    &raw mut v_y2,
                );
                r1 = &raw mut r as *mut ::core::ffi::c_uchar;
                v_x = cdt_sampler(r1);
                v_x = _mm256_mul_epu32(v_x, V_K_S2);
                v_z = _mm256_add_epi64(v_x, v_y1);
                _mm256_storeu_si256(&raw mut z as *mut uint64_t as *mut __m256i, v_z);
                v_b_in = _mm256_add_epi64(v_z, v_x);
                v_b_in = _mm256_mul_epu32(v_b_in, v_y1);
                bernoulli_sampler(
                    &raw mut b as *mut uint64_t,
                    v_b_in,
                    r1
                        .offset(
                            (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as isize,
                        ),
                    V_K_S2_2_INV,
                );
                r1 = (&raw mut r as *mut ::core::ffi::c_uchar)
                    .offset(
                        (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                            + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int) as isize,
                    );
                v_x = cdt_sampler(r1);
                v_x = _mm256_mul_epu32(v_x, V_K_S2);
                v_z = _mm256_add_epi64(v_x, v_y2);
                _mm256_storeu_si256(
                    (&raw mut z as *mut uint64_t)
                        .offset(4 as ::core::ffi::c_int as isize) as *mut __m256i,
                    v_z,
                );
                v_b_in = _mm256_add_epi64(v_z, v_x);
                v_b_in = _mm256_mul_epu32(v_b_in, v_y2);
                bernoulli_sampler(
                    (&raw mut b as *mut uint64_t)
                        .offset(4 as ::core::ffi::c_int as isize),
                    v_b_in,
                    r1
                        .offset(
                            (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as isize,
                        ),
                    V_K_S2_2_INV,
                );
                i = 0 as uint32_t;
            }
            k = (r[(2 as ::core::ffi::c_int
                * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                    + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int)
                + 17 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int >> i & 0x1 as ::core::ffi::c_int) as uint64_t;
            i = i.wrapping_add(1);
            if !(1 as uint64_t
                ^ (b[i.wrapping_sub(1 as uint32_t) as usize]
                    & (z[i.wrapping_sub(1 as uint32_t) as usize]
                        | z[i.wrapping_sub(1 as uint32_t) as usize].wrapping_neg()
                        | (k | k.wrapping_neg()))) >> 63 as ::core::ffi::c_int != 0)
            {
                break;
            }
        }
        let fresh3 = j;
        j = j.wrapping_add(1);
        *sample.offset(fresh3 as isize) = z[i.wrapping_sub(1 as uint32_t) as usize]
            .wrapping_mul(
                1 as uint64_t ^ k.wrapping_neg() & 0xfffffffffffffffe as uint64_t,
            ) as int16_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn gaussian_sampler_phieta_m(
    mut sample: *mut int64_t,
    mut slen: uint32_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut v_x: __m256i = _mm256_setzero_si256();
    let mut v_y1: __m256i = _mm256_setzero_si256();
    let mut v_y2: __m256i = _mm256_setzero_si256();
    let mut v_z: __m256i = _mm256_setzero_si256();
    let mut v_b_in: __m256i = _mm256_setzero_si256();
    let mut z: [uint64_t; 8] = [0; 8];
    let mut b: [uint64_t; 8] = [0; 8];
    let mut r: [::core::ffi::c_uchar; 320] = [0; 320];
    let mut r1: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut i: uint32_t = 8 as uint32_t;
    let mut j: uint32_t = 0 as uint32_t;
    let mut k: uint64_t = 0;
    while j < slen {
        loop {
            if i == 8 as uint32_t {
                aes256ctr_squeezeblocks(
                    &raw mut r as *mut uint8_t,
                    ((2 as ::core::ffi::c_int
                        * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                            + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int)
                        + 15 as ::core::ffi::c_int * 5 as ::core::ffi::c_int
                        + 64 as ::core::ffi::c_int) / 64 as ::core::ffi::c_int)
                        as size_t,
                    ctx,
                );
                uniform_sampler_phieta_m(
                    (&raw mut r as *mut ::core::ffi::c_uchar)
                        .offset(
                            (2 as ::core::ffi::c_int
                                * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                                    + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int))
                                as isize,
                        ),
                    &raw mut v_y1,
                    &raw mut v_y2,
                );
                r1 = &raw mut r as *mut ::core::ffi::c_uchar;
                v_x = cdt_sampler(r1);
                v_x = _mm256_mul_epu32(v_x, V_K_PHIETA_M);
                v_z = _mm256_add_epi64(v_x, v_y1);
                _mm256_storeu_si256(&raw mut z as *mut uint64_t as *mut __m256i, v_z);
                v_b_in = _mm256_add_epi64(v_z, v_x);
                v_b_in = _mm256_mul_epu32(v_b_in, v_y1);
                bernoulli_sampler(
                    &raw mut b as *mut uint64_t,
                    v_b_in,
                    r1
                        .offset(
                            (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as isize,
                        ),
                    V_K_PHIETA_M_2_INV,
                );
                r1 = (&raw mut r as *mut ::core::ffi::c_uchar)
                    .offset(
                        (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                            + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int) as isize,
                    );
                v_x = cdt_sampler(r1);
                v_x = _mm256_mul_epu32(v_x, V_K_PHIETA_M);
                v_z = _mm256_add_epi64(v_x, v_y2);
                _mm256_storeu_si256(
                    (&raw mut z as *mut uint64_t)
                        .offset(4 as ::core::ffi::c_int as isize) as *mut __m256i,
                    v_z,
                );
                v_b_in = _mm256_add_epi64(v_z, v_x);
                v_b_in = _mm256_mul_epu32(v_b_in, v_y2);
                bernoulli_sampler(
                    (&raw mut b as *mut uint64_t)
                        .offset(4 as ::core::ffi::c_int as isize),
                    v_b_in,
                    r1
                        .offset(
                            (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as isize,
                        ),
                    V_K_PHIETA_M_2_INV,
                );
                i = 0 as uint32_t;
            }
            k = (r[(2 as ::core::ffi::c_int
                * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                    + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int)
                + 15 as ::core::ffi::c_int * 5 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int >> i & 0x1 as ::core::ffi::c_int) as uint64_t;
            i = i.wrapping_add(1);
            if !(1 as uint64_t
                ^ (b[i.wrapping_sub(1 as uint32_t) as usize]
                    & (z[i.wrapping_sub(1 as uint32_t) as usize]
                        | z[i.wrapping_sub(1 as uint32_t) as usize].wrapping_neg()
                        | (k | k.wrapping_neg()))) >> 63 as ::core::ffi::c_int != 0)
            {
                break;
            }
        }
        let fresh5 = j;
        j = j.wrapping_add(1);
        *sample.offset(fresh5 as isize) = z[i.wrapping_sub(1 as uint32_t) as usize]
            .wrapping_mul(
                1 as uint64_t ^ k.wrapping_neg() & 0xfffffffffffffffe as uint64_t,
            ) as int64_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn gaussian_sampler_phieta(
    mut sample: *mut int64_t,
    mut slen: uint32_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut v_x: __m256i = _mm256_setzero_si256();
    let mut v_y1: __m256i = _mm256_setzero_si256();
    let mut v_y2: __m256i = _mm256_setzero_si256();
    let mut v_z: __m256i = _mm256_setzero_si256();
    let mut v_b_in: __m256i = _mm256_setzero_si256();
    let mut z: [uint64_t; 8] = [0; 8];
    let mut b: [uint64_t; 8] = [0; 8];
    let mut r: [::core::ffi::c_uchar; 320] = [0; 320];
    let mut r1: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut i: uint32_t = 8 as uint32_t;
    let mut j: uint32_t = 0 as uint32_t;
    let mut k: uint64_t = 0;
    while j < slen {
        loop {
            if i == 8 as uint32_t {
                aes256ctr_squeezeblocks(
                    &raw mut r as *mut uint8_t,
                    ((2 as ::core::ffi::c_int
                        * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                            + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int)
                        + 15 as ::core::ffi::c_int * 5 as ::core::ffi::c_int
                        + 64 as ::core::ffi::c_int) / 64 as ::core::ffi::c_int)
                        as size_t,
                    ctx,
                );
                uniform_sampler_phieta(
                    (&raw mut r as *mut ::core::ffi::c_uchar)
                        .offset(
                            (2 as ::core::ffi::c_int
                                * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                                    + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int))
                                as isize,
                        ),
                    &raw mut v_y1,
                    &raw mut v_y2,
                );
                r1 = &raw mut r as *mut ::core::ffi::c_uchar;
                v_x = cdt_sampler(r1);
                v_x = _mm256_mul_epu32(v_x, V_K_PHIETA);
                v_z = _mm256_add_epi64(v_x, v_y1);
                _mm256_storeu_si256(&raw mut z as *mut uint64_t as *mut __m256i, v_z);
                v_b_in = _mm256_add_epi64(v_z, v_x);
                v_b_in = _mm256_mul_epu32(v_b_in, v_y1);
                bernoulli_sampler(
                    &raw mut b as *mut uint64_t,
                    v_b_in,
                    r1
                        .offset(
                            (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as isize,
                        ),
                    V_K_PHIETA_2_INV,
                );
                r1 = (&raw mut r as *mut ::core::ffi::c_uchar)
                    .offset(
                        (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                            + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int) as isize,
                    );
                v_x = cdt_sampler(r1);
                v_x = _mm256_mul_epu32(v_x, V_K_PHIETA);
                v_z = _mm256_add_epi64(v_x, v_y2);
                _mm256_storeu_si256(
                    (&raw mut z as *mut uint64_t)
                        .offset(4 as ::core::ffi::c_int as isize) as *mut __m256i,
                    v_z,
                );
                v_b_in = _mm256_add_epi64(v_z, v_x);
                v_b_in = _mm256_mul_epu32(v_b_in, v_y2);
                bernoulli_sampler(
                    (&raw mut b as *mut uint64_t)
                        .offset(4 as ::core::ffi::c_int as isize),
                    v_b_in,
                    r1
                        .offset(
                            (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as isize,
                        ),
                    V_K_PHIETA_2_INV,
                );
                i = 0 as uint32_t;
            }
            k = (r[(2 as ::core::ffi::c_int
                * (4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int
                    + 4 as ::core::ffi::c_int * 9 as ::core::ffi::c_int)
                + 15 as ::core::ffi::c_int * 5 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int >> i & 0x1 as ::core::ffi::c_int) as uint64_t;
            i = i.wrapping_add(1);
            if !(1 as uint64_t
                ^ (b[i.wrapping_sub(1 as uint32_t) as usize]
                    & (z[i.wrapping_sub(1 as uint32_t) as usize]
                        | z[i.wrapping_sub(1 as uint32_t) as usize].wrapping_neg()
                        | (k | k.wrapping_neg()))) >> 63 as ::core::ffi::c_int != 0)
            {
                break;
            }
        }
        let fresh7 = j;
        j = j.wrapping_add(1);
        *sample.offset(fresh7 as isize) = z[i.wrapping_sub(1 as uint32_t) as usize]
            .wrapping_mul(
                1 as uint64_t ^ k.wrapping_neg() & 0xfffffffffffffffe as uint64_t,
            ) as int64_t;
    }
}
unsafe extern "C" fn rej_bernoulli_sampler(
    mut x: int64_t,
    mut r: *const ::core::ffi::c_uchar,
    v_k_2_inv: __m128d,
) -> uint64_t {
    static mut EXP_COFF_0: [uint64_t; 10] = [
        0x3e833b70ffa2c5d4 as ::core::ffi::c_long as uint64_t,
        0x3eb4a480fda7e6e1 as ::core::ffi::c_long as uint64_t,
        0x3ef01b254493363f as ::core::ffi::c_long as uint64_t,
        0x3f242e0e0aa273cc as ::core::ffi::c_long as uint64_t,
        0x3f55d8a2334ed31b as ::core::ffi::c_long as uint64_t,
        0x3f83b2aa56db0f1a as ::core::ffi::c_long as uint64_t,
        0x3fac6b08e11fc57e as ::core::ffi::c_long as uint64_t,
        0x3fcebfbdff556072 as ::core::ffi::c_long as uint64_t,
        0x3fe62e42fefa7fe6 as ::core::ffi::c_long as uint64_t,
        0x3ff0000000000000 as ::core::ffi::c_long as uint64_t,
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
    vx = _mm_cvtsi64_sd(_mm_setzero_pd(), x as ::core::ffi::c_longlong);
    vx = _mm_mul_sd(vx, v_k_2_inv);
    vx = _mm_sub_sd(vx, REJ_V_MU);
    vx_1 = _mm_floor_pd(vx);
    vt = _mm_cvtpd_epi32(vx_1);
    vt = _mm_slli_epi64(vt, 52 as ::core::ffi::c_int);
    vx_2 = _mm_sub_sd(vx, vx_1);
    vsum = _mm_add_sd(
        _mm_mul_sd(
            _mm_castsi128_pd(
                _mm_cvtsi64_si128(
                    EXP_COFF_0[0 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_longlong,
                ),
            ),
            vx_2,
        ),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vsum = _mm_add_sd(
        _mm_mul_sd(vsum, vx_2),
        _mm_castsi128_pd(
            _mm_cvtsi64_si128(
                EXP_COFF_0[9 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
            ),
        ),
    );
    vres = _mm_add_epi64(vt, _mm_castpd_si128(vsum));
    _mm_storel_epi64(&raw mut res as *mut __m128i, vres);
    res_mantissa = res
        & (((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_longlong) as uint64_t
        | ((1 as ::core::ffi::c_longlong) << 52 as ::core::ffi::c_int) as uint64_t;
    res_exponent = ((8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int
        - (52 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
        - 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as uint64_t)
        .wrapping_add(res >> 52 as ::core::ffi::c_int);
    r1 = (r as *const uint64_t).read_unaligned();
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
unsafe extern "C" fn rej(
    x: int64_t,
    v_k_2_inv: __m128d,
    mut ctx: *mut aes256ctr_ctx,
) -> uint64_t {
    let mut r: [::core::ffi::c_uchar; 64] = [0; 64];
    aes256ctr_squeezeblocks(
        &raw mut r as *mut uint8_t,
        ((8 as ::core::ffi::c_int + 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
            / 64 as ::core::ffi::c_int) as size_t,
        ctx,
    );
    return rej_bernoulli_sampler(x, &raw mut r as *mut ::core::ffi::c_uchar, v_k_2_inv);
}
#[no_mangle]
pub unsafe extern "C" fn rej_phieta_m(
    x: int64_t,
    mut ctx: *mut aes256ctr_ctx,
) -> uint64_t {
    return rej(x, REJ_V_K_PHIETA_M_2_INV, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn rej_phieta(
    x: int64_t,
    mut ctx: *mut aes256ctr_ctx,
) -> uint64_t {
    return rej(x, REJ_V_K_PHIETA_2_INV, ctx);
}
