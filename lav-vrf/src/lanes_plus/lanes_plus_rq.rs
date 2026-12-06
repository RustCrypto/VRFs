use super::LANES_PLUS_Q0;

#[doc(hidden)]
pub use crate::compat::{
    LANES_PLUS_Rq, LANES_PLUS_Rq_CRT, int32_t, int64_t, size_t, uint32_t, uint64_t,
};

#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct LanesPlusRq {
    pub poly: [i64; 32],
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct LanesPlusRqCrt {
    pub poly_q0: [i32; 32],
    pub poly_p: [i64; 32],
}
const LANES_PLUS_P: u64 = 2_281_701_377;
const LANES_PLUS_Q: u64 = LANES_PLUS_Q0 * LANES_PLUS_P;
#[inline]
fn con_sub(x: u64, q: u64) -> u64 {
    return x
        .wrapping_sub(
            (1 as u64 ^ x.wrapping_sub(q) >> 63 as ::core::ffi::c_int)
                .wrapping_neg() & q,
        );
}
#[inline]
fn con_add(x: u64, q: u64) -> u64 {
    return x.wrapping_add((x >> 63 as ::core::ffi::c_int).wrapping_neg() & q);
}
#[inline]
fn lanes_plantard(
    a: u64,
    b: u64,
    r: u64,
    q: u64,
) -> u64 {
    let c: u64 = a.wrapping_mul(b).wrapping_mul(r);
    return (c >> 32 as ::core::ffi::c_int).wrapping_add(1 as u64).wrapping_mul(q)
        >> 32 as ::core::ffi::c_int;
}
#[inline]
fn lanes_plantard_const(
    a: u64,
    b: u64,
    q: u64,
) -> u64 {
    return lanes_plantard(a, b, 1 as u64, q);
}
#[inline]
pub(crate) fn lanes_plus_modq0(a: u64) -> u64 {
    return lanes_plantard_const(a, 302405640552615601 as u64, LANES_PLUS_Q0);
}
#[inline]
fn lanes_plus_modp_plantard(a: u64, b: u64) -> u64 {
    return lanes_plantard(a, b, 5206161166958592001 as u64, LANES_PLUS_P);
}
#[inline]
fn lanes_plus_modp_plantard_const(
    a: u64,
    b: u64,
) -> u64 {
    return lanes_plantard(a, b, 1 as u64, LANES_PLUS_P);
}
#[inline]
fn lanes_plus_modp_plantard_convert(a: u64) -> u64 {
    return lanes_plantard_const(a, 12191446746712278813 as u64, LANES_PLUS_P);
}
#[inline]
pub(crate) fn lanes_plus_modp(a: u64) -> u64 {
    return lanes_plus_modp_plantard_convert(lanes_plus_modp_plantard(a, 1 as u64));
}
#[inline]
fn lanes_plus_modp_then_convert(a: u64) -> u64 {
    return lanes_plantard_const(
        lanes_plus_modp_plantard(a, 1 as u64),
        17887517681337949457 as u64,
        LANES_PLUS_P,
    );
}
#[inline]
fn lanes_plus_modq_crt_to_zz(
    z_q0: u64,
    z_p: u64,
) -> u64 {
    let x: u64 = lanes_plus_modq0(z_q0);
    return x
        .wrapping_add(
            LANES_PLUS_Q0
                .wrapping_mul(
                    lanes_plus_modp_plantard_convert(
                        lanes_plantard_const(
                            lanes_plus_modp_plantard(z_p, 1 as u64)
                                .wrapping_sub(x)
                                .wrapping_add(LANES_PLUS_P),
                            9157516120954838369 as u64,
                            LANES_PLUS_P,
                        ),
                    ),
                ),
        );
}
#[inline]
fn lanes_plus_modq_crt_to_rounding(
    z_q0: u64,
    z_p: u64,
) -> u64 {
    let x: u64 = lanes_plus_modq0(z_q0);
    return lanes_plus_modp_plantard_convert(
        lanes_plantard_const(
            lanes_plus_modp_plantard(z_p, 1 as u64)
                .wrapping_sub(x)
                .wrapping_add(LANES_PLUS_P),
            9157516120954838369 as u64,
            LANES_PLUS_P,
        ),
    );
}
fn rq0_mul(
    out: &mut [i32; 32],
    a: &[i32; 32],
    b: &[i32; 32],
) {
    let mut c: [i32; 64] = [0 as ::core::ffi::c_int; 64];
    let mut z: [i32; 32] = [0 as ::core::ffi::c_int; 32];
    let mut a1: [i32; 16] = [0; 16];
    let mut b1: [i32; 16] = [0; 16];
    let q0: u32 = LANES_PLUS_Q0.wrapping_mul(1889 as u64) as u32;
    for i in 0usize..16 {
        a1[i as usize] = a[i] - a[i + 16];
        b1[i as usize] = b[i + 16] - b[i];
    }
    for i in 0usize..16 {
        for j in 0usize..16 {
            c[i.wrapping_add(j) as usize] = c[i.wrapping_add(j) as usize]
                + a[i] * b[j];
            c[i.wrapping_add(j).wrapping_add(32 as usize) as usize] = c[i
                .wrapping_add(j)
                .wrapping_add(32 as usize) as usize]
                + a[i + 16]
                    * b[j + 16];
            z[i.wrapping_add(j) as usize] = z[i.wrapping_add(j) as usize]
                + a1[i as usize] * b1[j as usize];
        }
    }
    for i in 0usize..16 {
        let x = c[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize)
            as usize] + c[i.wrapping_add(32 as usize) as usize];
        c[i.wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize)
            as usize] = x + c[i as usize] + z[i as usize];
        c[i.wrapping_add(32 as usize) as usize] = x
            + c[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int
                        * 3 as ::core::ffi::c_int) as usize,
                ) as usize]
            + z[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize,
                ) as usize];
    }
    for i in 0usize..32 {
        out[i] = lanes_plus_modq0(
            ((c[i as usize] - c[i.wrapping_add(32 as usize) as usize]) as u32)
                .wrapping_add(q0) as u64,
        ) as i32;
    }
}
fn rp_mul(
    out: &mut [i64; 32],
    a: &[i64; 32],
    b: &[i64; 32],
) {
    let mut c: [i64; 64] = [
        0 as ::core::ffi::c_int as i64,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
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
    let mut z: [i64; 32] = [
        0 as ::core::ffi::c_int as i64,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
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
    let mut a1: [i64; 16] = [0; 16];
    let mut b1: [i64; 16] = [0; 16];
    let p0: u64 = LANES_PLUS_P.wrapping_mul(64 as u64);
    for i in 0usize..16 {
        a1[i as usize] = con_add(
            (a[i]
                - a[i + 16]) as u64,
            LANES_PLUS_P,
        ) as i64;
        b1[i as usize] = con_add(
            (b[i + 16] - b[i]) as u64,
            LANES_PLUS_P,
        ) as i64;
    }
    for i in 0usize..16 {
        for j in 0usize..16 {
            c[i.wrapping_add(j) as usize] = (c[i.wrapping_add(j) as usize] as u64)
                .wrapping_add(
                    lanes_plus_modp_plantard(
                        a[i] as u64,
                        b[j] as u64,
                    ),
                ) as i64;
            c[i.wrapping_add(j).wrapping_add(32 as usize) as usize] = (c[i
                .wrapping_add(j)
                .wrapping_add(32 as usize) as usize] as u64)
                .wrapping_add(
                    lanes_plus_modp_plantard(
                        a[i + 16] as u64,
                        b[j + 16] as u64,
                    ),
                ) as i64;
            z[i.wrapping_add(j) as usize] = (z[i.wrapping_add(j) as usize] as u64)
                .wrapping_add(
                    lanes_plus_modp_plantard(
                        a1[i as usize] as u64,
                        b1[j as usize] as u64,
                    ),
                ) as i64;
        }
    }
    for i in 0usize..16 {
        let x = c[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize)
            as usize] + c[i.wrapping_add(32 as usize) as usize];
        c[i.wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize)
            as usize] = x + c[i as usize] + z[i as usize];
        c[i.wrapping_add(32 as usize) as usize] = x
            + c[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int
                        * 3 as ::core::ffi::c_int) as usize,
                ) as usize]
            + z[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize,
                ) as usize];
    }
    for i in 0usize..32 {
        out[i] = lanes_plus_modp(
            ((c[i as usize] - c[i.wrapping_add(32 as usize) as usize]) as u64)
                .wrapping_add(p0),
        ) as i64;
    }
}
const INV_N: u64 = 17_870_283_321_658_773_263;
const ROOT: &[u64; 32] = &[
    0 as ::core::ffi::c_int as u64,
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
const ROOT_INV: &[u64; 32] = &[
    0 as ::core::ffi::c_int as u64,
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
pub fn rp_ntt(a: &mut [i64; 32]) {
    let mut t: u64 = (32 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        as u64;
    for j in 0..t {
        let x = a[j as usize] as u64;
        let u = lanes_plus_modp_plantard_const(
            a[(j + t) as usize] as u64,
            ROOT[1 as ::core::ffi::c_int as usize],
        );
        a[j as usize] = con_sub(x.wrapping_add(u), LANES_PLUS_P) as i64;
        a[(j + t) as usize] = con_add(x.wrapping_sub(u), LANES_PLUS_P)
            as i64;
    }
    let mut m = 2 as u64;
    while m < (32 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as u64 {
        t >>= 1 as ::core::ffi::c_int;
        for i in 0..m {
            let j1 = i.wrapping_mul(t) << 1 as ::core::ffi::c_int;
            let j2 = j1.wrapping_add(t).wrapping_sub(1 as u64);
            for j in j1..=j2 {
                let x = a[j as usize] as u64;
                let u = lanes_plus_modp_plantard_const(
                    a[(j + t) as usize] as u64,
                    ROOT[m.wrapping_add(i) as usize],
                );
                a[j as usize] = con_sub(x.wrapping_add(u), LANES_PLUS_P)
                    as i64;
                a[(j + t) as usize] = con_add(
                    x.wrapping_sub(u),
                    LANES_PLUS_P,
                ) as i64;
            }
        }
        m <<= 1 as ::core::ffi::c_int;
    }
    for i in 0..m {
        let j = i << 1 as ::core::ffi::c_int;
        let x = a[j as usize] as u64;
        let u = lanes_plus_modp_plantard_const(
            a[(j + 1) as usize] as u64,
            ROOT[m.wrapping_add(i) as usize],
        );
        a[j as usize] = con_sub(x.wrapping_add(u), LANES_PLUS_P) as i64;
        a[(j + 1) as usize] = con_add(
            x.wrapping_sub(u),
            LANES_PLUS_P,
        ) as i64;
    }
}
pub fn rp_intt(a: &mut [i64; 32]) {
    let mut t: u64 = 2 as u64;
    let mut h: u64 = (32 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        as u64;
    for i in 0..h {
        let j = i << 1 as ::core::ffi::c_int;
        let x = con_sub(
            (a[j as usize] + a[(j + 1) as usize])
                as u64,
            LANES_PLUS_P,
        );
        let y = con_add(
            (a[j as usize] - a[(j + 1) as usize])
                as u64,
            LANES_PLUS_P,
        );
        a[j as usize] = x as i64;
        a[(j + 1) as usize] = lanes_plus_modp_plantard_const(
            y,
            ROOT_INV[h.wrapping_add(i) as usize],
        ) as i64;
    }
    let mut m = (32 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as u64;
    while m > 2 as u64 {
        let mut j1 = 0u64;
        h >>= 1 as ::core::ffi::c_int;
        for i in 0..h {
            let j2 = j1.wrapping_add(t).wrapping_sub(1 as u64);
            for j in j1..=j2 {
                let x = con_sub(
                    (a[j as usize] + a[(j + t) as usize])
                        as u64,
                    LANES_PLUS_P,
                );
                let y = con_add(
                    (a[j as usize] - a[(j + t) as usize])
                        as u64,
                    LANES_PLUS_P,
                );
                a[j as usize] = x as i64;
                a[(j + t) as usize] = lanes_plus_modp_plantard_const(
                    y,
                    ROOT_INV[h.wrapping_add(i) as usize],
                ) as i64;
            }
            j1 = j1.wrapping_add(t << 1 as ::core::ffi::c_int);
        }
        t <<= 1 as ::core::ffi::c_int;
        m >>= 1 as ::core::ffi::c_int;
    }
    for j in 0..t {
        let x = con_sub(
            (a[j as usize] + a[(j + t) as usize]) as u64,
            LANES_PLUS_P,
        );
        let y = con_add(
            (a[j as usize] - a[(j + t) as usize]) as u64,
            LANES_PLUS_P,
        );
        a[j as usize] = lanes_plus_modp_plantard_const(x, INV_N) as i64;
        a[(j + t) as usize] = lanes_plus_modp_plantard_const(
            y,
            ROOT_INV[1 as ::core::ffi::c_int as usize],
        ) as i64;
    }
}
fn rp_pointwise_mul(
    out: &mut [i64; 32],
    a: &[i64; 32],
    b: &[i64; 32],
) {
    for i in 0usize..32 {
        out[i] = lanes_plus_modp_plantard(
            a[i] as u64,
            b[i] as u64,
        ) as i64;
    }
}
pub fn lanes_plus_rq_crt_mul(
    out: &mut LanesPlusRqCrt,
    a: &LanesPlusRqCrt,
    b: &LanesPlusRqCrt,
) {
    rq0_mul(&mut out.poly_q0, &a.poly_q0, &b.poly_q0);
    rp_mul(&mut out.poly_p, &a.poly_p, &b.poly_p);
}
pub fn lanes_plus_rq_crt_mul_ntt(
    out: &mut LanesPlusRqCrt,
    a: &LanesPlusRqCrt,
    b: &LanesPlusRqCrt,
) {
    rq0_mul(&mut out.poly_q0, &a.poly_q0, &b.poly_q0);
    rp_pointwise_mul(&mut out.poly_p, &a.poly_p, &b.poly_p);
}
pub fn lanes_plus_rq_crt_modq(a: &mut LanesPlusRqCrt) {
    for i in 0usize..32 {
        a.poly_q0[i as usize] = lanes_plus_modq0(a.poly_q0[i as usize] as u64)
            as i32;
        a.poly_p[i as usize] = lanes_plus_modp(a.poly_p[i as usize] as u64)
            as i64;
    }
}
pub fn lanes_plus_rq_crt_add_assign_nomodq(a: &mut LanesPlusRqCrt, b: &LanesPlusRqCrt) {
    for i in 0..a.poly_q0.len() {
        a.poly_q0[i] += b.poly_q0[i];
        a.poly_p[i] += b.poly_p[i];
    }
}

pub fn lanes_plus_rq_crt_add_assign(a: &mut LanesPlusRqCrt, b: &LanesPlusRqCrt) {
    lanes_plus_rq_crt_add_assign_nomodq(a, b);
    lanes_plus_rq_crt_modq(a);
}

pub fn lanes_plus_rq_crt_sub_assign_nomodq(a: &mut LanesPlusRqCrt, b: &LanesPlusRqCrt) {
    for i in 0..a.poly_q0.len() {
        a.poly_q0[i] = ((a.poly_q0[i] - b.poly_q0[i]) as u64).wrapping_add(LANES_PLUS_Q0) as i32;
        a.poly_p[i] = ((a.poly_p[i] - b.poly_p[i]) as u64).wrapping_add(LANES_PLUS_P) as i64;
    }
}

pub fn lanes_plus_rq_crt_sub_assign(a: &mut LanesPlusRqCrt, b: &LanesPlusRqCrt) {
    lanes_plus_rq_crt_sub_assign_nomodq(a, b);
    lanes_plus_rq_crt_modq(a);
}
fn inner_product(
    out: &mut LanesPlusRqCrt,
    a: &[LanesPlusRqCrt],
    b: &[LanesPlusRqCrt],
    mul: impl Fn(&mut LanesPlusRqCrt, &LanesPlusRqCrt, &LanesPlusRqCrt),
) {
    assert_eq!(a.len(), b.len(), "inner product dimensions must match");
    let mut terms = a.iter().zip(b);
    let Some((a0, b0)) = terms.next() else {
        *out = LanesPlusRqCrt::default();
        return;
    };
    mul(out, a0, b0);
    let mut term = LanesPlusRqCrt::default();
    for (a, b) in terms {
        mul(&mut term, a, b);
        lanes_plus_rq_crt_add_assign_nomodq(out, &term);
    }
}

pub fn lanes_plus_rq_crt_inner_product_nomodq(
    out: &mut LanesPlusRqCrt,
    a: &[LanesPlusRqCrt],
    b: &[LanesPlusRqCrt],
) {
    inner_product(out, a, b, lanes_plus_rq_crt_mul);
}

pub fn lanes_plus_rq_crt_inner_product(
    out: &mut LanesPlusRqCrt,
    a: &[LanesPlusRqCrt],
    b: &[LanesPlusRqCrt],
) {
    lanes_plus_rq_crt_inner_product_nomodq(out, a, b);
    lanes_plus_rq_crt_modq(out);
}

pub fn lanes_plus_rq_crt_inner_product_nomodq_ntt(
    out: &mut LanesPlusRqCrt,
    a: &[LanesPlusRqCrt],
    b: &[LanesPlusRqCrt],
) {
    inner_product(out, a, b, lanes_plus_rq_crt_mul_ntt);
}

pub fn lanes_plus_rq_crt_inner_product_ntt(
    out: &mut LanesPlusRqCrt,
    a: &[LanesPlusRqCrt],
    b: &[LanesPlusRqCrt],
) {
    lanes_plus_rq_crt_inner_product_nomodq_ntt(out, a, b);
    lanes_plus_rq_crt_modq(out);
}
pub fn lanes_plus_rq_to_crt(
    out: &mut LanesPlusRqCrt,
    in_0: &LanesPlusRq,
) {
    for i in 0usize..32 {
        let x: u64 = con_add(
            in_0.poly[i as usize] as u64,
            LANES_PLUS_Q,
        );
        out.poly_q0[i as usize] = lanes_plus_modq0(x) as i32;
        out.poly_p[i as usize] = lanes_plus_modp_then_convert(x) as i64;
    }
}
pub fn lanes_plus_crt_to_rq(
    out: &mut LanesPlusRq,
    in_0: &LanesPlusRqCrt,
) {
    for i in 0usize..32 {
        out.poly[i as usize] = lanes_plus_modq_crt_to_zz(
            in_0.poly_q0[i as usize] as u64,
            in_0.poly_p[i as usize] as u64,
        ) as i64;
    }
}
pub fn lanes_plus_crt_to_rounding(
    out: &mut LanesPlusRq,
    in_0: &LanesPlusRqCrt,
) {
    for i in 0usize..32 {
        out.poly[i as usize] = lanes_plus_modq_crt_to_rounding(
            in_0.poly_q0[i as usize] as u64,
            in_0.poly_p[i as usize] as u64,
        ) as i64;
    }
}
pub fn lanes_plus_rounding_mulq0_to_crt(
    out: &mut LanesPlusRqCrt,
    in_0: &LanesPlusRq,
) {
    for i in 0usize..32 {
        out.poly_q0[i as usize] = 0 as ::core::ffi::c_int as i32;
        out.poly_p[i as usize] = lanes_plus_modp_then_convert(
            LANES_PLUS_Q0.wrapping_mul(in_0.poly[i as usize] as u64),
        ) as i64;
    }
}
pub fn lanes_plus_r_mul(a: &LanesPlusRq, b: &LanesPlusRq) -> LanesPlusRq {
    let mut out = LanesPlusRq::default();
    let mut c: [i64; 64] = [
        0 as ::core::ffi::c_int as i64,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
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
    let mut z: [i64; 32] = [
        0 as ::core::ffi::c_int as i64,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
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
    let mut a1: [i64; 16] = [0; 16];
    let mut b1: [i64; 16] = [0; 16];
    for i in 0usize..16 {
        a1[i as usize] = a.poly[i as usize]
            - a
                .poly[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize,
                ) as usize];
        b1[i as usize] = b
            .poly[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize)
            as usize] - b.poly[i as usize];
    }
    for i in 0usize..16 {
        for j in 0usize..16 {
            c[i.wrapping_add(j) as usize] = c[i.wrapping_add(j) as usize]
                + a.poly[i as usize] * b.poly[j as usize];
            c[i.wrapping_add(j).wrapping_add(32 as usize) as usize] = c[i
                .wrapping_add(j)
                .wrapping_add(32 as usize) as usize]
                + a
                    .poly[i
                    .wrapping_add(
                        (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize,
                    ) as usize]
                    * b
                        .poly[j
                        .wrapping_add(
                            (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                                as usize,
                        ) as usize];
            z[i.wrapping_add(j) as usize] = z[i.wrapping_add(j) as usize]
                + a1[i as usize] * b1[j as usize];
        }
    }
    for i in 0usize..16 {
        let x = c[i
            .wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize)
            as usize] + c[i.wrapping_add(32 as usize) as usize];
        c[i.wrapping_add((32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize)
            as usize] = x + c[i as usize] + z[i as usize];
        c[i.wrapping_add(32 as usize) as usize] = x
            + c[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int
                        * 3 as ::core::ffi::c_int) as usize,
                ) as usize]
            + z[i
                .wrapping_add(
                    (32 as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize,
                ) as usize];
    }
    for i in 0usize..32 {
        out.poly[i as usize] = c[i as usize]
            - c[i.wrapping_add(32 as usize) as usize];
    }
    out
}
pub fn lanes_plus_r_add(
    out: &mut LanesPlusRq,
    a: &LanesPlusRq,
    b: &LanesPlusRq,
) {
    for i in 0usize..32 {
        out.poly[i as usize] = a.poly[i as usize] + b.poly[i as usize];
    }
}
