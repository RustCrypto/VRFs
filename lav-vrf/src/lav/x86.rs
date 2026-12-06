use super::lav::lav_eval_avx2;
use crate::{
    Generate, Output, ParameterSet, Proof, ProvingKey, UnsupportedCpu, prg::aes256ctr::Aes256Ctr,
};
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

    let mut ctx = Aes256Ctr::new(&<[u8; 32]>::generate_from_rng(rng), 0);
    #[expect(unsafe_code)]
    // SAFETY: the check above covers every target feature of `lav_eval_avx2`.
    Ok(unsafe { lav_eval_avx2(key, msg, &mut ctx) })
}
