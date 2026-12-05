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
}
pub type size_t = usize;
pub type uint8_t = u8;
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
static mut lanes_qhat: uint64_t = 67112897 as uint64_t;
#[inline]
unsafe extern "C" fn ct_lt(x: uint64_t, y: uint64_t) -> uint64_t {
    return x.wrapping_sub(y);
}
#[inline]
unsafe extern "C" fn load_48(mut x: *const ::core::ffi::c_uchar) -> uint64_t {
    return *x as uint64_t
        | (*x.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
            << 8 as ::core::ffi::c_int
        | (*x.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
            << 16 as ::core::ffi::c_int
        | (*x.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
            << 24 as ::core::ffi::c_int
        | (*x.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
            << 32 as ::core::ffi::c_int
        | (*x.offset(5 as ::core::ffi::c_int as isize) as uint64_t)
            << 40 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn load_32(mut x: *const ::core::ffi::c_uchar) -> uint32_t {
    return *x as uint32_t
        | (*x.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
            << 8 as ::core::ffi::c_int
        | (*x.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
            << 16 as ::core::ffi::c_int
        | (*x.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
            << 24 as ::core::ffi::c_int;
}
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
unsafe extern "C" fn lanes_modqhat_plantard_const(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, b, lanes_qhat);
}
#[inline]
unsafe extern "C" fn lanes_modqhat(a: uint64_t) -> uint64_t {
    return lanes_modqhat_plantard_const(a, 274861388769 as uint64_t);
}
static mut sampler_zzqhat_check: uint32_t = 4228112511 as uint32_t;
#[inline]
unsafe extern "C" fn lanes_sampler_zzqhat(
    mut buf: *mut uint8_t,
    mut buf_head: *mut *mut uint8_t,
    mut buf_rem: *mut size_t,
    mut ctx: *mut aes256ctr_ctx,
) -> uint32_t {
    let mut x: uint32_t = 0;
    loop {
        if *buf_rem < 4 as size_t {
            aes256ctr_squeezeblocks(buf, 1 as size_t, ctx);
            *buf_rem = 64 as size_t;
            *buf_head = buf;
        }
        x = load_32(*buf_head);
        *buf_head = (*buf_head).offset(4 as ::core::ffi::c_int as isize);
        *buf_rem = (*buf_rem).wrapping_sub(4 as size_t);
        if !(1 as uint64_t
            ^ ct_lt(x as uint64_t, sampler_zzqhat_check as uint64_t)
                >> 63 as ::core::ffi::c_int != 0)
        {
            break;
        }
    }
    return lanes_modqhat(x as uint64_t) as uint32_t;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_sampler_rqhat(
    mut out: *mut int64_t,
    len: size_t,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut i: size_t = 0;
    let mut r: [uint8_t; 64] = [0; 64];
    let mut r_head: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut rem: size_t = 0 as size_t;
    i = 0 as size_t;
    while i < len {
        *out.offset(i as isize) = lanes_sampler_zzqhat(
            &raw mut r as *mut uint8_t,
            &raw mut r_head,
            &raw mut rem,
            ctx,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_sampler_rqhat_1d(
    mut out: *mut LANES_Rqhat,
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
        while j < 128 as size_t {
            (*out.offset(i as isize)).poly[j as usize] = lanes_sampler_zzqhat(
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
pub unsafe extern "C" fn lanes_sampler_c(
    mut out: *mut LANES_Rqhat_16,
    mut ctx: *mut aes256ctr_ctx,
) {
    let mut r: [uint8_t; 64] = [0; 64];
    let mut r_head: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut rem: size_t = 0 as size_t;
    let mut x: uint8_t = 0;
    let mut rr: uint64_t = 0;
    i = 0 as size_t;
    while i < 128 as size_t {
        (*out).poly[i as usize] = 0 as int16_t;
        i = i.wrapping_add(1);
    }
    aes256ctr_squeezeblocks(&raw mut r as *mut uint8_t, 1 as size_t, ctx);
    rr = load_48(&raw mut r as *mut uint8_t);
    rem = (64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) as size_t;
    r_head = (&raw mut r as *mut uint8_t).offset(6 as ::core::ffi::c_int as isize);
    i = 0 as size_t;
    while i < (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t {
        j = (32 as ::core::ffi::c_int
            - 44 as ::core::ffi::c_int
                / (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)) as size_t;
        while j < 32 as size_t {
            loop {
                if rem < 1 as size_t {
                    aes256ctr_squeezeblocks(
                        &raw mut r as *mut uint8_t,
                        1 as size_t,
                        ctx,
                    );
                    rem = 64 as size_t;
                    r_head = &raw mut r as *mut uint8_t;
                }
                let fresh0 = r_head;
                r_head = r_head.offset(1);
                x = (*fresh0 as ::core::ffi::c_int
                    & 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as uint8_t;
                rem = rem.wrapping_sub(1);
                if !(x as size_t > j) {
                    break;
                }
            }
            (*out)
                .poly[j
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as size_t,
                )
                .wrapping_add(i) as usize] = (*out)
                .poly[((x as ::core::ffi::c_int
                * (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)) as size_t)
                .wrapping_add(i) as usize];
            (*out)
                .poly[((x as ::core::ffi::c_int
                * (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)) as size_t)
                .wrapping_add(i) as usize] = (1 as uint64_t)
                .wrapping_sub((2 as uint64_t).wrapping_mul(rr & 0x1 as uint64_t))
                as int16_t;
            rr >>= 1 as ::core::ffi::c_int;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
