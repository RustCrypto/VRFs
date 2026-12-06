use super::lav::{LavOutput, LavPublicKey, LavPublicParams, LavSecretKey, lav_eval_avx2};
use crate::{UnsupportedCpu, prg::aes256ctr::Aes256Ctr};

cpufeatures::new!(eval_features, "avx2", "fma", "sse4.1");

/// Evaluates the VRF, replacing the value and proof in `out`.
///
/// # Errors
///
/// Returns [`UnsupportedCpu`] if AVX2, FMA, or SSE4.1 is unavailable.
/// The check runs before modifying `out` or advancing `ctx`.
pub fn lav_eval(
    out: &mut LavOutput,
    pp: &LavPublicParams,
    pk: &LavPublicKey,
    sk: &LavSecretKey,
    msg: &[u8],
    ctx: &mut Aes256Ctr,
) -> Result<(), UnsupportedCpu> {
    if !eval_features::get() {
        return Err(UnsupportedCpu);
    }

    #[expect(unsafe_code)]
    // SAFETY: the check above covers every target feature of `lav_eval_avx2`.
    unsafe {
        lav_eval_avx2(out, pp, pk, sk, msg, ctx);
    }
    Ok(())
}
