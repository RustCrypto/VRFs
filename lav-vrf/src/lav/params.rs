//! Setup and proof profiles for Algorithm 4 of Esgin et al., ePrint 2022/141.

use super::sampler;
use crate::{
    Generate, ProvingKey,
    lanes::{self, plus::rq},
    prg::Aes256Ctr,
    rounding,
};
use alloc::{boxed::Box, sync::Arc};
use core::borrow::Borrow;
use crypto_common::{
    array::{Array, ArraySize},
    rand_core::{CryptoRng, TryCryptoRng},
    typenum::{U40, U48},
};

pub(super) mod sealed {
    use super::*;

    pub trait Sealed {
        type Repr: Clone + From<rounding::Proof>;
        #[cfg(feature = "hazmat")]
        const COMPACT: bool = false;

        fn expand<'a>(
            proof: &'a Self::Repr,
            params: &lanes::PublicParams,
        ) -> impl Borrow<rounding::Proof> + 'a;
    }
}

/// Compile-time parameters of a supported LaV instantiation.
pub trait ParameterSet: sealed::Sealed + Copy {
    /// Number of secret-key polynomials (ℓ).
    type L: ArraySize;
    /// Number of public-key polynomials (n).
    type N: ArraySize;
    /// Number of low bits dropped from the public-key relation in the proof.
    const K: u32;
    /// Largest accepted absolute low part of a reconstructed coefficient.
    const REJECTION_BOUND: u64;
}

/// LaV parameter set from the C reference implementation (`λ = 128` in the paper).
///
/// Esgin et al. give the rationale in [§6.5 of ePrint 2022/141] (September 2023
/// revision). The C implementation fixes [the ranks and rounding shift], [the
/// rejection bound], [the LANES+ ring], and [the LANES parameters]. The
/// [canonical C vectors] use this set with two different public setup seeds.
///
/// [§6.5 of ePrint 2022/141]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=32
/// [the ranks and rounding shift]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lav/lav.h#L7-25
/// [the rejection bound]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lav/lav.c#L103
/// [the LANES+ ring]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes_plus/lanes_plus_rq.h#L7-11
/// [the LANES parameters]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes/lanes_rqhat.h#L11-28
/// [canonical C vectors]: https://github.com/tarcieri/lav/commit/64574f85c576679eb3216ca71079829b0ede2b11
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lav128;

impl sealed::Sealed for Lav128 {
    type Repr = rounding::Proof;

    fn expand<'a>(
        proof: &'a rounding::Proof,
        _: &lanes::PublicParams,
    ) -> impl Borrow<rounding::Proof> + 'a {
        proof
    }
}
impl ParameterSet for Lav128 {
    type L = U40;
    type N = U48;
    const K: u32 = 26;

    // Algorithm 4, line 20 reserves w*gamma*q0 below half a bin.
    // The challenge has w = 32 coefficients, each at most gamma = 16
    // in magnitude, and rounding discards a residue modulo q0 = 61.
    const REJECTION_BOUND: u64 = (1 << (Self::K - 1)) - 32 * 16 * lanes::plus::Q0;
}

/// The [`Lav128`] parameters with RustCrypto's experimental lossless proof encoding.
///
/// Setup, key generation, VRF outputs, and proof generation use the reference
/// algorithm. Only the proof representation differs. See the [wire format and
/// vector provenance](https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/PACKED.md).
///
/// This example uses the `getrandom` feature.
///
#[cfg_attr(feature = "getrandom", doc = "```")]
#[cfg_attr(not(feature = "getrandom"), doc = "```ignore")]
/// use lav_vrf::{Generate, Lav128Packed, Proof, ProvingKey};
///
/// let key = ProvingKey::<Lav128Packed>::generate();
/// let result = key.prove(b"message");
/// # if let Err(lav_vrf::UnsupportedCpu) = result { return Ok(()); }
///
/// let (output, proof) = result?;
/// let received = Proof::<Lav128Packed>::from_bytes(proof.as_bytes())?;
/// key.verifying_key().verify(b"message", &output, &received)?;
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[cfg(feature = "experimental-packed")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lav128Packed;

#[cfg(feature = "experimental-packed")]
impl ParameterSet for Lav128Packed {
    type L = <Lav128 as ParameterSet>::L;
    type N = <Lav128 as ParameterSet>::N;
    const K: u32 = Lav128::K;
    const REJECTION_BOUND: u64 = Lav128::REJECTION_BOUND;
}

/// Public setup for a parameter set. Clones share the expanded matrices.
#[derive(Clone)]
pub struct PublicParams<P: ParameterSet = Lav128>(pub(super) Arc<Expanded<P>>);

pub(super) struct Expanded<P: ParameterSet> {
    seed: [u8; 32],
    pub(super) lanes: lanes::PublicParams,
    pub(super) a: Array<Box<Array<rq::Crt, P::L>>, P::N>,
}

impl<P: ParameterSet> PublicParams<P> {
    /// Reproduce the public setup from a uniformly sampled public seed.
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let mut ctx = Aes256Ctr::new(seed, 0);

        // Expanding the inner matrices first fixes the AES stream position
        // at which the reference starts drawing A. Sample A one row at a time
        // so the entire n x l matrix never has to fit on the stack.
        let lanes = lanes::PublicParams::generate(&mut ctx);
        let a = Array::from_fn(|_| {
            let mut row = Array::default();
            sampler::crt(&mut row, &mut ctx);
            Box::new(row)
        });
        Self(Arc::new(Expanded {
            seed: *seed,
            lanes,
            a,
        }))
    }

    /// Return the public seed from which these parameters can be reproduced.
    pub fn seed(&self) -> &[u8; 32] {
        &self.0.seed
    }

    /// Generate a new proving key that shares this setup.
    pub fn generate_key_from_rng<R: CryptoRng + ?Sized>(&self, rng: &mut R) -> ProvingKey<P> {
        let Ok(key) = self.try_generate_key_from_rng(rng);
        key
    }

    /// Generate a new proving key that shares this setup, propagating RNG errors.
    pub fn try_generate_key_from_rng<R: TryCryptoRng + ?Sized>(
        &self,
        rng: &mut R,
    ) -> Result<ProvingKey<P>, R::Error> {
        Ok(ProvingKey::from_seed(
            self,
            &<[u8; 32]>::try_generate_from_rng(rng)?,
        ))
    }
}

impl<P: ParameterSet> Generate for PublicParams<P> {
    fn try_generate_from_rng<R: TryCryptoRng + ?Sized>(rng: &mut R) -> Result<Self, R::Error> {
        Ok(Self::from_seed(&<[u8; 32]>::try_generate_from_rng(rng)?))
    }
}
