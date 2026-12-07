use alloc::{boxed::Box, vec::Vec};
use super::{
    LANES_QHAT,
    lanes_rqhat::{
        lanes_rqhat_add, lanes_rqhat_inner_product_b, lanes_rqhat_inner_product_b0,
        lanes_rqhat_inner_product_nomodqhat_b, lanes_rqhat_intt, lanes_rqhat_modqhat,
        lanes_rqhat_mul, lanes_rqhat_ntt,
    },
    lanes_sampler::lanes_sampler_rqhat_1d,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use super::{
    lanes_mp::{LanesMpProof, LanesMpProverInput},
    lanes_rqhat::{lanes_r_add_assign, lanes_r_pspm},
    lanes_sampler::{lanes_sampler_c, lanes_sampler_rqhat},
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use crate::prg::gaussian::{gaussian_sampler_s1, gaussian_sampler_s2};

pub use super::{
    lanes_mp::LanesMpVerifierInput,
    lanes_rqhat::{LanesRqhat, LanesRqhat16},
};
pub use crate::prg::aes256ctr::Aes256Ctr;

#[expect(non_snake_case, reason = "B0 names the LANES commitment matrix")]
pub struct LanesPublicParams {
    pub B0: Box<[[LanesRqhat; 22]; 7]>,
    pub b: Box<[[LanesRqhat; 22]; 9]>,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct LanesPublicCommitment {
    pub t0: [LanesRqhat; 7],
    pub t: [LanesRqhat; 6],
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LanesSecretCommitment {
    pub r: [LanesRqhat16; 22],
}
#[derive(Copy, Clone)]
#[expect(non_snake_case, reason = "A names the matrix in the LANES linear relation")]
pub struct LanesUlp<'a> {
    pub A: &'a [[i64; 192]],
    pub u: &'a [i64],
}
#[derive(Clone, Default)]
#[expect(non_snake_case, reason = "tN names the proof component in the reference vectors")]
pub struct LanesProof {
    #[cfg(feature = "hazmat")]
    pub(crate) compact: crate::hazmat::Opening,
    pub tN: [LanesRqhat; 3],
    pub w: [LanesRqhat; 7],
    pub alpha: [LanesRqhat; 6],
    pub gamma: Vec<i64>,
    pub h: LanesRqhat,
    pub v: LanesRqhat,
    pub v_prime: LanesRqhat,
    pub c: LanesRqhat16,
    pub z: [LanesRqhat16; 22],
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
fn lanes_modqhat_plantard(a: u64, b: u64) -> u64 {
    return lanes_plantard(a, b, 4458602998682878017 as u64, LANES_QHAT);
}
#[inline]
fn lanes_modqhat_plantard_const(a: u64, b: u64) -> u64 {
    return lanes_plantard_const(a, b, LANES_QHAT);
}
#[inline]
fn lanes_modqhat(a: u64) -> u64 {
    return lanes_modqhat_plantard_const(a, 274861388769 as u64);
}
#[inline]
fn lanes_modqhat_plantard_convert(a: u64) -> u64 {
    return lanes_modqhat_plantard_const(a, 5855145954016288630 as u64);
}
pub fn lanes_gen(out: &mut LanesPublicParams, ctx: &mut Aes256Ctr) {
    for (i, row) in out.B0.iter_mut().enumerate() {
        row[..7].fill(LanesRqhat::default());
        for coeff in row[i].poly.iter_mut().step_by(4) {
            *coeff = PLANTARD_FACTOR;
        }
        lanes_sampler_rqhat_1d(&mut row[7..], ctx);
    }
    for (i, row) in out.b.iter_mut().enumerate() {
        row[..16].fill(LanesRqhat::default());
        for coeff in row[7 + i].poly.iter_mut().step_by(4) {
            *coeff = PLANTARD_FACTOR;
        }
        lanes_sampler_rqhat_1d(&mut row[16..], ctx);
    }
}
/// Requires AVX2 and FMA.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma")
)]
pub fn lanes_com(
    pub_0: &mut LanesPublicCommitment,
    sec: &mut LanesSecretCommitment,
    pp: &LanesPublicParams,
    m: &[i64; 192],
    ctx: &mut Aes256Ctr,
) {
    let mut r_ntt: [LanesRqhat; 22] = [LanesRqhat { poly: [0; 128] }; 22];
    for i in 0usize..22 {
        gaussian_sampler_s1(&mut sec.r[i].poly, ctx);
        for j in 0usize..128 {
            r_ntt[i as usize].poly[j as usize] = con_add(
                sec.r[i as usize].poly[j as usize] as u64,
                LANES_QHAT,
            ) as i64;
        }
        lanes_rqhat_ntt(&mut r_ntt[i]);
    }
    for i in 0usize..7 {
        pub_0.t0[i] = lanes_rqhat_inner_product_b0(&pp.B0[i], &r_ntt, i);
    }
    for i in 0usize..6 {
        pub_0.t[i] = lanes_rqhat_inner_product_nomodqhat_b(&pp.b[i], &r_ntt, i);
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
                    lanes_modqhat_plantard_convert(
                        con_add(
                            m[32 * i + j] as u64,
                            LANES_QHAT,
                        ),
                    ),
                ) as i64;
        }
        lanes_rqhat_modqhat(&mut pub_0.t[i]);
    }
}
/// Requires AVX2 and FMA.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma")
)]
pub fn lanes_prove(
    out: &mut LanesProof,
    pp: &LanesPublicParams,
    lanes_mp_prove: fn(LanesMpProof<'_>, LanesMpProverInput<'_>),
    ulp: &LanesUlp<'_>,
    com_sec: &LanesSecretCommitment,
    m: &[i64; 192],
    m_alpha1: usize,
    m_alpha2: usize,
    ctx: &mut Aes256Ctr,
    transcript: &InnerTranscript,
    #[cfg(feature = "hazmat")] low: Option<&[LanesRqhat; 7]>,
) -> bool {
    assert!(!ulp.A.is_empty() && ulp.A.len() == ulp.u.len());
    assert!(m_alpha1 <= m_alpha2 && m_alpha2 <= out.alpha.len());
    let mut g: LanesRqhat = LanesRqhat { poly: [0; 128] };
    let mut r_ntt: [LanesRqhat; 22] = [LanesRqhat { poly: [0; 128] }; 22];
    let mut y: [LanesRqhat16; 22] = [LanesRqhat16 { poly: [0; 128] }; 22];
    let mut y_ntt: [LanesRqhat; 22] = [LanesRqhat { poly: [0; 128] }; 22];
    let mut b_y: [LanesRqhat; 6] = [LanesRqhat { poly: [0; 128] }; 6];
    let mut l_phi: [i64; 192] = [0; 192];
    g.poly[0 as ::core::ffi::c_int as usize] = 0 as i64;
    lanes_sampler_rqhat(&mut g.poly[1..], ctx);
    lanes_rqhat_ntt(&mut g);
    for i in 0usize..22 {
        for j in 0usize..128 {
            r_ntt[i as usize].poly[j as usize] = con_add(
                com_sec.r[i as usize].poly[j as usize] as u64,
                LANES_QHAT,
            ) as i64;
        }
        lanes_rqhat_ntt(&mut r_ntt[i]);
    }
    out.tN[0] = lanes_rqhat_inner_product_nomodqhat_b(&pp.b[6], &r_ntt, 6);
    out.tN[0] = lanes_rqhat_add(&out.tN[0], &g);
    let start = match transcript {
        InnerTranscript::Reference => 0,
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(_) => 7,
    };
    for i in start..22 {
        gaussian_sampler_s2(&mut y[i].poly, ctx);
        for j in 0usize..128 {
            y_ntt[i as usize].poly[j as usize] = con_add(
                y[i as usize].poly[j as usize] as u64,
                LANES_QHAT,
            ) as i64;
        }
        lanes_rqhat_ntt(&mut y_ntt[i]);
    }
    for i in 0usize..7 {
        out.w[i] = lanes_rqhat_inner_product_b0(&pp.B0[i], &y_ntt, i);
    }
    for i in 0usize..6 {
        b_y[i] = lanes_rqhat_inner_product_b(&pp.b[i], &y_ntt, i);
    }
    out.gamma.resize(ulp.A.len(), 0);
    let alpha = &mut out.alpha[..m_alpha2 - m_alpha1];
    let round = match transcript {
        InnerTranscript::Reference => {
            lanes_sampler_rqhat_1d(alpha, ctx);
            lanes_sampler_rqhat(&mut out.gamma, ctx);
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
    let mp_prove_in = LanesMpProverInput {
        m,
        m_alpha1,
        m_alpha2,
        b: &pp.b,
        r_ntt: &r_ntt,
        y_ntt: &y_ntt,
        b_y: &b_y,
    };
    let mp_prove = LanesMpProof {
        tN: out.tN.last_chunk_mut().unwrap(),
        alpha: &out.alpha,
        v: &mut out.v,
    };
    lanes_mp_prove(mp_prove, mp_prove_in);
    for i in 0usize..192 {
        l_phi[i as usize] = lanes_modqhat_plantard(
            con_add(
                ulp.A[0][i as usize]
                    as u64,
                LANES_QHAT,
            ),
            out.gamma[0] as u64,
        ) as i64;
        for j in 1..ulp.A.len() {
            l_phi[i as usize] = lanes_modqhat(
                (l_phi[i as usize] as u64)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            con_add(
                                ulp.A[j][i as usize] as u64,
                                LANES_QHAT,
                            ),
                            out.gamma[j] as u64,
                        ),
                    ),
            ) as i64;
        }
        l_phi[i as usize] = lanes_modqhat_plantard_convert(
            (32 as i64 * l_phi[i as usize]) as u64,
        ) as i64;
    }
    for i in 0usize..128 {
        out.h.poly[i as usize] = g.poly[i as usize];
    }
    let mut u_gamma = lanes_modqhat_plantard(
        con_add(
            ulp.u[0] as u64,
            LANES_QHAT,
        ),
        out.gamma[0] as u64,
    ) as i64;
    for i in 1..ulp.A.len() {
        u_gamma = lanes_modqhat(
            (u_gamma as u64)
                .wrapping_add(
                    lanes_modqhat_plantard(
                        con_add(ulp.u[i] as u64, LANES_QHAT),
                        out.gamma[i] as u64,
                    ),
                ),
        ) as i64;
    }
    let u_gamma = lanes_modqhat_plantard_convert(u_gamma as u64) as i64;
    for i in 0usize..32 {
        let mut x: i64 = lanes_modqhat_plantard(
            l_phi[i as usize] as u64,
            lanes_modqhat_plantard_convert(
                con_add(m[i] as u64, LANES_QHAT),
            ),
        ) as i64;
        for j in 1usize..6 {
            x = (x as u64)
                .wrapping_add(
                    lanes_modqhat_plantard(
                        l_phi[j.wrapping_mul(32 as usize).wrapping_add(i) as usize]
                            as u64,
                        lanes_modqhat_plantard_convert(
                            con_add(
                                m[32 * j + i] as u64,
                                LANES_QHAT,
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
            ) as usize] = lanes_modqhat(
            ((out
                .h
                .poly[i
                .wrapping_mul(
                    (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
                ) as usize] + x) as u64)
                .wrapping_add(LANES_QHAT)
                .wrapping_sub(u_gamma as u64),
        ) as i64;
    }
    out.v_prime = lanes_rqhat_inner_product_nomodqhat_b(&pp.b[6], &y_ntt, 6);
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
                        lanes_modqhat_plantard(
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
    lanes_rqhat_modqhat(&mut out.v_prime);
    match round {
        InnerTranscript::Reference => lanes_sampler_c(&mut out.c, ctx),
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(seed) => {
            out.compact.seed = crate::hazmat::last_round(
                &seed, &out.tN, &out.h, &out.v, &out.v_prime,
            );
            out.c = crate::hazmat::challenge(&out.compact.seed);
        }
    }
    for i in 0usize..22 {
        lanes_r_pspm(&mut out.z[i], &out.c, &com_sec.r[i]);
        lanes_r_add_assign(&mut out.z[i], &y[i]);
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

fn response_norm2(z: &[LanesRqhat16]) -> u64 {
    z.iter()
        .flat_map(|p| &p.poly)
        .map(|&x| i64::from(x).pow(2) as u64)
        .sum()
}

pub fn lanes_ver(
    pp: &LanesPublicParams,
    ulp: &LanesUlp<'_>,
    com_pub: &LanesPublicCommitment,
    pi: &LanesProof,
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
    let mut c_ntt: LanesRqhat = LanesRqhat { poly: [0; 128] };
    let mut h_intt: LanesRqhat = LanesRqhat { poly: [0; 128] };
    let mut l_phi: [i64; 192] = [0; 192];
    let mut tau: LanesRqhat = LanesRqhat { poly: [0; 128] };
    let mut v_prime_rhs: LanesRqhat = LanesRqhat { poly: [0; 128] };
    let mut z_ntt: [LanesRqhat; 22] = [LanesRqhat { poly: [0; 128] }; 22];
    let mut b_z: [LanesRqhat; 6] = [LanesRqhat { poly: [0; 128] }; 6];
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
                LANES_QHAT,
            ) as i64;
        }
        lanes_rqhat_ntt(&mut z_ntt[i]);
    }
    let c = match transcript {
        InnerTranscript::Reference => pi.c,
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(_) => crate::hazmat::challenge(&pi.compact.seed),
    };
    for i in 0usize..128 {
        c_ntt.poly[i as usize] = con_add(
            c.poly[i as usize] as u64,
            LANES_QHAT,
        ) as i64;
    }
    lanes_rqhat_ntt(&mut c_ntt);
    #[cfg(feature = "hazmat")]
    let (mut recovered_alpha, mut recovered_gamma);
    let (alpha, gamma, round) = match transcript {
        InnerTranscript::Reference => {
            for i in 0..7 {
                let b0_z = lanes_rqhat_inner_product_b0(&pp.B0[i], &z_ntt, i);
                let ct = lanes_rqhat_mul(&c_ntt, &com_pub.t0[i]);
                if b0_z.poly != lanes_rqhat_add(&pi.w[i], &ct).poly {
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
            recovered_alpha = [LanesRqhat::default(); 6];
            recovered_gamma = alloc::vec![0; ulp.A.len()];
            let seed = crate::hazmat::first_round(
                base, &pi.tN[0], &high, &mut recovered_alpha[..m_alpha2 - m_alpha1],
                &mut recovered_gamma,
            );
            (&recovered_alpha, &recovered_gamma, InnerTranscript::Compact(seed))
        }
    };
    for i in 0usize..6 {
        b_z[i] = lanes_rqhat_inner_product_b(&pp.b[i], &z_ntt, i);
    }
    let mp_ver = LanesMpVerifierInput {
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
    let v = super::lanes_mp::lanes_mp_open(&mp_ver);
    if matches!(transcript, InnerTranscript::Reference) && v.poly != pi.v.poly {
        return 0 as ::core::ffi::c_int;
    }
    for i in 0usize..128 {
        h_intt.poly[i as usize] = pi.h.poly[i as usize];
    }
    lanes_rqhat_intt(&mut h_intt);
    if h_intt.poly[0 as ::core::ffi::c_int as usize] != 0 {
        return 0 as ::core::ffi::c_int;
    }
    for i in 0usize..192 {
        l_phi[i as usize] = lanes_modqhat_plantard(
            con_add(
                ulp.A[0][i as usize]
                    as u64,
                LANES_QHAT,
            ),
            gamma[0] as u64,
        ) as i64;
        for j in 1..ulp.A.len() {
            l_phi[i as usize] = lanes_modqhat(
                (l_phi[i as usize] as u64)
                    .wrapping_add(
                        lanes_modqhat_plantard(
                            con_add(
                                ulp.A[j][i as usize] as u64,
                                LANES_QHAT,
                            ),
                            gamma[j] as u64,
                        ),
                    ),
            ) as i64;
        }
        l_phi[i as usize] = lanes_modqhat_plantard_convert(
            (32 as i64 * l_phi[i as usize]) as u64,
        ) as i64;
    }
    let mut u_gamma = lanes_modqhat_plantard(
        con_add(
            ulp.u[0] as u64,
            LANES_QHAT,
        ),
        gamma[0] as u64,
    ) as i64;
    for i in 1..ulp.A.len() {
        u_gamma = lanes_modqhat(
            (u_gamma as u64)
                .wrapping_add(
                    lanes_modqhat_plantard(
                        con_add(ulp.u[i] as u64, LANES_QHAT),
                        gamma[i] as u64,
                    ),
                ),
        ) as i64;
    }
    let u_gamma = lanes_modqhat_plantard_convert(u_gamma as u64) as i64;
    for i in 0usize..128 {
        tau.poly[i as usize] = 0 as i64;
    }
    for i in 0usize..32 {
        tau
            .poly[i
            .wrapping_mul(
                (128 as ::core::ffi::c_int / 32 as ::core::ffi::c_int) as usize,
            ) as usize] = LANES_QHAT.wrapping_sub(u_gamma as u64) as i64;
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
                        lanes_modqhat_plantard(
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
    let mut v_prime_lhs = lanes_rqhat_inner_product_nomodqhat_b(&pp.b[6], &z_ntt, 6);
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
                        lanes_modqhat_plantard(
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
    lanes_rqhat_modqhat(&mut v_prime_lhs);
    for i in 0usize..128 {
        v_prime_rhs.poly[i as usize] = lanes_modqhat(
            ((tau.poly[i as usize]
                + pi.tN[0 as ::core::ffi::c_int as usize].poly[i as usize])
                as u64)
                .wrapping_add(LANES_QHAT)
                .wrapping_sub(pi.h.poly[i as usize] as u64),
        ) as i64;
    }
    v_prime_rhs = lanes_rqhat_mul(&c_ntt, &v_prime_rhs);
    match round {
        InnerTranscript::Reference => {
            i32::from(v_prime_lhs.poly == lanes_rqhat_add(&pi.v_prime, &v_prime_rhs).poly)
        }
        #[cfg(feature = "hazmat")]
        InnerTranscript::Compact(seed) => {
            let v_prime = super::lanes_rqhat::lanes_rqhat_sub(&v_prime_lhs, &v_prime_rhs);
            let expected = crate::hazmat::last_round(&seed, &pi.tN, &pi.h, &v, &v_prime);
            i32::from(expected == pi.compact.seed)
        }
    }
}
