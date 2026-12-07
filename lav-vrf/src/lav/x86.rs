use super::lav::lav_eval;
use crate::{Generate, Output, ParameterSet, Proof, ProvingKey, UnsupportedCpu};
use crypto_common::rand_core::CryptoRng;

cpufeatures::new!(eval_features, "avx2", "fma", "sse4.1");

pub(super) fn prove_with_rng<P: ParameterSet, R: CryptoRng + ?Sized>(
    key: &ProvingKey<P>,
    rng: &mut R,
    msg: &[u8],
) -> Result<(Output<P>, Proof<P>), UnsupportedCpu> {
    if !eval_features::get() {
        return Err(UnsupportedCpu);
    }

    let seed = <[u8; 32]>::generate_from_rng(rng);
    #[expect(unsafe_code)]
    // SAFETY: the check above covers every target feature of `lav_eval`.
    Ok(unsafe { lav_eval(key, msg, &seed) })
}
