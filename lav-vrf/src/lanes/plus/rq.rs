use super::Q0;
use core::ops::Mul;
use module_lattice::ntt::pointwise_mul;

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Poly {
    pub poly: [i64; 32],
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct Crt {
    pub poly_q0: [i32; 32],
    pub poly_p: [i64; 32],
}
pub(crate) const P: u64 = 2_281_701_377;
const Q: u64 = Q0 * P;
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
fn plantard(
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
fn plantard_const(
    a: u64,
    b: u64,
    q: u64,
) -> u64 {
    return plantard(a, b, 1 as u64, q);
}
#[inline]
pub(crate) fn modq0(a: u64) -> u64 {
    return plantard_const(a, 302405640552615601 as u64, Q0);
}
#[inline]
fn modp_plantard(a: u64, b: u64) -> u64 {
    return plantard(a, b, 5206161166958592001 as u64, P);
}
#[inline]
fn modp_plantard_const(
    a: u64,
    b: u64,
) -> u64 {
    return plantard(a, b, 1 as u64, P);
}
#[inline]
fn modp_plantard_convert(a: u64) -> u64 {
    return plantard_const(a, 12191446746712278813 as u64, P);
}
#[inline]
pub(crate) fn modp(a: u64) -> u64 {
    return modp_plantard_convert(modp_plantard(a, 1 as u64));
}
#[inline]
fn modp_then_convert(a: u64) -> u64 {
    return plantard_const(
        modp_plantard(a, 1 as u64),
        17887517681337949457 as u64,
        P,
    );
}
#[inline]
fn modq_crt_to_zz(
    z_q0: u64,
    z_p: u64,
) -> u64 {
    let x: u64 = modq0(z_q0);
    return x
        .wrapping_add(
            Q0
                .wrapping_mul(
                    modp_plantard_convert(
                        plantard_const(
                            modp_plantard(z_p, 1 as u64)
                                .wrapping_sub(x)
                                .wrapping_add(P),
                            9157516120954838369 as u64,
                            P,
                        ),
                    ),
                ),
        );
}
#[inline]
fn modq_crt_to_rounding(
    z_q0: u64,
    z_p: u64,
) -> u64 {
    let x: u64 = modq0(z_q0);
    return modp_plantard_convert(
        plantard_const(
            modp_plantard(z_p, 1 as u64)
                .wrapping_sub(x)
                .wrapping_add(P),
            9157516120954838369 as u64,
            P,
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
    let q0: u32 = Q0.wrapping_mul(1889 as u64) as u32;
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
        out[i] = modq0(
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
    let p0: u64 = P.wrapping_mul(64 as u64);
    for i in 0usize..16 {
        a1[i as usize] = con_add(
            (a[i]
                - a[i + 16]) as u64,
            P,
        ) as i64;
        b1[i as usize] = con_add(
            (b[i + 16] - b[i]) as u64,
            P,
        ) as i64;
    }
    for i in 0usize..16 {
        for j in 0usize..16 {
            c[i.wrapping_add(j) as usize] = (c[i.wrapping_add(j) as usize] as u64)
                .wrapping_add(
                    modp_plantard(
                        a[i] as u64,
                        b[j] as u64,
                    ),
                ) as i64;
            c[i.wrapping_add(j).wrapping_add(32 as usize) as usize] = (c[i
                .wrapping_add(j)
                .wrapping_add(32 as usize) as usize] as u64)
                .wrapping_add(
                    modp_plantard(
                        a[i + 16] as u64,
                        b[j + 16] as u64,
                    ),
                ) as i64;
            z[i.wrapping_add(j) as usize] = (z[i.wrapping_add(j) as usize] as u64)
                .wrapping_add(
                    modp_plantard(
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
        out[i] = modp(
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
        let u = modp_plantard_const(
            a[(j + t) as usize] as u64,
            ROOT[1 as ::core::ffi::c_int as usize],
        );
        a[j as usize] = con_sub(x.wrapping_add(u), P) as i64;
        a[(j + t) as usize] = con_add(x.wrapping_sub(u), P)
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
                let u = modp_plantard_const(
                    a[(j + t) as usize] as u64,
                    ROOT[m.wrapping_add(i) as usize],
                );
                a[j as usize] = con_sub(x.wrapping_add(u), P)
                    as i64;
                a[(j + t) as usize] = con_add(
                    x.wrapping_sub(u),
                    P,
                ) as i64;
            }
        }
        m <<= 1 as ::core::ffi::c_int;
    }
    for i in 0..m {
        let j = i << 1 as ::core::ffi::c_int;
        let x = a[j as usize] as u64;
        let u = modp_plantard_const(
            a[(j + 1) as usize] as u64,
            ROOT[m.wrapping_add(i) as usize],
        );
        a[j as usize] = con_sub(x.wrapping_add(u), P) as i64;
        a[(j + 1) as usize] = con_add(
            x.wrapping_sub(u),
            P,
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
            P,
        );
        let y = con_add(
            (a[j as usize] - a[(j + 1) as usize])
                as u64,
            P,
        );
        a[j as usize] = x as i64;
        a[(j + 1) as usize] = modp_plantard_const(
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
                    P,
                );
                let y = con_add(
                    (a[j as usize] - a[(j + t) as usize])
                        as u64,
                    P,
                );
                a[j as usize] = x as i64;
                a[(j + t) as usize] = modp_plantard_const(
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
            P,
        );
        let y = con_add(
            (a[j as usize] - a[(j + t) as usize]) as u64,
            P,
        );
        a[j as usize] = modp_plantard_const(x, INV_N) as i64;
        a[(j + t) as usize] = modp_plantard_const(
            y,
            ROOT_INV[1 as ::core::ffi::c_int as usize],
        ) as i64;
    }
}

/// A coefficient of the fully split NTT modulo P, in Plantard representation.
#[derive(Clone, Copy)]
struct PlantardP(i64);

impl Mul for PlantardP {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self(modp_plantard(self.0 as u64, rhs.0 as u64) as i64)
    }
}

pub fn crt_mul(
    out: &mut Crt,
    a: &Crt,
    b: &Crt,
) {
    rq0_mul(&mut out.poly_q0, &a.poly_q0, &b.poly_q0);
    rp_mul(&mut out.poly_p, &a.poly_p, &b.poly_p);
}
pub fn crt_mul_ntt(
    out: &mut Crt,
    a: &Crt,
    b: &Crt,
) {
    rq0_mul(&mut out.poly_q0, &a.poly_q0, &b.poly_q0);
    // Small blocks let LLVM eliminate the conversions to and from PlantardP.
    const BLOCK: usize = 2;
    for i in (0..32).step_by(BLOCK) {
        let lhs: [_; BLOCK] = core::array::from_fn(|j| PlantardP(a.poly_p[i + j]));
        let rhs = core::array::from_fn(|j| PlantardP(b.poly_p[i + j]));
        let product = pointwise_mul(&lhs, &rhs);
        out.poly_p[i..i + BLOCK].copy_from_slice(&product.map(|x| x.0));
    }
}
pub fn crt_modq(a: &mut Crt) {
    for i in 0usize..32 {
        a.poly_q0[i as usize] = modq0(a.poly_q0[i as usize] as u64)
            as i32;
        a.poly_p[i as usize] = modp(a.poly_p[i as usize] as u64)
            as i64;
    }
}
pub fn crt_add_assign_nomodq(a: &mut Crt, b: &Crt) {
    for i in 0..a.poly_q0.len() {
        a.poly_q0[i] += b.poly_q0[i];
        a.poly_p[i] += b.poly_p[i];
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub fn crt_add_assign(a: &mut Crt, b: &Crt) {
    crt_add_assign_nomodq(a, b);
    crt_modq(a);
}

pub fn crt_sub_assign_nomodq(a: &mut Crt, b: &Crt) {
    for i in 0..a.poly_q0.len() {
        a.poly_q0[i] = ((a.poly_q0[i] - b.poly_q0[i]) as u64).wrapping_add(Q0) as i32;
        a.poly_p[i] = ((a.poly_p[i] - b.poly_p[i]) as u64).wrapping_add(P) as i64;
    }
}

pub fn crt_sub_assign(a: &mut Crt, b: &Crt) {
    crt_sub_assign_nomodq(a, b);
    crt_modq(a);
}
fn inner_product(
    out: &mut Crt,
    a: &[Crt],
    b: &[Crt],
    mul: impl Fn(&mut Crt, &Crt, &Crt),
) {
    assert_eq!(a.len(), b.len(), "inner product dimensions must match");
    let mut terms = a.iter().zip(b);
    let Some((a0, b0)) = terms.next() else {
        *out = Crt::default();
        return;
    };
    mul(out, a0, b0);
    let mut term = Crt::default();
    for (a, b) in terms {
        mul(&mut term, a, b);
        crt_add_assign_nomodq(out, &term);
    }
}

pub fn crt_inner_product_nomodq(
    out: &mut Crt,
    a: &[Crt],
    b: &[Crt],
) {
    inner_product(out, a, b, crt_mul);
}

pub fn crt_inner_product_nomodq_ntt(
    out: &mut Crt,
    a: &[Crt],
    b: &[Crt],
) {
    inner_product(out, a, b, crt_mul_ntt);
}

pub fn crt_inner_product_ntt(
    out: &mut Crt,
    a: &[Crt],
    b: &[Crt],
) {
    crt_inner_product_nomodq_ntt(out, a, b);
    crt_modq(out);
}
pub fn to_crt(
    out: &mut Crt,
    in_0: &Poly,
) {
    for i in 0usize..32 {
        let x: u64 = con_add(
            in_0.poly[i as usize] as u64,
            Q,
        );
        out.poly_q0[i as usize] = modq0(x) as i32;
        out.poly_p[i as usize] = modp_then_convert(x) as i64;
    }
}
pub fn from_crt(
    out: &mut Poly,
    in_0: &Crt,
) {
    for i in 0usize..32 {
        out.poly[i as usize] = modq_crt_to_zz(
            in_0.poly_q0[i as usize] as u64,
            in_0.poly_p[i as usize] as u64,
        ) as i64;
    }
}
pub fn crt_to_rounding(
    out: &mut Poly,
    in_0: &Crt,
) {
    for i in 0usize..32 {
        out.poly[i as usize] = modq_crt_to_rounding(
            in_0.poly_q0[i as usize] as u64,
            in_0.poly_p[i as usize] as u64,
        ) as i64;
    }
}
pub fn rounding_mulq0_to_crt(
    out: &mut Crt,
    in_0: &Poly,
) {
    for i in 0usize..32 {
        out.poly_q0[i as usize] = 0 as ::core::ffi::c_int as i32;
        out.poly_p[i as usize] = modp_then_convert(
            Q0.wrapping_mul(in_0.poly[i as usize] as u64),
        ) as i64;
    }
}
pub fn mul(a: &Poly, b: &Poly) -> Poly {
    let mut out = Poly::default();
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
pub fn add(
    out: &mut Poly,
    a: &Poly,
    b: &Poly,
) {
    for i in 0usize..32 {
        out.poly[i as usize] = a.poly[i as usize] + b.poly[i as usize];
    }
}
