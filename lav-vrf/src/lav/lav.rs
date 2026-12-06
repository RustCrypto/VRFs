use super::LAV_L;
use super::lav_sampler::{lav_sampler_g_crt, lav_sampler_rq_crt_1d, lav_sampler_ternary_1d};
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use crate::{
    UnsupportedCpu, lanes_plus::lanes_plus_rq::lanes_plus_rq_crt_inner_product_nomodq,
    rounding::r_prove,
};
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
    lanes::lanes::{LANES_COM_PUB, LANES_PP, LANES_PROOF, LANES_Rqhat, LANES_Rqhat_16},
    lanes_plus::{
        lanes_plus::{LANES_PLUS_COM_PUB, LANES_PLUS_PP, LANES_PLUS_PROOF, LANES_PLUS_RHO},
        lanes_plus_rq::{LANES_PLUS_Rq, LANES_PLUS_Rq_CRT},
    },
    prg::aes256ctr::Aes256Ctr as aes256ctr_ctx,
    rounding::{R_PP, R_PROOF, R_ULP},
};

pub type size_t = usize;
pub type int16_t = i16;
pub type uint16_t = u16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint64_t = u64;
const LAV_N: usize = 48;
const LAV_K: u32 = 26;
const RHO_LEN: usize = 2 * LAV_N * 32;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct LAV_PP {
    pub pp_prime: R_PP,
    pub A_crt: [[LANES_PLUS_Rq_CRT; LAV_L]; LAV_N],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LAV_SK {
    pub s: [LANES_PLUS_Rq; LAV_L],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LAV_PK {
    pub t: [LANES_PLUS_Rq; LAV_N],
}
/// A LaV output and its proof. The proof owns its coefficient buffers.
#[derive(Clone, Default)]
pub struct LAV_VRF {
    pub v: LANES_PLUS_Rq,
    pub sigma: R_PROOF,
}

/// Generates the LaV public parameters.
pub fn lav_paramgen(pp: &mut LAV_PP, ctx: &mut aes256ctr_ctx) {
    r_gen(&mut pp.pp_prime, ctx);
    for row in &mut pp.A_crt {
        lav_sampler_rq_crt_1d(row, ctx);
    }
}

/// Generates a LaV key pair using the supplied public parameters.
pub fn lav_keygen(pk: &mut LAV_PK, sk: &mut LAV_SK, pp: &LAV_PP, ctx: &mut aes256ctr_ctx) {
    lav_sampler_ternary_1d(&mut sk.s, ctx);
    let mut s_ntt = [LANES_PLUS_Rq_CRT::default(); LAV_L];
    to_crt_ntt(&mut s_ntt, &sk.s);
    for (dst, row) in pk.t.iter_mut().zip(&pp.A_crt) {
        let mut product = LANES_PLUS_Rq_CRT::default();
        lanes_plus_rq_crt_inner_product_ntt(&mut product, row, &s_ntt);
        rp_intt(&mut product.poly_p);
        lanes_plus_crt_to_rounding(dst, &product);
    }
}

fn to_crt_ntt(out: &mut [LANES_PLUS_Rq_CRT; LAV_L], input: &[LANES_PLUS_Rq; LAV_L]) {
    for (dst, src) in out.iter_mut().zip(input) {
        lanes_plus_rq_to_crt(dst, src);
        rp_ntt(&mut dst.poly_p);
    }
}

fn public_key_ntt(out: &mut [LANES_PLUS_Rq_CRT; LAV_N], pk: &LAV_PK) {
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

fn write_high_bits(out: &mut [u8], w: &LANES_PLUS_Rq) {
    for (bytes, &coeff) in out.chunks_exact_mut(2).zip(&w.poly) {
        let (high, _) = power2round(coeff);
        bytes.copy_from_slice(&(high as u16).to_le_bytes());
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn eval_callback(out: &mut [u8], a: &[[LANES_PLUS_Rq_CRT; LAV_L]; LAV_N], y: &[LANES_PLUS_Rq_CRT]) {
    let mut y_ntt = [LANES_PLUS_Rq_CRT::default(); LAV_L];
    y_ntt.copy_from_slice(y);
    for poly in &mut y_ntt {
        rp_ntt(&mut poly.poly_p);
    }

    for (bytes, row) in out.chunks_exact_mut(2 * 32).zip(a) {
        let mut product = LANES_PLUS_Rq_CRT::default();
        let mut w = LANES_PLUS_Rq::default();
        lanes_plus_rq_crt_inner_product_ntt(&mut product, row, &y_ntt);
        rp_intt(&mut product.poly_p);
        lanes_plus_crt_to_rq(&mut w, &product);
        write_high_bits(bytes, &w);
    }
}

fn compute_w2(
    w2: &mut [LANES_PLUS_Rq; LAV_N],
    a: &[[LANES_PLUS_Rq_CRT; LAV_L]; LAV_N],
    z: &[LANES_PLUS_Rq; LAV_L],
    c: &LANES_PLUS_Rq,
    q0t_ntt: &[LANES_PLUS_Rq_CRT; LAV_N],
) {
    let mut z_ntt = [LANES_PLUS_Rq_CRT::default(); LAV_L];
    to_crt_ntt(&mut z_ntt, z);
    let mut c_ntt = LANES_PLUS_Rq_CRT::default();
    lanes_plus_rq_to_crt(&mut c_ntt, c);
    rp_ntt(&mut c_ntt.poly_p);

    for i in 0..LAV_N {
        let mut az = LANES_PLUS_Rq_CRT::default();
        let mut ct = LANES_PLUS_Rq_CRT::default();
        lanes_plus_rq_crt_inner_product_nomodq_ntt(&mut az, &a[i], &z_ntt);
        lanes_plus_rq_crt_mul_ntt(&mut ct, &c_ntt, &q0t_ntt[i]);
        lanes_plus_rq_crt_sub_assign(&mut az, &ct);
        rp_intt(&mut az.poly_p);
        lanes_plus_crt_to_rq(&mut w2[i], &az);
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
cpufeatures::new!(eval_features, "avx2", "fma", "sse4.1");

/// Evaluates the VRF, replacing the value and proof in `out`.
///
/// # Errors
///
/// Returns [`UnsupportedCpu`] if AVX2, FMA, or SSE4.1 is unavailable.
/// The check runs before modifying `out` or advancing `ctx`.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub fn lav_eval(
    out: &mut LAV_VRF,
    pp: &LAV_PP,
    pk: &LAV_PK,
    sk: &LAV_SK,
    msg: &[u8],
    ctx: &mut aes256ctr_ctx,
) -> Result<(), UnsupportedCpu> {
    if !eval_features::get() {
        return Err(UnsupportedCpu);
    }

    let mut b = [LANES_PLUS_Rq_CRT::default(); LAV_L];
    let mut s = [LANES_PLUS_Rq_CRT::default(); LAV_L];
    lav_sampler_g_crt(&mut b, msg);
    let mut bs = LANES_PLUS_Rq_CRT::default();
    for (dst, src) in s.iter_mut().zip(&sk.s) {
        lanes_plus_rq_to_crt(dst, src);
    }
    lanes_plus_rq_crt_inner_product_nomodq(&mut bs, &b, &s);
    lanes_plus_crt_to_rounding(&mut out.v, &bs);

    let ulp = R_ULP {
        B_crt: &b,
        v: &out.v,
    };
    let rho = LANES_PLUS_RHO {
        rho_len: RHO_LEN,
        callback: &|bytes, y| eval_callback(bytes, &pp.A_crt, y),
    };
    let mut q0t_ntt = [LANES_PLUS_Rq_CRT::default(); LAV_N];
    public_key_ntt(&mut q0t_ntt, pk);
    let mut w2 = [LANES_PLUS_Rq::default(); LAV_N];
    loop {
        // SAFETY: eval_features checked the Gaussian and rejection samplers' CPU requirements.
        unsafe { r_prove(&mut out.sigma, &pp.pp_prime, &ulp, &sk.s, ctx, Some(&rho)) };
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
            return Ok(());
        }
    }
}

/// Verifies a LaV output and proof. Returns 1 on success and 0 on rejection.
pub fn lav_verify(pp: &LAV_PP, pk: &LAV_PK, msg: &[u8], proof: &LAV_VRF) -> i32 {
    let Ok(z) = proof.sigma.pi.z.as_slice().try_into() else {
        return 0;
    };
    let mut b = [LANES_PLUS_Rq_CRT::default(); LAV_L];
    lav_sampler_g_crt(&mut b, msg);
    let mut q0t_ntt = [LANES_PLUS_Rq_CRT::default(); LAV_N];
    public_key_ntt(&mut q0t_ntt, pk);
    let mut w2 = [LANES_PLUS_Rq::default(); LAV_N];
    compute_w2(&mut w2, &pp.A_crt, z, &proof.sigma.pi.c, &q0t_ntt);

    let ulp = R_ULP {
        B_crt: &b,
        v: &proof.v,
    };
    let rho = LANES_PLUS_RHO {
        rho_len: RHO_LEN,
        callback: &|out, _| {
            for (bytes, poly) in out.chunks_exact_mut(2 * 32).zip(&w2) {
                write_high_bits(bytes, poly);
            }
        },
    };
    r_ver(&pp.pp_prime, &ulp, &proof.sigma, Some(&rho))
}
