use crate::lanes::{
    self,
    plus::{self, rq},
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use crate::{
    lanes::{mp, rqhat},
    prg::Aes256Ctr,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use alloc::vec;

#[derive(Copy, Clone)]
#[expect(non_snake_case, reason = "B_crt names the public vector B in CRT form")]
pub struct Ulp<'a> {
    pub B_crt: &'a [rq::Crt],
    pub v: &'a rq::Poly,
}
#[derive(Clone, Default)]
pub struct Proof {
    pub t: lanes::PublicCommitment,
    pub pi: plus::Proof,
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
const Q0_DECOMP: &[[i8; 4]; plus::Q0 as usize] = &[
    [-1, -1, -1, -1],
    [0, -1, -1, -1],
    [1, -1, -1, -1],
    [-1, 0, -1, -1],
    [0, 0, -1, -1],
    [1, 0, -1, -1],
    [-1, 1, -1, -1],
    [0, 1, -1, -1],
    [1, 1, -1, -1],
    [-1, -1, 0, -1],
    [0, -1, 0, -1],
    [1, -1, 0, -1],
    [-1, 0, 0, -1],
    [0, 0, 0, -1],
    [1, 0, 0, -1],
    [-1, 1, 0, -1],
    [0, 1, 0, -1],
    [-1, -1, -1, 0],
    [0, -1, -1, 0],
    [1, -1, -1, 0],
    [-1, 0, -1, 0],
    [0, 0, -1, 0],
    [1, 0, -1, 0],
    [-1, 1, -1, 0],
    [0, 1, -1, 0],
    [1, 1, -1, 0],
    [-1, -1, 0, 0],
    [0, -1, 0, 0],
    [1, -1, 0, 0],
    [-1, 0, 0, 0],
    [0, 0, 0, 0],
    [1, 0, 0, 0],
    [-1, 1, 0, 0],
    [0, 1, 0, 0],
    [1, 1, 0, 0],
    [-1, -1, 1, 0],
    [0, -1, 1, 0],
    [1, -1, 1, 0],
    [-1, 0, 1, 0],
    [0, 0, 1, 0],
    [1, 0, 1, 0],
    [-1, 1, 1, 0],
    [0, 1, 1, 0],
    [1, 1, 1, 0],
    [0, -1, 0, 1],
    [1, -1, 0, 1],
    [-1, 0, 0, 1],
    [0, 0, 0, 1],
    [1, 0, 0, 1],
    [-1, 1, 0, 1],
    [0, 1, 0, 1],
    [1, 1, 0, 1],
    [-1, -1, 1, 1],
    [0, -1, 1, 1],
    [1, -1, 1, 1],
    [-1, 0, 1, 1],
    [0, 0, 1, 1],
    [1, 0, 1, 1],
    [-1, 1, 1, 1],
    [0, 1, 1, 1],
    [1, 1, 1, 1],
];
const GADGET: [i64; 4] = [1, 3, 9, 17];

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn decompose_q0(coeff: i64) -> [i64; 4] {
    use ctutils::CtLookup;

    // The coefficient depends on the secret key. Scan every row and return zeros on a miss.
    Q0_DECOMP.ct_lookup(coeff).unwrap_or_default().map(i64::from)
}

fn set_lanes_plus_ulp(
    b_crt: &mut rq::Crt,
    t_crt: &mut rq::Crt,
    g1: &mut [[i64; 32]; 32],
    g2: &mut [[i64; 128]; 32],
    v: &rq::Poly,
) {
    *b_crt = rq::Crt::default();
    b_crt.poly_q0[0] = 60;
    b_crt.poly_p[0] = 773_725_730;
    rq::rounding_mulq0_to_crt(t_crt, v);
    for i in 0..32 {
        g1[i].fill(0);
        g1[i][i] = 1;
        g2[i].fill(0);
        g2[i][4 * i..4 * i + 4].copy_from_slice(&GADGET);
    }
}
/// Requires AVX2, FMA, and SSE4.1.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma,sse4.1")
)]
pub fn prove(
    out: &mut Proof,
    pp: &lanes::PublicParams,
    ulp: &Ulp<'_>,
    s: &[rq::Poly],
    ctx: &mut Aes256Ctr,
    rho: Option<&plus::Rho<'_>>,
) -> bool {
    let mut e: rq::Poly = rq::Poly { poly: [0; 32] };
    let mut e_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut q0_v_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut gadget: [[i64; 128]; 32] = [[0; 128]; 32];
    let mut neg_identity_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut identity: [[i64; 32]; 32] = [[0; 32]; 32];
    assert_eq!(s.len(), ulp.B_crt.len());
    assert!(!s.is_empty());
    let mut s_crt = vec![rq::Crt::default(); s.len()];
    for (dst, src) in s_crt.iter_mut().zip(s) {
        rq::to_crt(dst, src);
    }
    rq::crt_inner_product_nomodq(&mut e_crt, ulp.B_crt, &s_crt);
    drop(s_crt);
    set_lanes_plus_ulp(&mut neg_identity_crt, &mut q0_v_crt, &mut identity, &mut gadget, ulp.v);
    rq::crt_sub_assign_nomodq(&mut e_crt, &q0_v_crt);
    rq::from_crt(&mut e, &e_crt);
    let mut b = [0; 128];
    for (coeff, digits) in e.poly.iter_mut().zip(b.chunks_exact_mut(4)) {
        digits.copy_from_slice(&decompose_q0(*coeff));
        *coeff = coeff.wrapping_sub((plus::Q0 / 2) as i64);
    }
    let mut lanes_plus_com_sec: plus::SecretCommitment = plus::SecretCommitment {
        lanes_com_sec: lanes::SecretCommitment {
            r: [rqhat::Poly16 { poly: [0; 128] }; 22],
        },
        m: &e,
        r: s,
        v: &b,
        u: rq::Poly { poly: [0; 32] },
    };
    plus::commit(&mut out.t, &mut lanes_plus_com_sec, pp, ctx);
    #[cfg(feature = "hazmat")]
    let low = rho.and_then(|r| r.statement.as_ref())
        .map(|_| crate::hazmat::split_commitment(&mut out.t.t0));
    let lanes_plus_ulp = plus::Ulp {
        A_crt: ulp.B_crt,
        B_crt: &neg_identity_crt,
        t_crt: &q0_v_crt,
        G1: &identity,
        G2: &gadget,
    };
    plus::prove(
        &mut out.pi, pp, mp::prove, &lanes_plus_ulp, &out.t, &lanes_plus_com_sec,
        ctx, rho,
        #[cfg(feature = "hazmat")]
        low.as_ref(),
    )
}
pub fn verify(
    pp: &lanes::PublicParams,
    ulp: &Ulp<'_>,
    in_0: &Proof,
    rho: Option<&plus::Rho<'_>>,
) -> ::core::ffi::c_int {
    if ulp.B_crt.is_empty() {
        return 0;
    }
    let mut q0_v_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut gadget: [[i64; 128]; 32] = [[0; 128]; 32];
    let mut neg_identity_crt: rq::Crt = rq::Crt {
        poly_q0: [0; 32],
        poly_p: [0; 32],
    };
    let mut identity: [[i64; 32]; 32] = [[0; 32]; 32];
    set_lanes_plus_ulp(&mut neg_identity_crt, &mut q0_v_crt, &mut identity, &mut gadget, ulp.v);
    let lanes_plus_ulp = plus::Ulp {
        A_crt: ulp.B_crt,
        B_crt: &neg_identity_crt,
        t_crt: &q0_v_crt,
        G1: &identity,
        G2: &gadget,
    };
    plus::verify(pp, &lanes_plus_ulp, &in_0.t, &in_0.pi, rho)
}

#[cfg(all(
    test,
    any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")
))]
mod tests {
    use super::{Q0_DECOMP, decompose_q0};

    #[test]
    fn q0_decomposition_matches_reference_scan() {
        for (i, row) in Q0_DECOMP.iter().enumerate() {
            assert_eq!(decompose_q0(i as i64), row.map(i64::from));
        }
        for coeff in [i64::MIN, -1, Q0_DECOMP.len() as i64, 1 << 32, i64::MAX] {
            assert_eq!(decompose_q0(coeff), [0; 4]);
        }
    }
}
