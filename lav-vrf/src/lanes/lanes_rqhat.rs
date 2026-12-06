use super::LANES_QHAT;

pub type size_t = usize;
pub type int16_t = i16;
pub type int64_t = i64;
pub type uint64_t = u64;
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
impl Default for LANES_Rqhat {
    fn default() -> Self {
        Self { poly: [0; 128] }
    }
}
impl Default for LANES_Rqhat_16 {
    fn default() -> Self {
        Self { poly: [0; 128] }
    }
}
const SUBRING_SIZE: usize = 128 / 32;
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
fn lanes_modqhat_plantard(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard(a, b, 4458602998682878017 as uint64_t, LANES_QHAT);
}
#[inline]
fn lanes_modqhat_plantard_const(a: uint64_t, b: uint64_t) -> uint64_t {
    return lanes_plantard_const(a, b, LANES_QHAT);
}
#[inline]
pub(super) fn lanes_modqhat(a: uint64_t) -> uint64_t {
    return lanes_modqhat_plantard_const(a, 274861388769 as uint64_t);
}
#[inline]
fn lanes_modqhat_plantard_convert(a: uint64_t) -> uint64_t {
    return lanes_modqhat_plantard_const(a, 5855145954016288630 as uint64_t);
}
const L_INV: u64 = 1_292_252_848_315_686_915;
const ZETA_RQHAT: &[u64; 32] = &[
    0 as ::core::ffi::c_int as uint64_t,
    15309534452918227473 as ::core::ffi::c_ulonglong,
    1441476195723759768 as ::core::ffi::c_ulonglong,
    15473133325820291195 as ::core::ffi::c_ulonglong,
    6969354039420396171 as ::core::ffi::c_ulonglong,
    8156019709824759973 as ::core::ffi::c_ulonglong,
    6998183151042788213 as ::core::ffi::c_ulonglong,
    4065494866158964331 as ::core::ffi::c_ulonglong,
    8315332943953142396 as ::core::ffi::c_ulonglong,
    3801024337331293016 as ::core::ffi::c_ulonglong,
    12475140448717527248 as ::core::ffi::c_ulonglong,
    2641183489302420022 as ::core::ffi::c_ulonglong,
    1871746687454754416 as ::core::ffi::c_ulonglong,
    4953568989795301330 as ::core::ffi::c_ulonglong,
    1823101169147695433 as ::core::ffi::c_ulonglong,
    8159293308964994983 as ::core::ffi::c_ulonglong,
    3815745638452354887 as ::core::ffi::c_ulonglong,
    15496350592468193045 as ::core::ffi::c_ulonglong,
    7040801783678316293 as ::core::ffi::c_ulonglong,
    11541889832361780809 as ::core::ffi::c_ulonglong,
    6720234794016844547 as ::core::ffi::c_ulonglong,
    7488226374682364421 as ::core::ffi::c_ulonglong,
    4457846305279597834 as ::core::ffi::c_ulonglong,
    15096133444985166152 as ::core::ffi::c_ulonglong,
    9330993326473681556 as ::core::ffi::c_ulonglong,
    12272275702400135836 as ::core::ffi::c_ulonglong,
    595693894531704885 as ::core::ffi::c_ulonglong,
    2514763192429374614 as ::core::ffi::c_ulonglong,
    6299926103598993263 as ::core::ffi::c_ulonglong,
    5686780160048809646 as ::core::ffi::c_ulonglong,
    4859135961901600127 as ::core::ffi::c_ulonglong,
    241382721893879515 as ::core::ffi::c_ulonglong,
];
const ZETA_RQHAT_INV: &[u64; 32] = &[
    0 as ::core::ffi::c_int as uint64_t,
    16078040574103522320 as ::core::ffi::c_ulonglong,
    2973610747889260422 as ::core::ffi::c_ulonglong,
    17005267877985791849 as ::core::ffi::c_ulonglong,
    14381249207550587286 as ::core::ffi::c_ulonglong,
    11448560922666763404 as ::core::ffi::c_ulonglong,
    10290724363884791644 as ::core::ffi::c_ulonglong,
    11477390034289155446 as ::core::ffi::c_ulonglong,
    10287450764744556634 as ::core::ffi::c_ulonglong,
    16623642904561856184 as ::core::ffi::c_ulonglong,
    13493175083914250287 as ::core::ffi::c_ulonglong,
    16574997386254797201 as ::core::ffi::c_ulonglong,
    15805560584407131595 as ::core::ffi::c_ulonglong,
    5971603624992024369 as ::core::ffi::c_ulonglong,
    14645719736378258601 as ::core::ffi::c_ulonglong,
    10131411129756409221 as ::core::ffi::c_ulonglong,
    18205361351815672102 as ::core::ffi::c_ulonglong,
    13587608111807951490 as ::core::ffi::c_ulonglong,
    12759963913660741971 as ::core::ffi::c_ulonglong,
    12146817970110558354 as ::core::ffi::c_ulonglong,
    15931980881280177003 as ::core::ffi::c_ulonglong,
    17851050179177846732 as ::core::ffi::c_ulonglong,
    6174468371309415781 as ::core::ffi::c_ulonglong,
    9115750747235870061 as ::core::ffi::c_ulonglong,
    3350610628724385465 as ::core::ffi::c_ulonglong,
    13988897768429953783 as ::core::ffi::c_ulonglong,
    10958517699027187196 as ::core::ffi::c_ulonglong,
    11726509279692707070 as ::core::ffi::c_ulonglong,
    6904854241347770808 as ::core::ffi::c_ulonglong,
    11405942290031235324 as ::core::ffi::c_ulonglong,
    2950393481241358572 as ::core::ffi::c_ulonglong,
    14630998435257196730 as ::core::ffi::c_ulonglong,
];
pub fn lanes_rqhat_ntt(a: &mut LANES_Rqhat) {
    let mut t: size_t = (128 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as size_t;
    let mut m: size_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut j_first: size_t = 0;
    let mut j_last: size_t = 0;
    let mut u: uint64_t = 0;
    let mut v: uint64_t = 0;
    i = 0 as size_t;
    while i < (128 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as size_t {
        u = lanes_modqhat_plantard_convert(a.poly[i as usize] as uint64_t);
        v = lanes_modqhat_plantard_const(
            a
                .poly[i
                .wrapping_add(
                    (128 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as size_t,
                ) as usize] as uint64_t,
            ZETA_RQHAT[1 as ::core::ffi::c_int as usize],
        );
        a.poly[i as usize] = con_sub(u.wrapping_add(v), LANES_QHAT) as int64_t;
        a
            .poly[i
            .wrapping_add(
                (128 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as size_t,
            ) as usize] = con_add(u.wrapping_sub(v), LANES_QHAT) as int64_t;
        i = i.wrapping_add(1);
    }
    m = 2 as size_t;
    while m < 32 as size_t {
        t >>= 1 as ::core::ffi::c_int;
        i = 0 as size_t;
        while i < m {
            j_first = (2 as size_t).wrapping_mul(i).wrapping_mul(t);
            j_last = j_first.wrapping_add(t);
            j = j_first;
            while j < j_last {
                u = a.poly[j as usize] as uint64_t;
                v = lanes_modqhat_plantard_const(
                    a.poly[j.wrapping_add(t) as usize] as uint64_t,
                    ZETA_RQHAT[m.wrapping_add(i) as usize],
                );
                a.poly[j as usize] = con_sub(u.wrapping_add(v), LANES_QHAT)
                    as int64_t;
                a.poly[j.wrapping_add(t) as usize] = con_add(
                    u.wrapping_sub(v),
                    LANES_QHAT,
                ) as int64_t;
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        m <<= 1 as ::core::ffi::c_int;
    }
}
pub fn lanes_rqhat_intt(a: &mut LANES_Rqhat) {
    let mut t: size_t = SUBRING_SIZE;
    let mut m: size_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut j_first: size_t = 0;
    let mut j_last: size_t = 0;
    let mut h: size_t = 0;
    let mut u: uint64_t = 0;
    let mut v: uint64_t = 0;
    m = 32 as size_t;
    while m > 2 as size_t {
        j_first = 0 as size_t;
        h = m >> 1 as ::core::ffi::c_int;
        i = 0 as size_t;
        while i < h {
            j_last = j_first.wrapping_add(t);
            j = j_first;
            while j < j_last {
                u = a.poly[j as usize] as uint64_t;
                v = a.poly[j.wrapping_add(t) as usize] as uint64_t;
                a.poly[j as usize] = con_sub(u.wrapping_add(v), LANES_QHAT)
                    as int64_t;
                a.poly[j.wrapping_add(t) as usize] = lanes_modqhat_plantard_const(
                    con_add(u.wrapping_sub(v), LANES_QHAT),
                    ZETA_RQHAT_INV[h.wrapping_add(i) as usize],
                ) as int64_t;
                j = j.wrapping_add(1);
            }
            j_first = j_first.wrapping_add(t << 1 as ::core::ffi::c_int);
            i = i.wrapping_add(1);
        }
        t <<= 1 as ::core::ffi::c_int;
        m >>= 1 as ::core::ffi::c_int;
    }
    j = 0 as size_t;
    while j < (128 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as size_t {
        u = a.poly[j as usize] as uint64_t;
        v = a
            .poly[j
            .wrapping_add(
                (128 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as size_t,
            ) as usize] as uint64_t;
        a.poly[j as usize] = lanes_modqhat_plantard_const(
            con_sub(u.wrapping_add(v), LANES_QHAT),
            L_INV,
        ) as int64_t;
        a
            .poly[j
            .wrapping_add(
                (128 as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as size_t,
            ) as usize] = lanes_modqhat_plantard_const(
            con_add(u.wrapping_sub(v), LANES_QHAT),
            ZETA_RQHAT_INV[1 as ::core::ffi::c_int as usize],
        ) as int64_t;
        j = j.wrapping_add(1);
    }
}
#[inline]
fn mul_4_plus(
    out: &mut [i64; 4],
    a: &[i64; 4],
    b: &[i64; 4],
    zeta: uint64_t,
) {
    out[0] = lanes_modqhat(
        lanes_modqhat_plantard(
                a[0] as uint64_t,
                b[0] as uint64_t,
            )
            .wrapping_add(
                lanes_modqhat_plantard_const(
                    lanes_modqhat(
                        lanes_modqhat_plantard(
                                a[1] as uint64_t,
                                b[3] as uint64_t,
                            )
                            .wrapping_add(
                                lanes_modqhat_plantard(
                                    a[2] as uint64_t,
                                    b[2] as uint64_t,
                                ),
                            )
                            .wrapping_add(
                                lanes_modqhat_plantard(
                                    a[3] as uint64_t,
                                    b[1] as uint64_t,
                                ),
                            ),
                    ),
                    zeta,
                ),
            ),
    ) as int64_t;
    out[1] = lanes_modqhat(
        lanes_modqhat_plantard(
                a[0] as uint64_t,
                b[1] as uint64_t,
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[1] as uint64_t,
                    b[0] as uint64_t,
                ),
            )
            .wrapping_add(
                lanes_modqhat_plantard_const(
                    lanes_modqhat(
                        lanes_modqhat_plantard(
                                a[2] as uint64_t,
                                b[3] as uint64_t,
                            )
                            .wrapping_add(
                                lanes_modqhat_plantard(
                                    a[3] as uint64_t,
                                    b[2] as uint64_t,
                                ),
                            ),
                    ),
                    zeta,
                ),
            ),
    ) as int64_t;
    out[2] = lanes_modqhat(
        lanes_modqhat_plantard(
                a[0] as uint64_t,
                b[2] as uint64_t,
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[1] as uint64_t,
                    b[1] as uint64_t,
                ),
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[2] as uint64_t,
                    b[0] as uint64_t,
                ),
            )
            .wrapping_add(
                lanes_modqhat_plantard_const(
                    lanes_modqhat_plantard(
                        a[3] as uint64_t,
                        b[3] as uint64_t,
                    ),
                    zeta,
                ),
            ),
    ) as int64_t;
    out[3] = lanes_modqhat(
        lanes_modqhat_plantard(
                a[0] as uint64_t,
                b[3] as uint64_t,
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[1] as uint64_t,
                    b[2] as uint64_t,
                ),
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[2] as uint64_t,
                    b[1] as uint64_t,
                ),
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[3] as uint64_t,
                    b[0] as uint64_t,
                ),
            ),
    ) as int64_t;
}
#[inline]
fn mul_4_minus(
    out: &mut [i64; 4],
    a: &[i64; 4],
    b: &[i64; 4],
    zeta: uint64_t,
) {
    out[0] = lanes_modqhat(
        lanes_modqhat_plantard(
                a[0] as uint64_t,
                b[0] as uint64_t,
            )
            .wrapping_add(LANES_QHAT)
            .wrapping_sub(
                lanes_modqhat_plantard_const(
                    lanes_modqhat(
                        lanes_modqhat_plantard(
                                a[1] as uint64_t,
                                b[3] as uint64_t,
                            )
                            .wrapping_add(
                                lanes_modqhat_plantard(
                                    a[2] as uint64_t,
                                    b[2] as uint64_t,
                                ),
                            )
                            .wrapping_add(
                                lanes_modqhat_plantard(
                                    a[3] as uint64_t,
                                    b[1] as uint64_t,
                                ),
                            ),
                    ),
                    zeta,
                ),
            ),
    ) as int64_t;
    out[1] = lanes_modqhat(
        lanes_modqhat_plantard(
                a[0] as uint64_t,
                b[1] as uint64_t,
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[1] as uint64_t,
                    b[0] as uint64_t,
                ),
            )
            .wrapping_add(LANES_QHAT)
            .wrapping_sub(
                lanes_modqhat_plantard_const(
                    lanes_modqhat(
                        lanes_modqhat_plantard(
                                a[2] as uint64_t,
                                b[3] as uint64_t,
                            )
                            .wrapping_add(
                                lanes_modqhat_plantard(
                                    a[3] as uint64_t,
                                    b[2] as uint64_t,
                                ),
                            ),
                    ),
                    zeta,
                ),
            ),
    ) as int64_t;
    out[2] = lanes_modqhat(
        lanes_modqhat_plantard(
                a[0] as uint64_t,
                b[2] as uint64_t,
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[1] as uint64_t,
                    b[1] as uint64_t,
                ),
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[2] as uint64_t,
                    b[0] as uint64_t,
                ),
            )
            .wrapping_add(LANES_QHAT)
            .wrapping_sub(
                lanes_modqhat_plantard_const(
                    lanes_modqhat_plantard(
                        a[3] as uint64_t,
                        b[3] as uint64_t,
                    ),
                    zeta,
                ),
            ),
    ) as int64_t;
    out[3] = lanes_modqhat(
        lanes_modqhat_plantard(
                a[0] as uint64_t,
                b[3] as uint64_t,
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[1] as uint64_t,
                    b[2] as uint64_t,
                ),
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[2] as uint64_t,
                    b[1] as uint64_t,
                ),
            )
            .wrapping_add(
                lanes_modqhat_plantard(
                    a[3] as uint64_t,
                    b[0] as uint64_t,
                ),
            ),
    ) as int64_t;
}
pub fn lanes_rqhat_mul(a: &LANES_Rqhat, b: &LANES_Rqhat) -> LANES_Rqhat {
    let mut out = LANES_Rqhat::default();
    for (i, dst) in out.poly.chunks_exact_mut(SUBRING_SIZE).enumerate() {
        let offset = SUBRING_SIZE * i;
        let a = a.poly[offset..].first_chunk().unwrap();
        let b = b.poly[offset..].first_chunk().unwrap();
        let dst = dst.first_chunk_mut().unwrap();
        let zeta = ZETA_RQHAT[16 + i / 2];
        if i % 2 == 0 {
            mul_4_plus(dst, a, b, zeta);
        } else {
            mul_4_minus(dst, a, b, zeta);
        }
    }
    out
}

pub fn lanes_rqhat_add_assign_nomodqhat(a: &mut LANES_Rqhat, b: &LANES_Rqhat) {
    for (x, y) in a.poly.iter_mut().zip(&b.poly) {
        *x += *y;
    }
}

pub fn lanes_rqhat_sub_nomodqhat(a: &LANES_Rqhat, b: &LANES_Rqhat) -> LANES_Rqhat {
    LANES_Rqhat {
        poly: core::array::from_fn(|i| {
            ((a.poly[i] - b.poly[i]) as u64).wrapping_add(LANES_QHAT) as i64
        }),
    }
}

fn lanes_rqhat_inner_product_nomodqhat(a: &[LANES_Rqhat], b: &[LANES_Rqhat]) -> LANES_Rqhat {
    assert_eq!(a.len(), b.len());
    let mut sum = LANES_Rqhat::default();
    for (a, b) in a.iter().zip(b) {
        lanes_rqhat_add_assign_nomodqhat(&mut sum, &lanes_rqhat_mul(a, b));
    }
    sum
}

pub fn lanes_rqhat_modqhat(a: &mut LANES_Rqhat) {
    for coeff in &mut a.poly {
        *coeff = lanes_modqhat(*coeff as u64) as i64;
    }
}

pub fn lanes_rqhat_add(a: &LANES_Rqhat, b: &LANES_Rqhat) -> LANES_Rqhat {
    let mut sum = *a;
    lanes_rqhat_add_assign_nomodqhat(&mut sum, b);
    lanes_rqhat_modqhat(&mut sum);
    sum
}

pub fn lanes_rqhat_sub(a: &LANES_Rqhat, b: &LANES_Rqhat) -> LANES_Rqhat {
    let mut difference = lanes_rqhat_sub_nomodqhat(a, b);
    lanes_rqhat_modqhat(&mut difference);
    difference
}

pub fn lanes_rqhat_inner_product_nomodqhat_B0(
    row: &[LANES_Rqhat; 22],
    x: &[LANES_Rqhat; 22],
    index: usize,
) -> LANES_Rqhat {
    let mut sum = lanes_rqhat_inner_product_nomodqhat(&row[7..], &x[7..]);
    lanes_rqhat_add_assign_nomodqhat(&mut sum, &x[index]);
    sum
}

pub fn lanes_rqhat_inner_product_B0(
    row: &[LANES_Rqhat; 22],
    x: &[LANES_Rqhat; 22],
    index: usize,
) -> LANES_Rqhat {
    let mut sum = lanes_rqhat_inner_product_nomodqhat_B0(row, x, index);
    lanes_rqhat_modqhat(&mut sum);
    sum
}

pub fn lanes_rqhat_inner_product_nomodqhat_b(
    row: &[LANES_Rqhat; 22],
    x: &[LANES_Rqhat; 22],
    index: usize,
) -> LANES_Rqhat {
    let mut sum = lanes_rqhat_inner_product_nomodqhat(&row[16..], &x[16..]);
    lanes_rqhat_add_assign_nomodqhat(&mut sum, &x[7 + index]);
    sum
}

pub fn lanes_rqhat_inner_product_b(
    row: &[LANES_Rqhat; 22],
    x: &[LANES_Rqhat; 22],
    index: usize,
) -> LANES_Rqhat {
    let mut sum = lanes_rqhat_inner_product_nomodqhat_b(row, x, index);
    lanes_rqhat_modqhat(&mut sum);
    sum
}
pub fn lanes_r_pspm(
    u: &mut LANES_Rqhat_16,
    c: &LANES_Rqhat_16,
    a: &LANES_Rqhat_16,
) {
    let mut w: [int16_t; 256] = [
        0 as ::core::ffi::c_int as int16_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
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
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    i = 0 as size_t;
    while i < 128 as size_t {
        if c.poly[i as usize] as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            j = 0 as size_t;
            while j < 128 as size_t {
                w[i.wrapping_add(j) as usize] = (w[i.wrapping_add(j) as usize]
                    as ::core::ffi::c_int + a.poly[j as usize] as ::core::ffi::c_int)
                    as int16_t;
                j = j.wrapping_add(1);
            }
        }
        if c.poly[i as usize] as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
            j = 0 as size_t;
            while j < 128 as size_t {
                w[i.wrapping_add(j) as usize] = (w[i.wrapping_add(j) as usize]
                    as ::core::ffi::c_int - a.poly[j as usize] as ::core::ffi::c_int)
                    as int16_t;
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < 128 as size_t {
        u.poly[i as usize] = (w[i as usize] as ::core::ffi::c_int
            - w[i.wrapping_add(128 as size_t) as usize] as ::core::ffi::c_int)
            as int16_t;
        i = i.wrapping_add(1);
    }
}
pub fn lanes_r_add_assign(a: &mut LANES_Rqhat_16, b: &LANES_Rqhat_16) {
    for (x, y) in a.poly.iter_mut().zip(&b.poly) {
        *x = x.wrapping_add(*y);
    }
}
