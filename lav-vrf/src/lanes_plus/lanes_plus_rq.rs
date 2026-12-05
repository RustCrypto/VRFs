pub type size_t = usize;
pub type int32_t = i32;
pub type uint32_t = u32;
pub type int64_t = i64;
pub type uint64_t = u64;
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
static mut lanes_plus_q0: uint64_t = 61 as uint64_t;
static mut lanes_plus_p: uint64_t = 2281701377 as uint64_t;
static mut lanes_plus_q: uint64_t = 0;
#[inline]
unsafe extern "C" fn con_sub(x: uint64_t, q: uint64_t) -> uint64_t {
    return x
        .wrapping_sub(
            (1 as uint64_t ^ x.wrapping_sub(q) >> 63 as ::core::ffi::c_int)
                .wrapping_neg() & q,
        );
}
#[inline]
unsafe extern "C" fn con_add(x: uint64_t, q: uint64_t) -> uint64_t {
    return x.wrapping_add((x >> 63 as ::core::ffi::c_int).wrapping_neg() & q);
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
unsafe extern "C" fn lanes_plus_modq0(a: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, 302405640552615601 as uint64_t, lanes_plus_q0);
}
#[inline]
unsafe extern "C" fn lanes_plus_modp_plantard(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard(a, b, 5206161166958592001 as uint64_t, lanes_plus_p);
}
#[inline]
unsafe extern "C" fn lanes_plus_modp_plantard_const(
    a: uint64_t,
    b: uint64_t,
) -> uint64_t {
    return lanes_plantard(a, b, 1 as uint64_t, lanes_plus_p);
}
#[inline]
unsafe extern "C" fn lanes_plus_modp_plantard_convert(a: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, 12191446746712278813 as uint64_t, lanes_plus_p);
}
#[inline]
unsafe extern "C" fn lanes_plus_modp(a: uint64_t) -> uint64_t {
    return lanes_plus_modp_plantard_convert(lanes_plus_modp_plantard(a, 1 as uint64_t));
}
#[inline]
unsafe extern "C" fn lanes_plus_modp_then_convert(a: uint64_t) -> uint64_t {
    return lanes_plantard_const(
        lanes_plus_modp_plantard(a, 1 as uint64_t),
        17887517681337949457 as uint64_t,
        lanes_plus_p,
    );
}
#[inline]
unsafe extern "C" fn lanes_plus_modq_crt_to_zz(
    z_q0: uint64_t,
    z_p: uint64_t,
) -> uint64_t {
    let mut x: uint64_t = lanes_plus_modq0(z_q0);
    return x
        .wrapping_add(
            lanes_plus_q0
                .wrapping_mul(
                    lanes_plus_modp_plantard_convert(
                        lanes_plantard_const(
                            lanes_plus_modp_plantard(z_p, 1 as uint64_t)
                                .wrapping_sub(x)
                                .wrapping_add(lanes_plus_p),
                            9157516120954838369 as uint64_t,
                            lanes_plus_p,
                        ),
                    ),
                ),
        );
}
#[inline]
unsafe extern "C" fn lanes_plus_modq_crt_to_rounding(
    z_q0: uint64_t,
    z_p: uint64_t,
) -> uint64_t {
    let mut x: uint64_t = lanes_plus_modq0(z_q0);
    return lanes_plus_modp_plantard_convert(
        lanes_plantard_const(
            lanes_plus_modp_plantard(z_p, 1 as uint64_t)
                .wrapping_sub(x)
                .wrapping_add(lanes_plus_p),
            9157516120954838369 as uint64_t,
            lanes_plus_p,
        ),
    );
}
unsafe extern "C" fn rq0_mul(
    mut out: *mut int32_t,
    mut a: *const int32_t,
    mut b: *const int32_t,
) {
    let mut c: [int32_t; 64] = [0 as ::core::ffi::c_int; 64];
    let mut z: [int32_t; 32] = [0 as ::core::ffi::c_int; 32];
    let mut a1: [int32_t; 16] = [0; 16];
    let mut b1: [int32_t; 16] = [0; 16];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut x: int32_t = 0;
    let q0: uint32_t = lanes_plus_q0.wrapping_mul(1889 as uint64_t) as uint32_t;
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        a1[i as usize] = *a.offset(i as isize)
            - *a
                .offset(
                    i
                        .wrapping_add(
                            (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                as size_t,
                        ) as isize,
                );
        b1[i as usize] = *b
            .offset(
                i
                    .wrapping_add(
                        (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t,
                    ) as isize,
            ) - *b.offset(i as isize);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        j = 0 as size_t;
        while j < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
            c[i.wrapping_add(j) as usize] = c[i.wrapping_add(j) as usize]
                + *a.offset(i as isize) * *b.offset(j as isize);
            c[i.wrapping_add(j).wrapping_add(32 as size_t) as usize] = c[i
                .wrapping_add(j)
                .wrapping_add(32 as size_t) as usize]
                + *a
                    .offset(
                        i
                            .wrapping_add(
                                (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                    as size_t,
                            ) as isize,
                    )
                    * *b
                        .offset(
                            j
                                .wrapping_add(
                                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                        as size_t,
                                ) as isize,
                        );
            z[i.wrapping_add(j) as usize] = z[i.wrapping_add(j) as usize]
                + a1[i as usize] * b1[j as usize];
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        x = c[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t)
            as usize] + c[i.wrapping_add(32 as size_t) as usize];
        c[i.wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t)
            as usize] = x + c[i as usize] + z[i as usize];
        c[i.wrapping_add(32 as size_t) as usize] = x
            + c[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int
                        * 3 as ::core::ffi::c_int) as size_t,
                ) as usize]
            + z[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t,
                ) as usize];
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        *out.offset(i as isize) = lanes_plus_modq0(
            ((c[i as usize] - c[i.wrapping_add(32 as size_t) as usize]) as uint32_t)
                .wrapping_add(q0) as uint64_t,
        ) as int32_t;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn rp_mul(
    mut out: *mut int64_t,
    mut a: *const int64_t,
    mut b: *const int64_t,
) {
    let mut c: [int64_t; 64] = [
        0 as ::core::ffi::c_int as int64_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut z: [int64_t; 32] = [
        0 as ::core::ffi::c_int as int64_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut a1: [int64_t; 16] = [0; 16];
    let mut b1: [int64_t; 16] = [0; 16];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut x: int64_t = 0;
    let p0: uint64_t = lanes_plus_p.wrapping_mul(64 as uint64_t);
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        a1[i as usize] = con_add(
            (*a.offset(i as isize)
                - *a
                    .offset(
                        i
                            .wrapping_add(
                                (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                    as size_t,
                            ) as isize,
                    )) as uint64_t,
            lanes_plus_p,
        ) as int64_t;
        b1[i as usize] = con_add(
            (*b
                .offset(
                    i
                        .wrapping_add(
                            (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                as size_t,
                        ) as isize,
                ) - *b.offset(i as isize)) as uint64_t,
            lanes_plus_p,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        j = 0 as size_t;
        while j < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
            c[i.wrapping_add(j) as usize] = (c[i.wrapping_add(j) as usize] as uint64_t)
                .wrapping_add(
                    lanes_plus_modp_plantard(
                        *a.offset(i as isize) as uint64_t,
                        *b.offset(j as isize) as uint64_t,
                    ),
                ) as int64_t;
            c[i.wrapping_add(j).wrapping_add(32 as size_t) as usize] = (c[i
                .wrapping_add(j)
                .wrapping_add(32 as size_t) as usize] as uint64_t)
                .wrapping_add(
                    lanes_plus_modp_plantard(
                        *a
                            .offset(
                                i
                                    .wrapping_add(
                                        (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                            as size_t,
                                    ) as isize,
                            ) as uint64_t,
                        *b
                            .offset(
                                j
                                    .wrapping_add(
                                        (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                            as size_t,
                                    ) as isize,
                            ) as uint64_t,
                    ),
                ) as int64_t;
            z[i.wrapping_add(j) as usize] = (z[i.wrapping_add(j) as usize] as uint64_t)
                .wrapping_add(
                    lanes_plus_modp_plantard(
                        a1[i as usize] as uint64_t,
                        b1[j as usize] as uint64_t,
                    ),
                ) as int64_t;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        x = c[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t)
            as usize] + c[i.wrapping_add(32 as size_t) as usize];
        c[i.wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t)
            as usize] = x + c[i as usize] + z[i as usize];
        c[i.wrapping_add(32 as size_t) as usize] = x
            + c[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int
                        * 3 as ::core::ffi::c_int) as size_t,
                ) as usize]
            + z[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t,
                ) as usize];
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        *out.offset(i as isize) = lanes_plus_modp(
            ((c[i as usize] - c[i.wrapping_add(32 as size_t) as usize]) as uint64_t)
                .wrapping_add(p0),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
static mut inv_n: uint64_t = 17870283321658773263 as uint64_t;
static mut root: [uint64_t; 32] = [
    0 as ::core::ffi::c_int as uint64_t,
    2783139825253419406 as ::core::ffi::c_ulonglong,
    3911378489849582285 as ::core::ffi::c_ulonglong,
    13739625824342667076 as ::core::ffi::c_ulonglong,
    4994613084452191226 as ::core::ffi::c_ulonglong,
    16297715451121493485 as ::core::ffi::c_ulonglong,
    4051950905875537496 as ::core::ffi::c_ulonglong,
    4070360109897766091 as ::core::ffi::c_ulonglong,
    16360022090938337443 as ::core::ffi::c_ulonglong,
    1260801841781336139 as ::core::ffi::c_ulonglong,
    12347148887385238591 as ::core::ffi::c_ulonglong,
    10108794226251210854 as ::core::ffi::c_ulonglong,
    4446540784799406064 as ::core::ffi::c_ulonglong,
    2107078276361782921 as ::core::ffi::c_ulonglong,
    11253043720455412487 as ::core::ffi::c_ulonglong,
    10393881066195588874 as ::core::ffi::c_ulonglong,
    1753865598974529551 as ::core::ffi::c_ulonglong,
    8200875624690353608 as ::core::ffi::c_ulonglong,
    3075946716311312389 as ::core::ffi::c_ulonglong,
    7243959789694319171 as ::core::ffi::c_ulonglong,
    15736952046595310287 as ::core::ffi::c_ulonglong,
    11676164697241627020 as ::core::ffi::c_ulonglong,
    10221969561304064888 as ::core::ffi::c_ulonglong,
    17610057482526632308 as ::core::ffi::c_ulonglong,
    14775384477036034218 as ::core::ffi::c_ulonglong,
    11997607818876581650 as ::core::ffi::c_ulonglong,
    15850513722546204792 as ::core::ffi::c_ulonglong,
    1617940859020368167 as ::core::ffi::c_ulonglong,
    13340419621597671200 as ::core::ffi::c_ulonglong,
    14996773544331067353 as ::core::ffi::c_ulonglong,
    14483582337489380100 as ::core::ffi::c_ulonglong,
    14136608636715099242 as ::core::ffi::c_ulonglong,
];
static mut root_inv: [uint64_t; 32] = [
    0 as ::core::ffi::c_int as uint64_t,
    7983477412708759476 as ::core::ffi::c_ulonglong,
    4707118249366884541 as ::core::ffi::c_ulonglong,
    14535365583859969332 as ::core::ffi::c_ulonglong,
    14376383963811785526 as ::core::ffi::c_ulonglong,
    14394793167834014121 as ::core::ffi::c_ulonglong,
    2149028622588058132 as ::core::ffi::c_ulonglong,
    13452130989257360391 as ::core::ffi::c_ulonglong,
    8052863007513962743 as ::core::ffi::c_ulonglong,
    7193700353254139130 as ::core::ffi::c_ulonglong,
    16339665797347768696 as ::core::ffi::c_ulonglong,
    14000203288910145553 as ::core::ffi::c_ulonglong,
    8337949847458340763 as ::core::ffi::c_ulonglong,
    6099595186324313026 as ::core::ffi::c_ulonglong,
    17185942231928215478 as ::core::ffi::c_ulonglong,
    2086721982771214174 as ::core::ffi::c_ulonglong,
    4310135436994452375 as ::core::ffi::c_ulonglong,
    3963161736220171517 as ::core::ffi::c_ulonglong,
    3449970529378484264 as ::core::ffi::c_ulonglong,
    5106324452111880417 as ::core::ffi::c_ulonglong,
    16828803214689183450 as ::core::ffi::c_ulonglong,
    2596230351163346825 as ::core::ffi::c_ulonglong,
    6449136254832969967 as ::core::ffi::c_ulonglong,
    3671359596673517399 as ::core::ffi::c_ulonglong,
    836686591182919309 as ::core::ffi::c_ulonglong,
    8224774512405486729 as ::core::ffi::c_ulonglong,
    6770579376467924597 as ::core::ffi::c_ulonglong,
    2709792027114241330 as ::core::ffi::c_ulonglong,
    11202784284015232446 as ::core::ffi::c_ulonglong,
    15370797357398239228 as ::core::ffi::c_ulonglong,
    10245868449019198009 as ::core::ffi::c_ulonglong,
    16692878474735022066 as ::core::ffi::c_ulonglong,
];
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rp_ntt(mut a: *mut int64_t) {
    let mut t: uint64_t = (32 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        as uint64_t;
    let mut m: uint64_t = 0;
    let mut i: uint64_t = 0;
    let mut j: uint64_t = 0;
    let mut j1: uint64_t = 0;
    let mut j2: uint64_t = 0;
    let mut x: uint64_t = 0;
    let mut u: uint64_t = 0;
    j = 0 as uint64_t;
    while j < t {
        x = *a.offset(j as isize) as uint64_t;
        u = lanes_plus_modp_plantard_const(
            *a.offset(j.wrapping_add(t) as isize) as uint64_t,
            root[1 as ::core::ffi::c_int as usize],
        );
        *a.offset(j as isize) = con_sub(x.wrapping_add(u), lanes_plus_p) as int64_t;
        *a.offset(j.wrapping_add(t) as isize) = con_add(x.wrapping_sub(u), lanes_plus_p)
            as int64_t;
        j = j.wrapping_add(1);
    }
    m = 2 as uint64_t;
    while m < (32 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as uint64_t {
        t >>= 1 as ::core::ffi::c_int;
        i = 0 as uint64_t;
        while i < m {
            j1 = i.wrapping_mul(t) << 1 as ::core::ffi::c_int;
            j2 = j1.wrapping_add(t).wrapping_sub(1 as uint64_t);
            j = j1;
            while j <= j2 {
                x = *a.offset(j as isize) as uint64_t;
                u = lanes_plus_modp_plantard_const(
                    *a.offset(j.wrapping_add(t) as isize) as uint64_t,
                    root[m.wrapping_add(i) as usize],
                );
                *a.offset(j as isize) = con_sub(x.wrapping_add(u), lanes_plus_p)
                    as int64_t;
                *a.offset(j.wrapping_add(t) as isize) = con_add(
                    x.wrapping_sub(u),
                    lanes_plus_p,
                ) as int64_t;
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        m <<= 1 as ::core::ffi::c_int;
    }
    i = 0 as uint64_t;
    while i < m {
        j = i << 1 as ::core::ffi::c_int;
        x = *a.offset(j as isize) as uint64_t;
        u = lanes_plus_modp_plantard_const(
            *a.offset(j.wrapping_add(1 as uint64_t) as isize) as uint64_t,
            root[m.wrapping_add(i) as usize],
        );
        *a.offset(j as isize) = con_sub(x.wrapping_add(u), lanes_plus_p) as int64_t;
        *a.offset(j.wrapping_add(1 as uint64_t) as isize) = con_add(
            x.wrapping_sub(u),
            lanes_plus_p,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rp_intt(mut a: *mut int64_t) {
    let mut t: uint64_t = 2 as uint64_t;
    let mut m: uint64_t = 0;
    let mut i: uint64_t = 0;
    let mut j: uint64_t = 0;
    let mut j1: uint64_t = 0;
    let mut j2: uint64_t = 0;
    let mut h: uint64_t = (32 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        as uint64_t;
    let mut x: uint64_t = 0;
    let mut y: uint64_t = 0;
    i = 0 as uint64_t;
    while i < h {
        j = i << 1 as ::core::ffi::c_int;
        x = con_sub(
            (*a.offset(j as isize) + *a.offset(j.wrapping_add(1 as uint64_t) as isize))
                as uint64_t,
            lanes_plus_p,
        );
        y = con_add(
            (*a.offset(j as isize) - *a.offset(j.wrapping_add(1 as uint64_t) as isize))
                as uint64_t,
            lanes_plus_p,
        );
        *a.offset(j as isize) = x as int64_t;
        *a.offset(j.wrapping_add(1 as uint64_t) as isize) = lanes_plus_modp_plantard_const(
            y,
            root_inv[h.wrapping_add(i) as usize],
        ) as int64_t;
        i = i.wrapping_add(1);
    }
    m = (32 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as uint64_t;
    while m > 2 as uint64_t {
        j1 = 0 as uint64_t;
        h >>= 1 as ::core::ffi::c_int;
        i = 0 as uint64_t;
        while i < h {
            j2 = j1.wrapping_add(t).wrapping_sub(1 as uint64_t);
            j = j1;
            while j <= j2 {
                x = con_sub(
                    (*a.offset(j as isize) + *a.offset(j.wrapping_add(t) as isize))
                        as uint64_t,
                    lanes_plus_p,
                );
                y = con_add(
                    (*a.offset(j as isize) - *a.offset(j.wrapping_add(t) as isize))
                        as uint64_t,
                    lanes_plus_p,
                );
                *a.offset(j as isize) = x as int64_t;
                *a.offset(j.wrapping_add(t) as isize) = lanes_plus_modp_plantard_const(
                    y,
                    root_inv[h.wrapping_add(i) as usize],
                ) as int64_t;
                j = j.wrapping_add(1);
            }
            j1 = j1.wrapping_add(t << 1 as ::core::ffi::c_int);
            i = i.wrapping_add(1);
        }
        t <<= 1 as ::core::ffi::c_int;
        m >>= 1 as ::core::ffi::c_int;
    }
    j = 0 as uint64_t;
    while j < t {
        x = con_sub(
            (*a.offset(j as isize) + *a.offset(j.wrapping_add(t) as isize)) as uint64_t,
            lanes_plus_p,
        );
        y = con_add(
            (*a.offset(j as isize) - *a.offset(j.wrapping_add(t) as isize)) as uint64_t,
            lanes_plus_p,
        );
        *a.offset(j as isize) = lanes_plus_modp_plantard_const(x, inv_n) as int64_t;
        *a.offset(j.wrapping_add(t) as isize) = lanes_plus_modp_plantard_const(
            y,
            root_inv[1 as ::core::ffi::c_int as usize],
        ) as int64_t;
        j = j.wrapping_add(1);
    }
}
unsafe extern "C" fn rp_pointwise_mul(
    mut out: *mut int64_t,
    mut a: *const int64_t,
    mut b: *const int64_t,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        *out.offset(i as isize) = lanes_plus_modp_plantard(
            *a.offset(i as isize) as uint64_t,
            *b.offset(i as isize) as uint64_t,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_mul(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
) {
    rq0_mul(
        &raw mut (*out).poly_q0 as *mut int32_t,
        &raw const (*a).poly_q0 as *const int32_t,
        &raw const (*b).poly_q0 as *const int32_t,
    );
    rp_mul(
        &raw mut (*out).poly_p as *mut int64_t,
        &raw const (*a).poly_p as *const int64_t,
        &raw const (*b).poly_p as *const int64_t,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_mul_ntt(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
) {
    rq0_mul(
        &raw mut (*out).poly_q0 as *mut int32_t,
        &raw const (*a).poly_q0 as *const int32_t,
        &raw const (*b).poly_q0 as *const int32_t,
    );
    rp_pointwise_mul(
        &raw mut (*out).poly_p as *mut int64_t,
        &raw const (*a).poly_p as *const int64_t,
        &raw const (*b).poly_p as *const int64_t,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_modq(mut a: *mut LANES_PLUS_Rq_CRT) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        (*a).poly_q0[i as usize] = lanes_plus_modq0((*a).poly_q0[i as usize] as uint64_t)
            as int32_t;
        (*a).poly_p[i as usize] = lanes_plus_modp((*a).poly_p[i as usize] as uint64_t)
            as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_add_nomodq(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        (*out).poly_q0[i as usize] = (*a).poly_q0[i as usize] + (*b).poly_q0[i as usize];
        (*out).poly_p[i as usize] = (*a).poly_p[i as usize] + (*b).poly_p[i as usize];
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_add(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
) {
    lanes_plus_rq_crt_add_nomodq(out, a, b);
    lanes_plus_rq_crt_modq(out);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_sub_nomodq(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        (*out).poly_q0[i as usize] = (((*a).poly_q0[i as usize]
            - (*b).poly_q0[i as usize]) as uint64_t)
            .wrapping_add(lanes_plus_q0) as int32_t;
        (*out).poly_p[i as usize] = (((*a).poly_p[i as usize] - (*b).poly_p[i as usize])
            as uint64_t)
            .wrapping_add(lanes_plus_p) as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_sub(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
) {
    lanes_plus_rq_crt_sub_nomodq(out, a, b);
    lanes_plus_rq_crt_modq(out);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_inner_product_nomodq(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
    len: size_t,
) {
    let mut i: size_t = 0;
    let mut buf: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    lanes_plus_rq_crt_mul(out, a, b);
    i = 1 as size_t;
    while i < len {
        lanes_plus_rq_crt_mul(&raw mut buf, a.offset(i as isize), b.offset(i as isize));
        lanes_plus_rq_crt_add_nomodq(out, out, &raw mut buf);
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_inner_product(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
    len: size_t,
) {
    lanes_plus_rq_crt_inner_product_nomodq(out, a, b, len);
    lanes_plus_rq_crt_modq(out);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_inner_product_nomodq_ntt(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
    len: size_t,
) {
    let mut i: size_t = 0;
    let mut buf: LANES_PLUS_Rq_CRT = LANES_PLUS_Rq_CRT {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    lanes_plus_rq_crt_mul_ntt(out, a, b);
    i = 1 as size_t;
    while i < len {
        lanes_plus_rq_crt_mul_ntt(
            &raw mut buf,
            a.offset(i as isize),
            b.offset(i as isize),
        );
        lanes_plus_rq_crt_add_nomodq(out, out, &raw mut buf);
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_crt_inner_product_ntt(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut a: *const LANES_PLUS_Rq_CRT,
    mut b: *const LANES_PLUS_Rq_CRT,
    len: size_t,
) {
    lanes_plus_rq_crt_inner_product_nomodq_ntt(out, a, b, len);
    lanes_plus_rq_crt_modq(out);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rq_to_crt(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut in_0: *const LANES_PLUS_Rq,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        let mut x: uint64_t = con_add(
            (*in_0).poly[i as usize] as uint64_t,
            lanes_plus_q,
        );
        (*out).poly_q0[i as usize] = lanes_plus_modq0(x) as int32_t;
        (*out).poly_p[i as usize] = lanes_plus_modp_then_convert(x) as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_crt_to_rq(
    mut out: *mut LANES_PLUS_Rq,
    mut in_0: *const LANES_PLUS_Rq_CRT,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        (*out).poly[i as usize] = lanes_plus_modq_crt_to_zz(
            (*in_0).poly_q0[i as usize] as uint64_t,
            (*in_0).poly_p[i as usize] as uint64_t,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_crt_to_rounding(
    mut out: *mut LANES_PLUS_Rq,
    mut in_0: *const LANES_PLUS_Rq_CRT,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        (*out).poly[i as usize] = lanes_plus_modq_crt_to_rounding(
            (*in_0).poly_q0[i as usize] as uint64_t,
            (*in_0).poly_p[i as usize] as uint64_t,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_rounding_mulq0_to_crt(
    mut out: *mut LANES_PLUS_Rq_CRT,
    mut in_0: *const LANES_PLUS_Rq,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        (*out).poly_q0[i as usize] = 0 as ::core::ffi::c_int as int32_t;
        (*out).poly_p[i as usize] = lanes_plus_modp_then_convert(
            lanes_plus_q0.wrapping_mul((*in_0).poly[i as usize] as uint64_t),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_r_mul(
    mut out: *mut LANES_PLUS_Rq,
    mut a: *const LANES_PLUS_Rq,
    mut b: *const LANES_PLUS_Rq,
) {
    let mut c: [int64_t; 64] = [
        0 as ::core::ffi::c_int as int64_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut z: [int64_t; 32] = [
        0 as ::core::ffi::c_int as int64_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut a1: [int64_t; 16] = [0; 16];
    let mut b1: [int64_t; 16] = [0; 16];
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut x: int64_t = 0;
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        a1[i as usize] = (*a).poly[i as usize]
            - (*a)
                .poly[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t,
                ) as usize];
        b1[i as usize] = (*b)
            .poly[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t)
            as usize] - (*b).poly[i as usize];
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        j = 0 as size_t;
        while j < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
            c[i.wrapping_add(j) as usize] = c[i.wrapping_add(j) as usize]
                + (*a).poly[i as usize] * (*b).poly[j as usize];
            c[i.wrapping_add(j).wrapping_add(32 as size_t) as usize] = c[i
                .wrapping_add(j)
                .wrapping_add(32 as size_t) as usize]
                + (*a)
                    .poly[i
                    .wrapping_add(
                        (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t,
                    ) as usize]
                    * (*b)
                        .poly[j
                        .wrapping_add(
                            (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                as size_t,
                        ) as usize];
            z[i.wrapping_add(j) as usize] = z[i.wrapping_add(j) as usize]
                + a1[i as usize] * b1[j as usize];
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        x = c[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t)
            as usize] + c[i.wrapping_add(32 as size_t) as usize];
        c[i.wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t)
            as usize] = x + c[i as usize] + z[i as usize];
        c[i.wrapping_add(32 as size_t) as usize] = x
            + c[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int
                        * 3 as ::core::ffi::c_int) as size_t,
                ) as usize]
            + z[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t,
                ) as usize];
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 32 as size_t {
        (*out).poly[i as usize] = c[i as usize]
            - c[i.wrapping_add(32 as size_t) as usize];
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lanes_plus_r_add(
    mut out: *mut LANES_PLUS_Rq,
    mut a: *const LANES_PLUS_Rq,
    mut b: *const LANES_PLUS_Rq,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        (*out).poly[i as usize] = (*a).poly[i as usize] + (*b).poly[i as usize];
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn run_static_initializers() {
    lanes_plus_q = lanes_plus_q0.wrapping_mul(lanes_plus_p);
}
#[used]
#[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array"))]
#[cfg_attr(target_os = "windows", unsafe(link_section = ".CRT$XIB"))]
#[cfg_attr(target_os = "macos", unsafe(link_section = "__DATA,__mod_init_func"))]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
