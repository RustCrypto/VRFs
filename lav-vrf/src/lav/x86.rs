use super::eval;
use crate::{Generate, Output, ParameterSet, Proof, ProvingKey, UnsupportedCpu};
use crypto_common::rand_core::CryptoRng;
use module_lattice::gaussian::Sampler as GaussianSampler;

pub(super) fn prove_with_rng<P: ParameterSet, R: CryptoRng + ?Sized>(
    key: &ProvingKey<P>,
    rng: &mut R,
    msg: &[u8],
) -> Result<(Output<P>, Proof<P>), UnsupportedCpu> {
    let gaussian = GaussianSampler::new().ok_or(UnsupportedCpu)?;

    let seed = <[u8; 32]>::generate_from_rng(rng);
    #[expect(unsafe_code)]
    // SAFETY: constructing the sampler checked AVX2, FMA, and SSE4.1,
    // covering every target feature of `eval` before consuming the seed.
    Ok(unsafe { eval(key, msg, &seed, &gaussian) })
}
