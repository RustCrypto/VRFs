#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, __m128, _mm_add_epi64, _mm_shuffle_epi8, _mm_xor_si128, _mm_aesenc_si128,
    _mm_aesenclast_si128, _mm_aeskeygenassist_si128, _mm_castsi128_ps, _mm_castps_si128,
    _mm_shuffle_ps, _mm_set_epi8, _mm_set_epi64x, _mm_load_si128, _mm_loadu_si128,
    _mm_loadl_epi64, _mm_store_si128, _mm_storeu_si128, _mm_setzero_si128,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, __m128, _mm_add_epi64, _mm_shuffle_epi8, _mm_xor_si128, _mm_aesenc_si128,
    _mm_aesenclast_si128, _mm_aeskeygenassist_si128, _mm_castsi128_ps, _mm_castps_si128,
    _mm_shuffle_ps, _mm_set_epi8, _mm_set_epi64x, _mm_load_si128, _mm_loadu_si128,
    _mm_loadl_epi64, _mm_store_si128, _mm_storeu_si128, _mm_setzero_si128,
};
pub type size_t = usize;
pub type uint8_t = u8;
pub type uint64_t = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct aes256ctr_ctx {
    pub rkeys: [__m128i; 16],
    pub n: __m128i,
}
#[inline]
unsafe extern "C" fn aesni_encrypt4(
    mut out: *mut uint8_t,
    mut n: *mut __m128i,
    mut rkeys: *const __m128i,
) {
    let mut f: __m128i = _mm_setzero_si128();
    let mut f0: __m128i = _mm_setzero_si128();
    let mut f1: __m128i = _mm_setzero_si128();
    let mut f2: __m128i = _mm_setzero_si128();
    let mut f3: __m128i = _mm_setzero_si128();
    let idx: __m128i = _mm_set_epi8(
        8 as ::core::ffi::c_char,
        9 as ::core::ffi::c_char,
        10 as ::core::ffi::c_char,
        11 as ::core::ffi::c_char,
        12 as ::core::ffi::c_char,
        13 as ::core::ffi::c_char,
        14 as ::core::ffi::c_char,
        15 as ::core::ffi::c_char,
        7 as ::core::ffi::c_char,
        6 as ::core::ffi::c_char,
        5 as ::core::ffi::c_char,
        4 as ::core::ffi::c_char,
        3 as ::core::ffi::c_char,
        2 as ::core::ffi::c_char,
        1 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
    ) as __m128i;
    f = _mm_load_si128(n);
    f0 = _mm_shuffle_epi8(
        _mm_add_epi64(
            f,
            _mm_set_epi64x(0 as ::core::ffi::c_longlong, 0 as ::core::ffi::c_longlong),
        ),
        idx,
    );
    f1 = _mm_shuffle_epi8(
        _mm_add_epi64(
            f,
            _mm_set_epi64x(1 as ::core::ffi::c_longlong, 0 as ::core::ffi::c_longlong),
        ),
        idx,
    );
    f2 = _mm_shuffle_epi8(
        _mm_add_epi64(
            f,
            _mm_set_epi64x(2 as ::core::ffi::c_longlong, 0 as ::core::ffi::c_longlong),
        ),
        idx,
    );
    f3 = _mm_shuffle_epi8(
        _mm_add_epi64(
            f,
            _mm_set_epi64x(3 as ::core::ffi::c_longlong, 0 as ::core::ffi::c_longlong),
        ),
        idx,
    );
    _mm_store_si128(
        n,
        _mm_add_epi64(
            f,
            _mm_set_epi64x(4 as ::core::ffi::c_longlong, 0 as ::core::ffi::c_longlong),
        ),
    );
    f = _mm_load_si128(rkeys.offset(0 as ::core::ffi::c_int as isize) as *const __m128i);
    f0 = _mm_xor_si128(f0, f);
    f1 = _mm_xor_si128(f1, f);
    f2 = _mm_xor_si128(f2, f);
    f3 = _mm_xor_si128(f3, f);
    let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while i < 14 as ::core::ffi::c_int {
        f = _mm_load_si128(rkeys.offset(i as isize) as *const __m128i);
        f0 = _mm_aesenc_si128(f0, f);
        f1 = _mm_aesenc_si128(f1, f);
        f2 = _mm_aesenc_si128(f2, f);
        f3 = _mm_aesenc_si128(f3, f);
        i += 1;
    }
    f = _mm_load_si128(
        rkeys.offset(14 as ::core::ffi::c_int as isize) as *const __m128i,
    );
    f0 = _mm_aesenclast_si128(f0, f);
    f1 = _mm_aesenclast_si128(f1, f);
    f2 = _mm_aesenclast_si128(f2, f);
    f3 = _mm_aesenclast_si128(f3, f);
    _mm_storeu_si128(out.offset(0 as ::core::ffi::c_int as isize) as *mut __m128i, f0);
    _mm_storeu_si128(out.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i, f1);
    _mm_storeu_si128(out.offset(32 as ::core::ffi::c_int as isize) as *mut __m128i, f2);
    _mm_storeu_si128(out.offset(48 as ::core::ffi::c_int as isize) as *mut __m128i, f3);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aes256ctr_init(
    mut state: *mut aes256ctr_ctx,
    mut key: *const uint8_t,
    mut nonce: uint64_t,
) {
    let mut key0: __m128i = _mm_setzero_si128();
    let mut key1: __m128i = _mm_setzero_si128();
    let mut temp0: __m128i = _mm_setzero_si128();
    let mut temp1: __m128i = _mm_setzero_si128();
    let mut temp2: __m128i = _mm_setzero_si128();
    let mut temp4: __m128i = _mm_setzero_si128();
    let mut idx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    key0 = _mm_loadu_si128(key.offset(0 as ::core::ffi::c_int as isize) as *mut __m128i);
    key1 = _mm_loadu_si128(
        key.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i,
    );
    (*state).n = _mm_loadl_epi64(&raw mut nonce as *mut __m128i);
    let fresh0 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh0 as usize] = key0;
    temp0 = key0;
    temp2 = key1;
    temp4 = _mm_setzero_si128();
    temp1 = _mm_aeskeygenassist_si128(temp2, 0x1 as ::core::ffi::c_int);
    let fresh1 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh1 as usize] = temp2;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xff as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp0, 0x1 as ::core::ffi::c_int);
    let fresh2 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh2 as usize] = temp0;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xaa as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp2, 0x2 as ::core::ffi::c_int);
    let fresh3 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh3 as usize] = temp2;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xff as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp0, 0x2 as ::core::ffi::c_int);
    let fresh4 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh4 as usize] = temp0;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xaa as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp2, 0x4 as ::core::ffi::c_int);
    let fresh5 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh5 as usize] = temp2;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xff as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp0, 0x4 as ::core::ffi::c_int);
    let fresh6 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh6 as usize] = temp0;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xaa as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp2, 0x8 as ::core::ffi::c_int);
    let fresh7 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh7 as usize] = temp2;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xff as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp0, 0x8 as ::core::ffi::c_int);
    let fresh8 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh8 as usize] = temp0;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xaa as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp2, 0x10 as ::core::ffi::c_int);
    let fresh9 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh9 as usize] = temp2;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xff as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp0, 0x10 as ::core::ffi::c_int);
    let fresh10 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh10 as usize] = temp0;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xaa as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp2, 0x20 as ::core::ffi::c_int);
    let fresh11 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh11 as usize] = temp2;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xff as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp0, 0x20 as ::core::ffi::c_int);
    let fresh12 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh12 as usize] = temp0;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp2),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xaa as ::core::ffi::c_int,
        ),
    );
    temp2 = _mm_xor_si128(temp2, temp1);
    temp1 = _mm_aeskeygenassist_si128(temp2, 0x40 as ::core::ffi::c_int);
    let fresh13 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh13 as usize] = temp2;
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x10 as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp4 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp4),
            _mm_castsi128_ps(temp0),
            0x8c as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp4);
    temp1 = _mm_castps_si128(
        _mm_shuffle_ps(
            _mm_castsi128_ps(temp1),
            _mm_castsi128_ps(temp1),
            0xff as ::core::ffi::c_int,
        ),
    );
    temp0 = _mm_xor_si128(temp0, temp1);
    let fresh14 = idx;
    idx = idx + 1;
    (*state).rkeys[fresh14 as usize] = temp0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aes256ctr_squeezeblocks(
    mut out: *mut uint8_t,
    mut nblocks: size_t,
    mut state: *mut aes256ctr_ctx,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < nblocks {
        aesni_encrypt4(
            out as *mut uint8_t,
            &raw mut (*state).n,
            &raw mut (*state).rkeys as *mut __m128i as *const __m128i,
        );
        out = out.offset(64 as ::core::ffi::c_int as isize);
        i = i.wrapping_add(1);
    }
}
