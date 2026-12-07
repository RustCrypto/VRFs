//! LANES commitments and proofs.

pub(crate) mod mp;
pub(crate) mod plus;
pub(crate) mod rqhat;
pub(crate) mod sampler;
#[cfg(test)]
mod tests;

use crate::prg::Aes256Ctr;
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use crate::prg::gaussian;
use alloc::{boxed::Box, vec::Vec};

/// Modulus of the LANES polynomial ring.
pub(crate) const QHAT: u64 = 67_112_897;

#[expect(non_snake_case, reason = "B0 names the LANES commitment matrix")]
pub struct PublicParams {
    pub B0: Box<[[rqhat::Poly; 22]; 7]>,
    pub b: Box<[[rqhat::Poly; 22]; 9]>,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct PublicCommitment {
    pub t0: [rqhat::Poly; 7],
    pub t: [rqhat::Poly; 6],
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct SecretCommitment {
    pub r: [rqhat::Poly16; 22],
}
#[derive(Copy, Clone)]
#[expect(non_snake_case, reason = "A names the matrix in the LANES linear relation")]
pub struct Ulp<'a> {
    pub A: &'a [[i64; 192]],
    pub u: &'a [i64],
}
#[derive(Clone, Default)]
#[expect(non_snake_case, reason = "tN names the proof component in the reference vectors")]
pub struct Proof {
    #[cfg(feature = "hazmat")]
    pub(crate) compact: crate::hazmat::Opening,
    pub tN: [rqhat::Poly; 3],
    pub w: [rqhat::Poly; 7],
    pub alpha: [rqhat::Poly; 6],
    pub gamma: Vec<i64>,
    pub h: rqhat::Poly,
    pub v: rqhat::Poly,
    pub v_prime: rqhat::Poly,
    pub c: rqhat::Poly16,
    pub z: [rqhat::Poly16; 22],
}

pub(crate) enum InnerTranscript {
    Reference,
    #[cfg(feature = "hazmat")]
    Compact([u8; 32]),
}
#[inline]
fn con_add(x: u64, q: u64) -> u64 {
    return x.wrapping_add((x >> 63 as ::core::ffi::c_int).wrapping_neg() & q);
}
const PLANTARD_FACTOR: i64 = 21_302_177;

pub fn generate(out: &mut PublicParams, ctx: &mut Aes256Ctr) {
    for (i, row) in out.B0.iter_mut().enumerate() {
        row[..7].fill(rqhat::Poly::default());
        for coeff in row[i].poly.iter_mut().step_by(4) {
            *coeff = PLANTARD_FACTOR;
        }
        sampler::rqhat_1d(&mut row[7..], ctx);
    }
    for (i, row) in out.b.iter_mut().enumerate() {
        row[..16].fill(rqhat::Poly::default());
        for coeff in row[7 + i].poly.iter_mut().step_by(4) {
            *coeff = PLANTARD_FACTOR;
        }
        sampler::rqhat_1d(&mut row[16..], ctx);
    }
}
/// Requires AVX2 and FMA.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma")
)]
pub fn commit(
    pub_0: &mut PublicCommitment,
    sec: &mut SecretCommitment,
    pp: &PublicParams,
    m: &[i64; 192],
    ctx: &mut Aes256Ctr,
) {
    let mut r_ntt: [rqhat::Poly; 22] = [rqhat::Poly { poly: [0; 128] }; 22];
    for i in 0usize..22 {
        gaussian::sample_s1(&mut sec.r[i].poly, ctx);
        for j in 0usize..128 {
            r_ntt[i as usize].poly[j as usize] = con_add(
                sec.r[i as usize].poly[j as usize] as u64,
                QHAT,
            ) as i64;
        }
        rqhat::ntt(&mut r_ntt[i]);
    }
    for i in 0usize..7 {
        pub_0.t0[i] = rqhat::inner_product_b0(&pp.B0[i], &r_ntt, i);
    }
    for i in 0usize..6 {
        pub_0.t[i] = rqhat::inner_product_nomodqhat_b(&pp.b[i], &r_ntt, i);
        for j in 0usize..32 {
            pub_0
                .t[i as usize]
                .poly[j
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                ) as usize] = (pub_0
                .t[i as usize]
                .poly[j
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                ) as usize] as u64)
                .wrapping_add(
                    rqhat::modqhat_plantard_convert(
                        con_add(
                            m[32 * i + j] as u64,
                            QHAT,
                        ),
                    ),
                ) as i64;
        }
        rqhat::reduce(&mut pub_0.t[i]);
    }
}
/// Requires AVX2 and FMA.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma")
)]
pub fn prove(
    out: &mut Proof,
    pp: &PublicParams,
    prove_mp: fn(mp::Proof<'_>, mp::ProverInput<'_>),
    ulp: &Ulp<'_>,
    com_sec: &SecretCommitment,
    m: &[i64; 192],
    m_alpha1: usize,
    m_alpha2: usize,
    ctx: &mut Aes256Ctr,
    transcript: &InnerTranscript,
    #[cfg(feature = "hazmat")] low: Option<&[rqhat::Poly; 7]>,
) -> bool {
    assert!(!ulp.A.is_empty() && ulp.A.len() == ulp.u.len());
    assert!(m_alpha1 <= m_alpha2 && m_alpha2 <= out.alpha.len());
    let mut g: rqhat::Poly = rqhat::Poly { poly: [0; 128] };
    let mut r_ntt: [rqhat::Poly; 22] = [rqhat::Poly { poly: [0; 128] }; 22];
    let mut y: [rqhat::Poly16; 22] = [rqhat::Poly16 { poly: [0; 128] }; 22];
    let mut y_ntt: [rqhat::Poly; 22] = [rqhat::Poly { poly: [0; 128] }; 22];
    let mut b_y: [rqhat::Poly; 6] = [rqhat::Poly { poly: [0; 128] }; 6];
    let mut l_phi: [i64; 192] = [0; 192];
    g.poly[0 as ::core::ffi::c_int as usize] = 0 as i64;
    sampler::rqhat(&mut g.poly[1..], ctx);
    rqhat::ntt(&mut g);
    for i in 0usize..22 {
        for j in 0usize..128 {
            r_ntt[i as usize].poly[j as usize] = con_add(
                com_sec.r[i as usize].poly[j as usize] as u64,
                QHAT,
            ) as i64;
        }
        rqhat::ntt(&mut r_ntt[i]);
    }
    out.tN[0] = rqhat::inner_product_nomodqhat_b(&pp.b[6], &r_ntt, 6);
    out.tN[0] = rqhat::add(&out.tN[0], &g);
    let start = match transcript {
        InnerTranscript::Reference => 0,
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(_) => 7,
    };
    for i in start..22 {
        gaussian::sample_s2(&mut y[i].poly, ctx);
        for j in 0usize..128 {
            y_ntt[i as usize].poly[j as usize] = con_add(
                y[i as usize].poly[j as usize] as u64,
                QHAT,
            ) as i64;
        }
        rqhat::ntt(&mut y_ntt[i]);
    }
    for i in 0usize..7 {
        out.w[i] = rqhat::inner_product_b0(&pp.B0[i], &y_ntt, i);
    }
    for i in 0usize..6 {
        b_y[i] = rqhat::inner_product_b(&pp.b[i], &y_ntt, i);
    }
    out.gamma.resize(ulp.A.len(), 0);
    let alpha = &mut out.alpha[..m_alpha2 - m_alpha1];
    let round = match transcript {
        InnerTranscript::Reference => {
            sampler::rqhat_1d(alpha, ctx);
            sampler::rqhat(&mut out.gamma, ctx);
            InnerTranscript::Reference
        }
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(base) => {
            let high = out.w.map(crate::hazmat::high_mask);
            InnerTranscript::Compact(crate::hazmat::first_round(
                base, &out.tN[0], &high, alpha, &mut out.gamma,
            ))
        }
    };
    let mp_prove_in = mp::ProverInput {
        m,
        m_alpha1,
        m_alpha2,
        b: &pp.b,
        r_ntt: &r_ntt,
        y_ntt: &y_ntt,
        b_y: &b_y,
    };
    let mp_prove = mp::Proof {
        tN: out.tN.last_chunk_mut().unwrap(),
        alpha: &out.alpha,
        v: &mut out.v,
    };
    prove_mp(mp_prove, mp_prove_in);
    for i in 0usize..192 {
        l_phi[i as usize] = rqhat::modqhat_plantard(
            con_add(
                ulp.A[0][i as usize]
                    as u64,
                QHAT,
            ),
            out.gamma[0] as u64,
        ) as i64;
        for j in 1..ulp.A.len() {
            l_phi[i as usize] = rqhat::reduce_coeff(
                (l_phi[i as usize] as u64)
                    .wrapping_add(
                        rqhat::modqhat_plantard(
                            con_add(
                                ulp.A[j][i as usize] as u64,
                                QHAT,
                            ),
                            out.gamma[j] as u64,
                        ),
                    ),
            ) as i64;
        }
        l_phi[i as usize] = rqhat::modqhat_plantard_convert(
            (32 as i64 * l_phi[i as usize]) as u64,
        ) as i64;
    }
    for i in 0usize..128 {
        out.h.poly[i as usize] = g.poly[i as usize];
    }
    let mut u_gamma = rqhat::modqhat_plantard(
        con_add(
            ulp.u[0] as u64,
            QHAT,
        ),
        out.gamma[0] as u64,
    ) as i64;
    for i in 1..ulp.A.len() {
        u_gamma = rqhat::reduce_coeff(
            (u_gamma as u64)
                .wrapping_add(
                    rqhat::modqhat_plantard(
                        con_add(ulp.u[i] as u64, QHAT),
                        out.gamma[i] as u64,
                    ),
                ),
        ) as i64;
    }
    let u_gamma = rqhat::modqhat_plantard_convert(u_gamma as u64) as i64;
    for i in 0usize..32 {
        let mut x: i64 = rqhat::modqhat_plantard(
            l_phi[i as usize] as u64,
            rqhat::modqhat_plantard_convert(
                con_add(m[i] as u64, QHAT),
            ),
        ) as i64;
        for j in 1usize..6 {
            x = (x as u64)
                .wrapping_add(
                    rqhat::modqhat_plantard(
                        l_phi[j.wrapping_mul(32 as usize).wrapping_add(i) as usize]
                            as u64,
                        rqhat::modqhat_plantard_convert(
                            con_add(
                                m[32 * j + i] as u64,
                                QHAT,
                            ),
                        ),
                    ),
                ) as i64;
        }
        out
            .h
            .poly[i
            .wrapping_mul(
                (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
            ) as usize] = rqhat::reduce_coeff(
            ((out
                .h
                .poly[i
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                ) as usize] + x) as u64)
                .wrapping_add(QHAT)
                .wrapping_sub(u_gamma as u64),
        ) as i64;
    }
    out.v_prime = rqhat::inner_product_nomodqhat_b(&pp.b[6], &y_ntt, 6);
    for i in 0usize..6 {
        for j in 0usize..32 {
            for k in 0usize..4 {
                out
                    .v_prime
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_add(k) as usize] = (out
                    .v_prime
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_add(k) as usize] as u64)
                    .wrapping_add(
                        rqhat::modqhat_plantard(
                            l_phi[i.wrapping_mul(32 as usize).wrapping_add(j) as usize]
                                as u64,
                            b_y[i as usize]
                                .poly[j
                                .wrapping_mul(
                                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)
                                        as usize,
                                )
                                .wrapping_add(k) as usize] as u64,
                        ),
                    ) as i64;
            }
        }
    }
    rqhat::reduce(&mut out.v_prime);
    match round {
        InnerTranscript::Reference => sampler::c(&mut out.c, ctx),
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(seed) => {
            out.compact.seed = crate::hazmat::last_round(
                &seed, &out.tN, &out.h, &out.v, &out.v_prime,
            );
            out.c = crate::hazmat::challenge(&out.compact.seed);
        }
    }
    for i in 0usize..22 {
        rqhat::r_pspm(&mut out.z[i], &out.c, &com_sec.r[i]);
        rqhat::r_add_assign(&mut out.z[i], &y[i]);
    }
    #[cfg(feature = "hazmat")]
    if let InnerTranscript::Compact(_) = transcript {
        if response_norm2(&out.z[7..]) >= crate::hazmat::RESPONSE_BOUND {
            return false;
        }
        let Some(hints) = crate::hazmat::make_hints(out, low.expect("rounded commitment")) else {
            return false;
        };
        out.compact.hints = hints;
    }
    true
}
pub(crate) const Z_NORM2_BOUND: u64 = 403_616_040;

fn response_norm2(z: &[rqhat::Poly16]) -> u64 {
    z.iter()
        .flat_map(|p| &p.poly)
        .map(|&x| i64::from(x).pow(2) as u64)
        .sum()
}

pub fn verify(
    pp: &PublicParams,
    ulp: &Ulp<'_>,
    com_pub: &PublicCommitment,
    pi: &Proof,
    m_alpha1: usize,
    m_alpha2: usize,
    transcript: &InnerTranscript,
) -> ::core::ffi::c_int {
    if ulp.A.is_empty()
        || (matches!(transcript, InnerTranscript::Reference) && pi.gamma.len() != ulp.A.len())
        || ulp.u.len() != ulp.A.len()
        || m_alpha1 > m_alpha2
        || m_alpha2 > pi.alpha.len()
    {
        return 0;
    }
    let mut c_ntt: rqhat::Poly = rqhat::Poly { poly: [0; 128] };
    let mut h_intt: rqhat::Poly = rqhat::Poly { poly: [0; 128] };
    let mut l_phi: [i64; 192] = [0; 192];
    let mut tau: rqhat::Poly = rqhat::Poly { poly: [0; 128] };
    let mut v_prime_rhs: rqhat::Poly = rqhat::Poly { poly: [0; 128] };
    let mut z_ntt: [rqhat::Poly; 22] = [rqhat::Poly { poly: [0; 128] }; 22];
    let mut b_z: [rqhat::Poly; 6] = [rqhat::Poly { poly: [0; 128] }; 6];
    let bound = match transcript {
        InnerTranscript::Reference => Z_NORM2_BOUND,
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(_) => crate::hazmat::RESPONSE_BOUND,
    };
    if response_norm2(&pi.z) >= bound {
        return 0 as ::core::ffi::c_int;
    }
    for i in 0usize..22 {
        for j in 0usize..128 {
            z_ntt[i as usize].poly[j as usize] = con_add(
                pi.z[i as usize].poly[j as usize] as u64,
                QHAT,
            ) as i64;
        }
        rqhat::ntt(&mut z_ntt[i]);
    }
    let c = match transcript {
        InnerTranscript::Reference => pi.c,
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(_) => crate::hazmat::challenge(&pi.compact.seed),
    };
    for i in 0usize..128 {
        c_ntt.poly[i as usize] = con_add(
            c.poly[i as usize] as u64,
            QHAT,
        ) as i64;
    }
    rqhat::ntt(&mut c_ntt);
    #[cfg(feature = "hazmat")]
    let (mut recovered_alpha, mut recovered_gamma);
    let (alpha, gamma, round) = match transcript {
        InnerTranscript::Reference => {
            for i in 0..7 {
                let b0_z = rqhat::inner_product_b0(&pp.B0[i], &z_ntt, i);
                let ct = rqhat::mul(&c_ntt, &com_pub.t0[i]);
                if b0_z.poly != rqhat::add(&pi.w[i], &ct).poly {
                    return 0;
                }
            }
            (&pi.alpha, &pi.gamma, InnerTranscript::Reference)
        }
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(base) => {
            let high = crate::hazmat::recover_mask(
                pp, &com_pub.t0, &z_ntt, &c_ntt, &pi.compact.hints,
            );
            recovered_alpha = [rqhat::Poly::default(); 6];
            recovered_gamma = alloc::vec![0; ulp.A.len()];
            let seed = crate::hazmat::first_round(
                base, &pi.tN[0], &high, &mut recovered_alpha[..m_alpha2 - m_alpha1],
                &mut recovered_gamma,
            );
            (&recovered_alpha, &recovered_gamma, InnerTranscript::Compact(seed))
        }
    };
    for i in 0usize..6 {
        b_z[i] = rqhat::inner_product_b(&pp.b[i], &z_ntt, i);
    }
    let mp_ver = mp::VerifierInput {
        t: &com_pub.t,
        tN: pi.tN.last_chunk().unwrap(),
        alpha,
        m_alpha1,
        m_alpha2,
        c_ntt: &c_ntt,
        z_ntt: &z_ntt,
        b: &pp.b,
        b_z: &b_z,
    };
    let v = mp::open(&mp_ver);
    if matches!(transcript, InnerTranscript::Reference) && v.poly != pi.v.poly {
        return 0 as ::core::ffi::c_int;
    }
    for i in 0usize..128 {
        h_intt.poly[i as usize] = pi.h.poly[i as usize];
    }
    rqhat::intt(&mut h_intt);
    if h_intt.poly[0 as ::core::ffi::c_int as usize] != 0 {
        return 0 as ::core::ffi::c_int;
    }
    for i in 0usize..192 {
        l_phi[i as usize] = rqhat::modqhat_plantard(
            con_add(
                ulp.A[0][i as usize]
                    as u64,
                QHAT,
            ),
            gamma[0] as u64,
        ) as i64;
        for j in 1..ulp.A.len() {
            l_phi[i as usize] = rqhat::reduce_coeff(
                (l_phi[i as usize] as u64)
                    .wrapping_add(
                        rqhat::modqhat_plantard(
                            con_add(
                                ulp.A[j][i as usize] as u64,
                                QHAT,
                            ),
                            gamma[j] as u64,
                        ),
                    ),
            ) as i64;
        }
        l_phi[i as usize] = rqhat::modqhat_plantard_convert(
            (32 as i64 * l_phi[i as usize]) as u64,
        ) as i64;
    }
    let mut u_gamma = rqhat::modqhat_plantard(
        con_add(
            ulp.u[0] as u64,
            QHAT,
        ),
        gamma[0] as u64,
    ) as i64;
    for i in 1..ulp.A.len() {
        u_gamma = rqhat::reduce_coeff(
            (u_gamma as u64)
                .wrapping_add(
                    rqhat::modqhat_plantard(
                        con_add(ulp.u[i] as u64, QHAT),
                        gamma[i] as u64,
                    ),
                ),
        ) as i64;
    }
    let u_gamma = rqhat::modqhat_plantard_convert(u_gamma as u64) as i64;
    for i in 0usize..128 {
        tau.poly[i as usize] = 0 as i64;
    }
    for i in 0usize..32 {
        tau
            .poly[i
            .wrapping_mul(
                (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
            ) as usize] = QHAT.wrapping_sub(u_gamma as u64) as i64;
    }
    for i in 0usize..6 {
        for j in 0usize..32 {
            for k in 0usize..4 {
                tau
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_add(k) as usize] = (tau
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_add(k) as usize] as u64)
                    .wrapping_add(
                        rqhat::modqhat_plantard(
                            l_phi[i.wrapping_mul(32 as usize).wrapping_add(j) as usize]
                                as u64,
                            com_pub
                                .t[i as usize]
                                .poly[j
                                .wrapping_mul(
                                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)
                                        as usize,
                                )
                                .wrapping_add(k) as usize] as u64,
                        ),
                    ) as i64;
            }
        }
    }
    let mut v_prime_lhs = rqhat::inner_product_nomodqhat_b(&pp.b[6], &z_ntt, 6);
    for i in 0usize..6 {
        for j in 0usize..32 {
            for k in 0usize..4 {
                v_prime_lhs
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_add(k) as usize] = (v_prime_lhs
                    .poly[j
                    .wrapping_mul(
                        (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_add(k) as usize] as u64)
                    .wrapping_add(
                        rqhat::modqhat_plantard(
                            l_phi[i.wrapping_mul(32 as usize).wrapping_add(j) as usize]
                                as u64,
                            b_z[i as usize]
                                .poly[j
                                .wrapping_mul(
                                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int)
                                        as usize,
                                )
                                .wrapping_add(k) as usize] as u64,
                        ),
                    ) as i64;
            }
        }
    }
    rqhat::reduce(&mut v_prime_lhs);
    for i in 0usize..128 {
        v_prime_rhs.poly[i as usize] = rqhat::reduce_coeff(
            ((tau.poly[i as usize]
                + pi.tN[0 as ::core::ffi::c_int as usize].poly[i as usize])
                as u64)
                .wrapping_add(QHAT)
                .wrapping_sub(pi.h.poly[i as usize] as u64),
        ) as i64;
    }
    v_prime_rhs = rqhat::mul(&c_ntt, &v_prime_rhs);
    match round {
        InnerTranscript::Reference => {
            i32::from(v_prime_lhs.poly == rqhat::add(&pi.v_prime, &v_prime_rhs).poly)
        }
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(seed) => {
            let v_prime = rqhat::sub(&v_prime_lhs, &v_prime_rhs);
            let expected = crate::hazmat::last_round(&seed, &pi.tN, &pi.h, &v, &v_prime);
            i32::from(expected == pi.compact.seed)
        }
    }
}
