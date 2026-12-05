#[cfg(target_arch = "aarch64")]
pub use ::core::arch::aarch64::int64x2_t as __m128i;
#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::__m128i;
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::__m128i;
unsafe extern "C" {
    fn aes256ctr_squeezeblocks(
        out: *mut uint8_t,
        nblocks: size_t,
        state: *mut aes256ctr_ctx,
    );
    fn shake256(out: *mut uint8_t, outlen: size_t, in_0: *const uint8_t, inlen: size_t);
}
pub type size_t = usize;
pub type int8_t = i8;
pub type uint8_t = u8;
pub type uint16_t = u16;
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
pub struct LANES_PLUS_Rq {
    pub poly: [int64_t; 32],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LANES_PLUS_Rq_CRT {
    pub poly_q0: [int32_t; 32],
    pub poly_p: [int64_t; 32],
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
static mut lanes_plus_q0: uint64_t = 61 as uint64_t;
static mut lanes_plus_p: uint64_t = 2281701377 as uint64_t;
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
unsafe extern "C" fn lanes_plus_modq0(a: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, 302405640552615601 as uint64_t, lanes_plus_q0);
}
#[inline]
unsafe extern "C" fn lanes_plus_modp_plantard(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard(a, b, 5206161166958592001 as uint64_t, lanes_plus_p);
}
#[inline]
unsafe extern "C" fn lanes_plus_modp_plantard_convert(a: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, 12191446746712278813 as uint64_t, lanes_plus_p);
}
#[inline]
unsafe extern "C" fn lanes_plus_modp(a: uint64_t) -> uint64_t {
    return lanes_plus_modp_plantard_convert(lanes_plus_modp_plantard(a, 1 as uint64_t));
}
static mut sampler_zzq0_check: uint8_t = 244 as uint8_t;
#[inline]
unsafe extern "C" fn lav_sampler_zzq0(
    mut buf: *mut uint8_t,
    mut buf_head: *mut *mut uint8_t,
    mut buf_rem: *mut size_t,
    mut ctx: *mut aes256ctr_ctx,
) -> uint8_t {
    let mut x: uint8_t = 0;
    loop {
        if !ctx.is_null() && *buf_rem < 1 as size_t {
            aes256ctr_squeezeblocks(buf, 1 as size_t, ctx);
            *buf_rem = 64 as size_t;
            *buf_head = buf;
        }
        x = **buf_head;
        *buf_head = (*buf_head).offset(1);
        *buf_rem = (*buf_rem).wrapping_sub(1);
        if !(1 as uint64_t
            ^ ct_lt(x as uint64_t, sampler_zzq0_check as uint64_t)
                >> 63 as ::core::ffi::c_int != 0)
        {
            break;
        }
    }
    return lanes_plus_modq0(x as uint64_t) as uint8_t;
}
static mut sampler_zzp_check: uint64_t = 1097498362337 as uint64_t;
#[inline]
unsafe extern "C" fn lav_sampler_zzp(
    mut buf: *mut uint8_t,
    mut buf_head: *mut *mut uint8_t,
    mut buf_rem: *mut size_t,
    mut ctx: *mut aes256ctr_ctx,
) -> uint64_t {
    let mut x: uint64_t = 0;
    loop {
        if !ctx.is_null() && *buf_rem < 5 as size_t {
            aes256ctr_squeezeblocks(buf, 1 as size_t, ctx);
            *buf_rem = 64 as size_t;
            *buf_head = buf;
        }
        x = load_40(*buf_head);
        *buf_head = (*buf_head).offset(5 as ::core::ffi::c_int as isize);
        *buf_rem = (*buf_rem).wrapping_sub(5 as size_t);
        if !(1 as uint64_t ^ ct_lt(x, sampler_zzp_check) >> 63 as ::core::ffi::c_int
            != 0)
        {
            break;
        }
    }
    return lanes_plus_modp(x);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lav_sampler_rq_crt_1d(
    mut out_crt: *mut LANES_PLUS_Rq_CRT,
    len: size_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut r: [uint8_t; 64] = [0; 64];
    let mut r_head: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut rem: size_t = 0 as size_t;
    i = 0 as size_t;
    while i < len {
        j = 0 as size_t;
        while j < 32 as size_t {
            (*out_crt.offset(i as isize)).poly_q0[j as usize] = lav_sampler_zzq0(
                &raw mut r as *mut uint8_t,
                &raw mut r_head,
                &raw mut rem,
                ctx,
            ) as int32_t;
            (*out_crt.offset(i as isize)).poly_p[j as usize] = lav_sampler_zzp(
                &raw mut r as *mut uint8_t,
                &raw mut r_head,
                &raw mut rem,
                ctx,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn mod3(a: uint16_t) -> uint16_t {
    let mut c: uint16_t = (a as ::core::ffi::c_int * 21846 as ::core::ffi::c_int)
        as uint16_t;
    return (((c as ::core::ffi::c_int >> 8 as ::core::ffi::c_int)
        + 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int)
        as uint16_t;
}
static mut sampler_ternary_check: uint8_t = 255 as uint8_t;
#[inline]
unsafe extern "C" fn lav_sampler_ternary(
    mut buf: *mut uint8_t,
    mut buf_head: *mut *mut uint8_t,
    mut buf_rem: *mut size_t,
    mut ctx: *mut aes256ctr_ctx,
) -> int8_t {
    let mut x: uint8_t = 0;
    loop {
        if *buf_rem < 1 as size_t {
            aes256ctr_squeezeblocks(buf, 1 as size_t, ctx);
            *buf_rem = 64 as size_t;
            *buf_head = buf;
        }
        x = **buf_head;
        *buf_head = (*buf_head).offset(1);
        *buf_rem = (*buf_rem).wrapping_sub(1);
        if !(1 as uint64_t
            ^ ct_lt(x as uint64_t, sampler_ternary_check as uint64_t)
                >> 63 as ::core::ffi::c_int != 0)
        {
            break;
        }
    }
    return (mod3(x as uint16_t) as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
        as int8_t;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lav_sampler_ternary_1d(
    mut out: *mut LANES_PLUS_Rq,
    len: size_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut r: [uint8_t; 64] = [0; 64];
    let mut r_head: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut rem: size_t = 0 as size_t;
    i = 0 as size_t;
    while i < len {
        j = 0 as size_t;
        while j < 32 as size_t {
            (*out.offset(i as isize)).poly[j as usize] = lav_sampler_ternary(
                &raw mut r as *mut uint8_t,
                &raw mut r_head,
                &raw mut rem,
                ctx,
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lav_sampler_g_crt(
    mut out_crt: *mut LANES_PLUS_Rq_CRT,
    mut m: *const ::core::ffi::c_uchar,
    mlen: size_t,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut r: [uint8_t; 8107] = [0; 8107];
    let mut r_head: *mut uint8_t = &raw mut r as *mut uint8_t;
    let mut rem: size_t = 8107 as size_t;
    shake256(&raw mut r as *mut uint8_t, 8107 as size_t, m as *const uint8_t, mlen);
    i = 0 as size_t;
    while i < 40 as size_t {
        j = 0 as size_t;
        while j < 32 as size_t {
            (*out_crt.offset(i as isize)).poly_q0[j as usize] = lav_sampler_zzq0(
                &raw mut r as *mut uint8_t,
                &raw mut r_head,
                &raw mut rem,
                ::core::ptr::null_mut::<aes256ctr_ctx>(),
            ) as int32_t;
            (*out_crt.offset(i as isize)).poly_p[j as usize] = lav_sampler_zzp(
                &raw mut r as *mut uint8_t,
                &raw mut r_head,
                &raw mut rem,
                ::core::ptr::null_mut::<aes256ctr_ctx>(),
            ) as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
