use super::eval;
use crate::{Generate, Output, ParameterSet, Proof, ProvingKey, UnsupportedCpu};
use crypto_common::rand_core::CryptoRng;
use module_lattice::gaussian::Sampler as GaussianSampler;

// The shared sampler checks that this target supplies the hardware
// floating-point operations needed to reproduce the reference draws.
pub(super) fn prove_with_rng<P: ParameterSet, R: CryptoRng + ?Sized>(
    key: &ProvingKey<P>,
    rng: &mut R,
    msg: &[u8],
) -> Result<(Output<P>, Proof<P>), UnsupportedCpu> {
    let gaussian = GaussianSampler::new().ok_or(UnsupportedCpu)?;
    let seed = <[u8; 32]>::generate_from_rng(rng);
    Ok(eval(key, msg, &seed, &gaussian))
}
