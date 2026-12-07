pub mod lav;
pub mod lav_sampler;
pub mod params;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod x86;

#[cfg(target_arch = "aarch64")]
mod aarch64;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use x86::prove_with_rng;

#[cfg(target_arch = "aarch64")]
use aarch64::prove_with_rng;

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")))]
fn prove_with_rng<P: crate::ParameterSet, R: crypto_common::rand_core::CryptoRng + ?Sized>(
    _: &crate::ProvingKey<P>,
    _: &mut R,
    _: &[u8],
) -> Result<(crate::Output<P>, crate::Proof<P>), crate::UnsupportedCpu> {
    Err(crate::UnsupportedCpu)
}
