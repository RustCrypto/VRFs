//! LANES+ commitments and proofs built on LANES.

pub(crate) mod rq;
#[cfg(test)]
mod tests;

use crate::lanes;
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use crate::{
    lanes::mp,
    prg::{Aes256Ctr, gaussian},
};
use alloc::{vec, vec::Vec};
use shake::{ExtendableOutput, Shake256};

/// Small CRT modulus used by LANES+ and the rounding proof.
pub(crate) const Q0: u64 = 61;

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[derive(Copy, Clone)]
pub struct SecretCommitment<'a> {
    pub lanes_com_sec: lanes::SecretCommitment,
    pub m: &'a rq::Poly,
    pub r: &'a [rq::Poly],
    pub v: &'a [i64; 128],
    pub u: rq::Poly,
}
#[derive(Copy, Clone)]
#[expect(non_snake_case, reason = "A, B, G1 and G2 follow the notation for the LANES+ relation")]
pub struct Ulp<'a> {
    pub A_crt: &'a [rq::Crt],
    pub B_crt: &'a rq::Crt,
    pub t_crt: &'a rq::Crt,
    pub G1: &'a [[i64; 32]; 32],
    pub G2: &'a [[i64; 128]; 32],
}
#[derive(Clone, Default)]
pub struct Proof {
    pub lanes_proof: lanes::Proof,
    pub c: rq::Poly,
    pub z: Vec<rq::Poly>,
    pub f: rq::Poly,
}
/// Optional callback to append `rho_len` bytes to the LANES+ transcript.
#[derive(Copy, Clone)]
pub struct Rho<'a> {
    #[cfg(feature = "hazmat")]
    pub statement: Option<[u8; 32]>,
    pub rho_len: usize,
    pub callback: &'a dyn Fn(&mut [u8], &[rq::Crt]),
}
#[inline]
fn ct_lt(x: u64, y: u64) -> u64 {
    return x.wrapping_sub(y);
}
#[inline]
fn store_32(buf: &mut Vec<u8>, x: u32) {
    buf.extend_from_slice(&x.to_le_bytes());
}
#[inline]
fn store_40(buf: &mut Vec<u8>, x: u64) {
    buf.extend_from_slice(&x.to_le_bytes()[..5]);
}
#[inline]
pub(crate) fn norm_check(z: &[rq::Poly], bound: u64) -> u64 {
    let mut ret = 0;
    for poly in z {
        for &coeff in &poly.poly {
            let x = coeff as u64;
            ret |= ct_lt(bound, x) | ct_lt(x, bound.wrapping_neg());
        }
    }
    ret
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
fn build_lanes_m(s: &mut [i64; 192], u: &rq::Poly, m: &rq::Poly, v: &[i64; 128]) {
    s[..32].copy_from_slice(&u.poly);
    s[32..64].copy_from_slice(&m.poly);
    s[64..].copy_from_slice(v);
}
/// Requires AVX2 and FMA.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma")
)]
pub fn commit(
    pub_0: &mut lanes::PublicCommitment,
    sec: &mut SecretCommitment<'_>,
    pp: &lanes::PublicParams,
    ctx: &mut Aes256Ctr,
) {
    let mut s = [0; 192];
    gaussian::sample_phieta_m(&mut sec.u.poly, ctx);
    build_lanes_m(&mut s, &sec.u, sec.m, sec.v);
    lanes::commit(pub_0, &mut sec.lanes_com_sec, pp, &s, ctx);
}
#[inline]
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
fn rej(
    z: &[rq::Poly],
    c: &[rq::Poly],
    sigma_6: u64,
    rej_bernoulli: impl FnOnce(i64) -> u64,
) -> u64 {
    assert_eq!(z.len(), c.len());
    let mut x = 0u64;
    for (z, c) in z.iter().zip(c) {
        for (&z, &c) in z.poly.iter().zip(&c.poly) {
            x = x.wrapping_add((c * c - 2 * z * c) as u64);
        }
    }
    (norm_check(z, sigma_6) | rej_bernoulli(x as i64)) >> 63
}
#[inline]
fn hash(
    c: &mut rq::Poly,
    pp: &lanes::PublicParams,
    ulp: &Ulp<'_>,
    com_pub: &lanes::PublicCommitment,
    w_crt: &rq::Crt,
    rho: Option<&Rho<'_>>,
    rho_in: &[rq::Crt],
) -> [u8; 32] {
    let mut transcript = Vec::new();
    #[cfg(feature = "hazmat")]
    if let Some(statement) = rho.and_then(|r| r.statement.as_ref()) {
        transcript.extend_from_slice(crate::hazmat::OUTER_DOMAIN);
        transcript.extend_from_slice(statement);
    }
    for row in pp.B0.iter().chain(pp.b.iter()) {
        for poly in row {
            for &coeff in &poly.poly {
                store_32(&mut transcript, coeff as u32);
            }
        }
    }
    for poly in ulp.A_crt.iter().chain([ulp.B_crt, ulp.t_crt]) {
        for (&q0, &p) in poly.poly_q0.iter().zip(&poly.poly_p) {
            transcript.push(q0 as u8);
            store_32(&mut transcript, p as u32);
        }
    }
    for &coeff in ulp.G1.as_flattened().iter().chain(ulp.G2.as_flattened()) {
        store_40(&mut transcript, coeff as u64);
    }
    for poly in com_pub.t0.iter().chain(&com_pub.t) {
        for &coeff in &poly.poly {
            store_32(&mut transcript, coeff as u32);
        }
    }
    for (&q0, &p) in w_crt.poly_q0.iter().zip(&w_crt.poly_p) {
        transcript.push(q0 as u8);
        store_32(&mut transcript, p as u32);
    }
    if let Some(rho) = rho {
        let offset = transcript.len();
        let len = offset
            .checked_add(rho.rho_len)
            .expect("LaV transcript length overflow");
        transcript.resize(len, 0);
        (rho.callback)(&mut transcript[offset..], rho_in);
    }
    let mut hash_out = [0; 32];
    Shake256::digest_xof(&transcript, &mut hash_out);
    for (coeff, byte) in c.poly.iter_mut().zip(hash_out) {
        let magnitude = i64::from(byte & 15) + 1;
        let sign = i64::from((byte >> 4) & 1);
        *coeff = (1 - 2 * sign) * magnitude;
    }
    hash_out
}

fn inner_transcript(
    digest: &[u8; 32],
    proof: &Proof,
    rho: Option<&Rho<'_>>,
) -> lanes::InnerTranscript {
    #[cfg(feature = "hazmat")]
    if rho.is_some_and(|r| r.statement.is_some()) {
        return lanes::InnerTranscript::Compact(crate::hazmat::inner_statement(digest, &proof.z, &proof.f));
    }
    #[cfg(not(feature = "hazmat"))]
    let _ = (digest, proof, rho);
    lanes::InnerTranscript::Reference
}
fn set_ulp_prime_fixed(
    l: &mut [[i64; 192]; 64],
    u: &mut [i64; 64],
    g1: &[[i64; 32]; 32],
    g2: &[[i64; 128]; 32],
) {
    l.fill([0; 192]);
    for i in 0..32 {
        l[i][i] = 1;
        l[32 + i][32..64].copy_from_slice(&g1[i]);
        for (dst, &x) in l[32 + i][64..].iter_mut().zip(&g2[i]) {
            *dst = -x;
        }
    }
    u[32..].fill(0);
}
#[inline]
fn set_ulp_prime(
    l: &mut [[i64; 192]; 64],
    u: &mut [i64; 64],
    c: &rq::Poly,
    f: &rq::Poly,
) {
    for i in 0..32 {
        for j in (32 - i)..32 {
            l[j - (32 - i)][32 + i] = -c.poly[j];
        }
        for j in i..32 {
            l[j][32 + i] = c.poly[j - i];
        }
    }
    u[..32].copy_from_slice(&f.poly);
}
pub(crate) const PHIETA_M_SIGMA_6: u64 = 6_256_029;
pub(crate) const PHIETA_SIGMA_6: u64 = 1_318_888;
/// Requires AVX2, FMA, and SSE4.1.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma,sse4.1")
)]
pub fn prove(
    out: &mut Proof,
    pp: &lanes::PublicParams,
    mp_prove: fn(mp::Proof<'_>, mp::ProverInput<'_>),
    ulp: &Ulp<'_>,
    com_pub: &lanes::PublicCommitment,
    com_sec: &SecretCommitment<'_>,
    ctx: &mut Aes256Ctr,
    rho: Option<&Rho<'_>>,
    #[cfg(feature = "hazmat")] low: Option<&[lanes::rqhat::Poly; 7]>,
) -> bool {
    let mut u_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut w_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut b_u_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut lanes_matrix: [[i64; 192]; 64] = [[0; 192]; 64];
    let mut lanes_u: [i64; 64] = [0; 64];
    let mut lanes_s: [i64; 192] = [0; 192];
    let dim_r = ulp.A_crt.len();
    assert_eq!(dim_r, com_sec.r.len());
    out.z.resize(dim_r, rq::Poly::default());
    let mut y = vec![rq::Poly::default(); dim_r];
    let mut y_crt = vec![rq::Crt::default(); dim_r];
    let mut cr = vec![rq::Poly::default(); dim_r];
    rq::to_crt(&mut u_crt, &com_sec.u);
    rq::crt_mul(&mut b_u_crt, ulp.B_crt, &u_crt);
    set_ulp_prime_fixed(&mut lanes_matrix, &mut lanes_u, ulp.G1, ulp.G2);
    build_lanes_m(&mut lanes_s, &com_sec.u, com_sec.m, com_sec.v);
    loop {
        for i in 0..dim_r {
            gaussian::sample_phieta(&mut y[i].poly, ctx);
            rq::to_crt(&mut y_crt[i], &y[i]);
        }
        rq::crt_inner_product_nomodq(&mut w_crt, ulp.A_crt, &y_crt);
        rq::crt_add_assign(&mut w_crt, &b_u_crt);
        let digest = hash(&mut out.c, pp, ulp, com_pub, &w_crt, rho, &y_crt);
        for i in 0..dim_r {
            cr[i] = rq::mul(&out.c, &com_sec.r[i]);
            rq::add(&mut out.z[i], &y[i], &cr[i]);
        }
        let cm = rq::mul(&out.c, com_sec.m);
        rq::add(&mut out.f, &com_sec.u, &cm);
        if rej(&out.z, &cr, PHIETA_SIGMA_6, |x| gaussian::rej_phieta(x, ctx)) != 0 {
            continue;
        }
        if rej(
            core::slice::from_ref(&out.f),
            core::slice::from_ref(&cm),
            PHIETA_M_SIGMA_6,
            |x| gaussian::rej_phieta_m(x, ctx),
        ) != 0 {
            continue;
        }
        set_ulp_prime(&mut lanes_matrix, &mut lanes_u, &out.c, &out.f);
        let ulp_prime = lanes::Ulp { A: &lanes_matrix, u: &lanes_u };
        let transcript = inner_transcript(&digest, out, rho);
        return lanes::prove(
            &mut out.lanes_proof, pp, mp_prove, &ulp_prime, &com_sec.lanes_com_sec,
            &lanes_s, 2, 6, ctx, &transcript,
            #[cfg(feature = "hazmat")]
            low,
        );
    }
}
pub fn verify(
    pp: &lanes::PublicParams,
    ulp: &Ulp<'_>,
    com_pub: &lanes::PublicCommitment,
    in_0: &Proof,
    rho: Option<&Rho<'_>>,
) -> ::core::ffi::c_int {
    let mut f_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut c_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut w_prime_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut c_prime: rq::Poly = rq::Poly { poly: [0; 32] };
    let mut offset: rq::Poly = rq::Poly { poly: [0; 32] };
    let mut f_prime: rq::Poly = rq::Poly { poly: [0; 32] };
    let mut lanes_matrix: [[i64; 192]; 64] = [[0; 192]; 64];
    let mut lanes_u: [i64; 64] = [0; 64];
    let mut buf_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    if in_0.z.len() != ulp.A_crt.len() {
        return 0;
    }
    if norm_check(&in_0.z, PHIETA_SIGMA_6) >> 63 as ::core::ffi::c_int
        != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    if norm_check(core::slice::from_ref(&in_0.f), PHIETA_M_SIGMA_6)
        >> 63 as ::core::ffi::c_int != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut z_crt = vec![rq::Crt::default(); ulp.A_crt.len()];
    for i in 0..ulp.A_crt.len() {
        rq::to_crt(&mut z_crt[i], &in_0.z[i]);
    }
    for i in 0usize..32 {
        offset.poly[i as usize] = Q0
            .wrapping_sub(1 as u64)
            .wrapping_div(2 as u64) as i64;
    }
    offset = rq::mul(&offset, &in_0.c);
    rq::add(&mut f_prime, &in_0.f, &offset);
    rq::to_crt(&mut f_crt, &f_prime);
    rq::to_crt(&mut c_crt, &in_0.c);
    rq::crt_inner_product_nomodq(&mut w_prime_crt, ulp.A_crt, &z_crt);
    drop(z_crt);
    rq::crt_mul(&mut buf_crt, ulp.B_crt, &f_crt);
    rq::crt_add_assign_nomodq(&mut w_prime_crt, &buf_crt);
    rq::crt_mul(&mut buf_crt, &c_crt, ulp.t_crt);
    rq::crt_sub_assign(&mut w_prime_crt, &buf_crt);
    let digest = hash(&mut c_prime, pp, ulp, com_pub, &w_prime_crt, rho, &[]);
    for i in 0usize..32 {
        if in_0.c.poly[i as usize] != c_prime.poly[i as usize] {
            return 0 as ::core::ffi::c_int;
        }
    }
    set_ulp_prime_fixed(&mut lanes_matrix, &mut lanes_u, ulp.G1, ulp.G2);
    set_ulp_prime(&mut lanes_matrix, &mut lanes_u, &in_0.c, &in_0.f);
    let ulp_prime = lanes::Ulp {
        A: &lanes_matrix,
        u: &lanes_u,
    };
    return lanes::verify(
        pp,
        &ulp_prime,
        com_pub,
        &in_0.lanes_proof,
        (6 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) as usize,
        6 as usize,
        &inner_transcript(&digest, in_0, rho),
    );
}
