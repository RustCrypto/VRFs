pub type size_t = usize;
pub type int32_t = i32;
pub type uint32_t = u32;
pub type int64_t = i64;
pub type uint64_t = u64;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct LANES_PLUS_Rq {
    pub poly: [int64_t; 32],
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct LANES_PLUS_Rq_CRT {
    pub poly_q0: [int32_t; 32],
    pub poly_p: [int64_t; 32],
}
static lanes_plus_q0: uint64_t = 61 as uint64_t;
static lanes_plus_p: uint64_t = 2281701377 as uint64_t;
static lanes_plus_q: uint64_t = lanes_plus_q0 * lanes_plus_p;
#[inline]
fn con_sub(x: uint64_t, q: uint64_t) -> uint64_t {
    return x
        .wrapping_sub(
            (1 as uint64_t ^ x.wrapping_sub(q) >> 63 as ::core::ffi::c_int)
                .wrapping_neg() & q,
        );
}
#[inline]
fn con_add(x: uint64_t, q: uint64_t) -> uint64_t {
    return x.wrapping_add((x >> 63 as ::core::ffi::c_int).wrapping_neg() & q);
}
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
pub(crate) fn lanes_plus_modq0(a: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, 302405640552615601 as uint64_t, lanes_plus_q0);
}
#[inline]
fn lanes_plus_modp_plantard(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard(a, b, 5206161166958592001 as uint64_t, lanes_plus_p);
}
#[inline]
fn lanes_plus_modp_plantard_const(
    a: uint64_t,
    b: uint64_t,
) -> uint64_t {
    return lanes_plantard(a, b, 1 as uint64_t, lanes_plus_p);
}
#[inline]
fn lanes_plus_modp_plantard_convert(a: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, 12191446746712278813 as uint64_t, lanes_plus_p);
}
#[inline]
pub(crate) fn lanes_plus_modp(a: uint64_t) -> uint64_t {
    return lanes_plus_modp_plantard_convert(lanes_plus_modp_plantard(a, 1 as uint64_t));
}
#[inline]
fn lanes_plus_modp_then_convert(a: uint64_t) -> uint64_t {
    return lanes_plantard_const(
        lanes_plus_modp_plantard(a, 1 as uint64_t),
        17887517681337949457 as uint64_t,
        lanes_plus_p,
    );
}
#[inline]
fn lanes_plus_modq_crt_to_zz(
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
fn lanes_plus_modq_crt_to_rounding(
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
fn rq0_mul(
    out: &mut [int32_t; 32],
    a: &[int32_t; 32],
    b: &[int32_t; 32],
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
        a1[i as usize] = a[i] - a[i + 16];
        b1[i as usize] = b[i + 16] - b[i];
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        j = 0 as size_t;
        while j < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
            c[i.wrapping_add(j) as usize] = c[i.wrapping_add(j) as usize]
                + a[i] * b[j];
            c[i.wrapping_add(j).wrapping_add(32 as size_t) as usize] = c[i
                .wrapping_add(j)
                .wrapping_add(32 as size_t) as usize]
                + a[i + 16]
                    * b[j + 16];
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
        out[i] = lanes_plus_modq0(
            ((c[i as usize] - c[i.wrapping_add(32 as size_t) as usize]) as uint32_t)
                .wrapping_add(q0) as uint64_t,
        ) as int32_t;
        i = i.wrapping_add(1);
    }
}
fn rp_mul(
    out: &mut [int64_t; 32],
    a: &[int64_t; 32],
    b: &[int64_t; 32],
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
            (a[i]
                - a[i + 16]) as uint64_t,
            lanes_plus_p,
        ) as int64_t;
        b1[i as usize] = con_add(
            (b[i + 16] - b[i]) as uint64_t,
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
                        a[i] as uint64_t,
                        b[j] as uint64_t,
                    ),
                ) as int64_t;
            c[i.wrapping_add(j).wrapping_add(32 as size_t) as usize] = (c[i
                .wrapping_add(j)
                .wrapping_add(32 as size_t) as usize] as uint64_t)
                .wrapping_add(
                    lanes_plus_modp_plantard(
                        a[i + 16] as uint64_t,
                        b[j + 16] as uint64_t,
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
        out[i] = lanes_plus_modp(
            ((c[i as usize] - c[i.wrapping_add(32 as size_t) as usize]) as uint64_t)
                .wrapping_add(p0),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
static inv_n: uint64_t = 17870283321658773263 as uint64_t;
static root: [uint64_t; 32] = [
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
static root_inv: [uint64_t; 32] = [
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
pub fn rp_ntt(a: &mut [int64_t; 32]) {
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
        x = a[j as usize] as uint64_t;
        u = lanes_plus_modp_plantard_const(
            a[(j + t) as usize] as uint64_t,
            root[1 as ::core::ffi::c_int as usize],
        );
        a[j as usize] = con_sub(x.wrapping_add(u), lanes_plus_p) as int64_t;
        a[(j + t) as usize] = con_add(x.wrapping_sub(u), lanes_plus_p)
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
                x = a[j as usize] as uint64_t;
                u = lanes_plus_modp_plantard_const(
                    a[(j + t) as usize] as uint64_t,
                    root[m.wrapping_add(i) as usize],
                );
                a[j as usize] = con_sub(x.wrapping_add(u), lanes_plus_p)
                    as int64_t;
                a[(j + t) as usize] = con_add(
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
        x = a[j as usize] as uint64_t;
        u = lanes_plus_modp_plantard_const(
            a[(j + 1) as usize] as uint64_t,
            root[m.wrapping_add(i) as usize],
        );
        a[j as usize] = con_sub(x.wrapping_add(u), lanes_plus_p) as int64_t;
        a[(j + 1) as usize] = con_add(
            x.wrapping_sub(u),
            lanes_plus_p,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
pub fn rp_intt(a: &mut [int64_t; 32]) {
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
            (a[j as usize] + a[(j + 1) as usize])
                as uint64_t,
            lanes_plus_p,
        );
        y = con_add(
            (a[j as usize] - a[(j + 1) as usize])
                as uint64_t,
            lanes_plus_p,
        );
        a[j as usize] = x as int64_t;
        a[(j + 1) as usize] = lanes_plus_modp_plantard_const(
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
                    (a[j as usize] + a[(j + t) as usize])
                        as uint64_t,
                    lanes_plus_p,
                );
                y = con_add(
                    (a[j as usize] - a[(j + t) as usize])
                        as uint64_t,
                    lanes_plus_p,
                );
                a[j as usize] = x as int64_t;
                a[(j + t) as usize] = lanes_plus_modp_plantard_const(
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
            (a[j as usize] + a[(j + t) as usize]) as uint64_t,
            lanes_plus_p,
        );
        y = con_add(
            (a[j as usize] - a[(j + t) as usize]) as uint64_t,
            lanes_plus_p,
        );
        a[j as usize] = lanes_plus_modp_plantard_const(x, inv_n) as int64_t;
        a[(j + t) as usize] = lanes_plus_modp_plantard_const(
            y,
            root_inv[1 as ::core::ffi::c_int as usize],
        ) as int64_t;
        j = j.wrapping_add(1);
    }
}
fn rp_pointwise_mul(
    out: &mut [int64_t; 32],
    a: &[int64_t; 32],
    b: &[int64_t; 32],
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        out[i] = lanes_plus_modp_plantard(
            a[i] as uint64_t,
            b[i] as uint64_t,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
pub fn lanes_plus_rq_crt_mul(
    out: &mut LANES_PLUS_Rq_CRT,
    a: &LANES_PLUS_Rq_CRT,
    b: &LANES_PLUS_Rq_CRT,
) {
    rq0_mul(&mut out.poly_q0, &a.poly_q0, &b.poly_q0);
    rp_mul(&mut out.poly_p, &a.poly_p, &b.poly_p);
}
pub fn lanes_plus_rq_crt_mul_ntt(
    out: &mut LANES_PLUS_Rq_CRT,
    a: &LANES_PLUS_Rq_CRT,
    b: &LANES_PLUS_Rq_CRT,
) {
    rq0_mul(&mut out.poly_q0, &a.poly_q0, &b.poly_q0);
    rp_pointwise_mul(&mut out.poly_p, &a.poly_p, &b.poly_p);
}
pub fn lanes_plus_rq_crt_modq(a: &mut LANES_PLUS_Rq_CRT) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        a.poly_q0[i as usize] = lanes_plus_modq0(a.poly_q0[i as usize] as uint64_t)
            as int32_t;
        a.poly_p[i as usize] = lanes_plus_modp(a.poly_p[i as usize] as uint64_t)
            as int64_t;
        i = i.wrapping_add(1);
    }
}
pub fn lanes_plus_rq_crt_add_assign_nomodq(a: &mut LANES_PLUS_Rq_CRT, b: &LANES_PLUS_Rq_CRT) {
    for i in 0..a.poly_q0.len() {
        a.poly_q0[i] += b.poly_q0[i];
        a.poly_p[i] += b.poly_p[i];
    }
}

pub fn lanes_plus_rq_crt_add_assign(a: &mut LANES_PLUS_Rq_CRT, b: &LANES_PLUS_Rq_CRT) {
    lanes_plus_rq_crt_add_assign_nomodq(a, b);
    lanes_plus_rq_crt_modq(a);
}

pub fn lanes_plus_rq_crt_sub_assign_nomodq(a: &mut LANES_PLUS_Rq_CRT, b: &LANES_PLUS_Rq_CRT) {
    for i in 0..a.poly_q0.len() {
        a.poly_q0[i] = ((a.poly_q0[i] - b.poly_q0[i]) as u64).wrapping_add(lanes_plus_q0) as i32;
        a.poly_p[i] = ((a.poly_p[i] - b.poly_p[i]) as u64).wrapping_add(lanes_plus_p) as i64;
    }
}

pub fn lanes_plus_rq_crt_sub_assign(a: &mut LANES_PLUS_Rq_CRT, b: &LANES_PLUS_Rq_CRT) {
    lanes_plus_rq_crt_sub_assign_nomodq(a, b);
    lanes_plus_rq_crt_modq(a);
}
fn inner_product(
    out: &mut LANES_PLUS_Rq_CRT,
    a: &[LANES_PLUS_Rq_CRT],
    b: &[LANES_PLUS_Rq_CRT],
    mul: impl Fn(&mut LANES_PLUS_Rq_CRT, &LANES_PLUS_Rq_CRT, &LANES_PLUS_Rq_CRT),
) {
    assert_eq!(a.len(), b.len(), "inner product dimensions must match");
    let mut terms = a.iter().zip(b);
    let Some((a0, b0)) = terms.next() else {
        *out = LANES_PLUS_Rq_CRT::default();
        return;
    };
    mul(out, a0, b0);
    let mut term = LANES_PLUS_Rq_CRT::default();
    for (a, b) in terms {
        mul(&mut term, a, b);
        lanes_plus_rq_crt_add_assign_nomodq(out, &term);
    }
}

pub fn lanes_plus_rq_crt_inner_product_nomodq(
    out: &mut LANES_PLUS_Rq_CRT,
    a: &[LANES_PLUS_Rq_CRT],
    b: &[LANES_PLUS_Rq_CRT],
) {
    inner_product(out, a, b, lanes_plus_rq_crt_mul);
}

pub fn lanes_plus_rq_crt_inner_product(
    out: &mut LANES_PLUS_Rq_CRT,
    a: &[LANES_PLUS_Rq_CRT],
    b: &[LANES_PLUS_Rq_CRT],
) {
    lanes_plus_rq_crt_inner_product_nomodq(out, a, b);
    lanes_plus_rq_crt_modq(out);
}

pub fn lanes_plus_rq_crt_inner_product_nomodq_ntt(
    out: &mut LANES_PLUS_Rq_CRT,
    a: &[LANES_PLUS_Rq_CRT],
    b: &[LANES_PLUS_Rq_CRT],
) {
    inner_product(out, a, b, lanes_plus_rq_crt_mul_ntt);
}

pub fn lanes_plus_rq_crt_inner_product_ntt(
    out: &mut LANES_PLUS_Rq_CRT,
    a: &[LANES_PLUS_Rq_CRT],
    b: &[LANES_PLUS_Rq_CRT],
) {
    lanes_plus_rq_crt_inner_product_nomodq_ntt(out, a, b);
    lanes_plus_rq_crt_modq(out);
}
pub fn lanes_plus_rq_to_crt(
    out: &mut LANES_PLUS_Rq_CRT,
    in_0: &LANES_PLUS_Rq,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        let mut x: uint64_t = con_add(
            in_0.poly[i as usize] as uint64_t,
            lanes_plus_q,
        );
        out.poly_q0[i as usize] = lanes_plus_modq0(x) as int32_t;
        out.poly_p[i as usize] = lanes_plus_modp_then_convert(x) as int64_t;
        i = i.wrapping_add(1);
    }
}
pub fn lanes_plus_crt_to_rq(
    out: &mut LANES_PLUS_Rq,
    in_0: &LANES_PLUS_Rq_CRT,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        out.poly[i as usize] = lanes_plus_modq_crt_to_zz(
            in_0.poly_q0[i as usize] as uint64_t,
            in_0.poly_p[i as usize] as uint64_t,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
pub fn lanes_plus_crt_to_rounding(
    out: &mut LANES_PLUS_Rq,
    in_0: &LANES_PLUS_Rq_CRT,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        out.poly[i as usize] = lanes_plus_modq_crt_to_rounding(
            in_0.poly_q0[i as usize] as uint64_t,
            in_0.poly_p[i as usize] as uint64_t,
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
pub fn lanes_plus_rounding_mulq0_to_crt(
    out: &mut LANES_PLUS_Rq_CRT,
    in_0: &LANES_PLUS_Rq,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        out.poly_q0[i as usize] = 0 as ::core::ffi::c_int as int32_t;
        out.poly_p[i as usize] = lanes_plus_modp_then_convert(
            lanes_plus_q0.wrapping_mul(in_0.poly[i as usize] as uint64_t),
        ) as int64_t;
        i = i.wrapping_add(1);
    }
}
pub fn lanes_plus_r_mul(a: &LANES_PLUS_Rq, b: &LANES_PLUS_Rq) -> LANES_PLUS_Rq {
    let mut out = LANES_PLUS_Rq::default();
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
        a1[i as usize] = a.poly[i as usize]
            - a
                .poly[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t,
                ) as usize];
        b1[i as usize] = b
            .poly[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t)
            as usize] - b.poly[i as usize];
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
        j = 0 as size_t;
        while j < (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t {
            c[i.wrapping_add(j) as usize] = c[i.wrapping_add(j) as usize]
                + a.poly[i as usize] * b.poly[j as usize];
            c[i.wrapping_add(j).wrapping_add(32 as size_t) as usize] = c[i
                .wrapping_add(j)
                .wrapping_add(32 as size_t) as usize]
                + a
                    .poly[i
                    .wrapping_add(
                        (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as size_t,
                    ) as usize]
                    * b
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
        out.poly[i as usize] = c[i as usize]
            - c[i.wrapping_add(32 as size_t) as usize];
        i = i.wrapping_add(1);
    }
    out
}
pub fn lanes_plus_r_add(
    out: &mut LANES_PLUS_Rq,
    a: &LANES_PLUS_Rq,
    b: &LANES_PLUS_Rq,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < 32 as size_t {
        out.poly[i as usize] = a.poly[i as usize] + b.poly[i as usize];
        i = i.wrapping_add(1);
    }
}
