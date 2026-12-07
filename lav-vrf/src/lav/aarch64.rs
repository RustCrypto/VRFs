use super::lav::lav_eval;
use crate::{
    Generate, Output, ParameterSet, Proof, ProvingKey, UnsupportedCpu, prg::aes256ctr::Aes256Ctr,
};
use crypto_common::rand_core::CryptoRng;

// AArch64 always has the hardware fused multiply-add that the portable
// Gaussian sampler requires, so no runtime detection is needed.
pub(super) fn prove_with_rng<P: ParameterSet, R: CryptoRng + ?Sized>(
    key: &ProvingKey<P>,
    rng: &mut R,
    msg: &[u8],
) -> Result<(Output<P>, Proof<P>), UnsupportedCpu> {
    let mut ctx = Aes256Ctr::new(&<[u8; 32]>::generate_from_rng(rng), 0);
    Ok(lav_eval(key, msg, &mut ctx))
}
