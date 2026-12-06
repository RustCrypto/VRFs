use super::LAV_L;
use super::lav_sampler::{lav_sampler_g_crt, lav_sampler_rq_crt_1d, lav_sampler_ternary_1d};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub use super::x86::lav_eval;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use crate::{lanes_plus::lanes_plus_rq::lanes_plus_rq_crt_inner_product_nomodq, rounding::r_prove};
use crate::{
    lanes_plus::lanes_plus_rq::{
        lanes_plus_crt_to_rounding, lanes_plus_crt_to_rq, lanes_plus_rounding_mulq0_to_crt,
        lanes_plus_rq_crt_inner_product_nomodq_ntt, lanes_plus_rq_crt_inner_product_ntt,
        lanes_plus_rq_crt_mul_ntt, lanes_plus_rq_crt_sub_assign, lanes_plus_rq_to_crt, rp_intt,
        rp_ntt,
    },
    rounding::{r_gen, r_ver},
};

pub use crate::{
    lanes::lanes::{
        LanesProof, LanesPublicCommitment, LanesPublicParams, LanesRqhat, LanesRqhat16,
    },
    lanes_plus::{
        lanes_plus::{
            LanesPlusProof, LanesPlusPublicCommitment, LanesPlusPublicParams, LanesPlusRho,
        },
        lanes_plus_rq::{LanesPlusRq, LanesPlusRqCrt},
    },
    prg::aes256ctr::Aes256Ctr,
    rounding::{RoundingProof, RoundingPublicParams, RoundingUlp},
};

#[doc(hidden)]
pub use crate::compat::{
    LANES_COM_PUB, LANES_PLUS_COM_PUB, LANES_PLUS_PP, LANES_PLUS_PROOF, LANES_PLUS_RHO,
    LANES_PLUS_Rq, LANES_PLUS_Rq_CRT, LANES_PP, LANES_PROOF, LANES_Rqhat, LANES_Rqhat_16, LAV_PK,
    LAV_PP, LAV_SK, LAV_VRF, R_PP, R_PROOF, R_ULP, aes256ctr_ctx, int16_t, int32_t, int64_t,
    size_t, uint16_t, uint64_t,
};

const LAV_N: usize = 48;
const LAV_K: u32 = 26;
const RHO_LEN: usize = 2 * LAV_N * 32;

#[derive(Copy, Clone)]
#[repr(C)]
#[expect(non_snake_case, reason = "A_crt names the public matrix A in CRT form")]
pub struct LavPublicParams {
    pub pp_prime: RoundingPublicParams,
    pub A_crt: [[LanesPlusRqCrt; LAV_L]; LAV_N],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LavSecretKey {
    pub s: [LanesPlusRq; LAV_L],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LavPublicKey {
    pub t: [LanesPlusRq; LAV_N],
}
/// A LaV output and its proof. The proof owns its coefficient buffers.
#[derive(Clone, Default)]
pub struct LavOutput {
    pub v: LanesPlusRq,
    pub sigma: RoundingProof,
}

/// Generates the LaV public parameters.
pub fn lav_paramgen(pp: &mut LavPublicParams, ctx: &mut Aes256Ctr) {
    r_gen(&mut pp.pp_prime, ctx);
    for row in &mut pp.A_crt {
        lav_sampler_rq_crt_1d(row, ctx);
    }
}

/// Generates a LaV key pair using the supplied public parameters.
pub fn lav_keygen(
    pk: &mut LavPublicKey,
    sk: &mut LavSecretKey,
    pp: &LavPublicParams,
    ctx: &mut Aes256Ctr,
) {
    lav_sampler_ternary_1d(&mut sk.s, ctx);
    let mut s_ntt = [LanesPlusRqCrt::default(); LAV_L];
    to_crt_ntt(&mut s_ntt, &sk.s);
    for (dst, row) in pk.t.iter_mut().zip(&pp.A_crt) {
        let mut product = LanesPlusRqCrt::default();
        lanes_plus_rq_crt_inner_product_ntt(&mut product, row, &s_ntt);
        rp_intt(&mut product.poly_p);
        lanes_plus_crt_to_rounding(dst, &product);
    }
}

fn to_crt_ntt(out: &mut [LanesPlusRqCrt; LAV_L], input: &[LanesPlusRq; LAV_L]) {
    for (dst, src) in out.iter_mut().zip(input) {
        lanes_plus_rq_to_crt(dst, src);
        rp_ntt(&mut dst.poly_p);
    }
}

fn public_key_ntt(out: &mut [LanesPlusRqCrt; LAV_N], pk: &LavPublicKey) {
    for (dst, src) in out.iter_mut().zip(&pk.t) {
        lanes_plus_rounding_mulq0_to_crt(dst, src);
        rp_ntt(&mut dst.poly_p);
    }
}

// Return (high, low) as in the reference power2round.
fn power2round(a: i64) -> (i64, i64) {
    let high = (a + (1 << (LAV_K - 1)) - 1) >> LAV_K;
    (high, a - (high << LAV_K))
}

fn write_high_bits(out: &mut [u8], w: &LanesPlusRq) {
    for (bytes, &coeff) in out.chunks_exact_mut(2).zip(&w.poly) {
        let (high, _) = power2round(coeff);
        bytes.copy_from_slice(&(high as u16).to_le_bytes());
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn eval_callback(out: &mut [u8], a: &[[LanesPlusRqCrt; LAV_L]; LAV_N], y: &[LanesPlusRqCrt]) {
    let mut y_ntt = [LanesPlusRqCrt::default(); LAV_L];
    y_ntt.copy_from_slice(y);
    for poly in &mut y_ntt {
        rp_ntt(&mut poly.poly_p);
    }

    for (bytes, row) in out.chunks_exact_mut(2 * 32).zip(a) {
        let mut product = LanesPlusRqCrt::default();
        let mut w = LanesPlusRq::default();
        lanes_plus_rq_crt_inner_product_ntt(&mut product, row, &y_ntt);
        rp_intt(&mut product.poly_p);
        lanes_plus_crt_to_rq(&mut w, &product);
        write_high_bits(bytes, &w);
    }
}

fn compute_w2(
    w2: &mut [LanesPlusRq; LAV_N],
    a: &[[LanesPlusRqCrt; LAV_L]; LAV_N],
    z: &[LanesPlusRq; LAV_L],
    c: &LanesPlusRq,
    q0t_ntt: &[LanesPlusRqCrt; LAV_N],
) {
    let mut z_ntt = [LanesPlusRqCrt::default(); LAV_L];
    to_crt_ntt(&mut z_ntt, z);
    let mut c_ntt = LanesPlusRqCrt::default();
    lanes_plus_rq_to_crt(&mut c_ntt, c);
    rp_ntt(&mut c_ntt.poly_p);

    for i in 0..LAV_N {
        let mut az = LanesPlusRqCrt::default();
        let mut ct = LanesPlusRqCrt::default();
        lanes_plus_rq_crt_inner_product_nomodq_ntt(&mut az, &a[i], &z_ntt);
        lanes_plus_rq_crt_mul_ntt(&mut ct, &c_ntt, &q0t_ntt[i]);
        lanes_plus_rq_crt_sub_assign(&mut az, &ct);
        rp_intt(&mut az.poly_p);
        lanes_plus_crt_to_rq(&mut w2[i], &az);
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2,fma,sse4.1")]
pub(super) fn lav_eval_avx2(
    out: &mut LavOutput,
    pp: &LavPublicParams,
    pk: &LavPublicKey,
    sk: &LavSecretKey,
    msg: &[u8],
    ctx: &mut Aes256Ctr,
) {
    let mut b = [LanesPlusRqCrt::default(); LAV_L];
    let mut s = [LanesPlusRqCrt::default(); LAV_L];
    lav_sampler_g_crt(&mut b, msg);
    let mut bs = LanesPlusRqCrt::default();
    for (dst, src) in s.iter_mut().zip(&sk.s) {
        lanes_plus_rq_to_crt(dst, src);
    }
    lanes_plus_rq_crt_inner_product_nomodq(&mut bs, &b, &s);
    lanes_plus_crt_to_rounding(&mut out.v, &bs);

    let ulp = RoundingUlp {
        B_crt: &b,
        v: &out.v,
    };
    let rho = LanesPlusRho {
        rho_len: RHO_LEN,
        callback: &|bytes, y| eval_callback(bytes, &pp.A_crt, y),
    };
    let mut q0t_ntt = [LanesPlusRqCrt::default(); LAV_N];
    public_key_ntt(&mut q0t_ntt, pk);
    let mut w2 = [LanesPlusRq::default(); LAV_N];
    loop {
        r_prove(&mut out.sigma, &pp.pp_prime, &ulp, &sk.s, ctx, Some(&rho));
        let z = out
            .sigma
            .pi
            .z
            .as_slice()
            .try_into()
            .expect("prover dimension");
        compute_w2(&mut w2, &pp.A_crt, z, &out.sigma.pi.c, &q0t_ntt);

        // Accumulate the norm check across every coefficient before branching.
        const BOUND: u64 = 33_523_200;
        let mut reject = 0u64;
        for poly in &w2 {
            for &coeff in &poly.poly {
                let (_, low) = power2round(coeff);
                let x = low as u64;
                reject |= BOUND.wrapping_sub(x) | x.wrapping_sub(BOUND.wrapping_neg());
            }
        }
        if reject >> 63 == 0 {
            return;
        }
    }
}

/// Verifies a LaV output and proof. Returns 1 on success and 0 on rejection.
pub fn lav_verify(pp: &LavPublicParams, pk: &LavPublicKey, msg: &[u8], proof: &LavOutput) -> i32 {
    let Ok(z) = proof.sigma.pi.z.as_slice().try_into() else {
        return 0;
    };
    let mut b = [LanesPlusRqCrt::default(); LAV_L];
    lav_sampler_g_crt(&mut b, msg);
    let mut q0t_ntt = [LanesPlusRqCrt::default(); LAV_N];
    public_key_ntt(&mut q0t_ntt, pk);
    let mut w2 = [LanesPlusRq::default(); LAV_N];
    compute_w2(&mut w2, &pp.A_crt, z, &proof.sigma.pi.c, &q0t_ntt);

    let ulp = RoundingUlp {
        B_crt: &b,
        v: &proof.v,
    };
    let rho = LanesPlusRho {
        rho_len: RHO_LEN,
        callback: &|out, _| {
            for (bytes, poly) in out.chunks_exact_mut(2 * 32).zip(&w2) {
                write_high_bits(bytes, poly);
            }
        },
    };
    r_ver(&pp.pp_prime, &ulp, &proof.sigma, Some(&rho))
}
