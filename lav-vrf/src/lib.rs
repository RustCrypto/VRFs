//! LaV: Lattice VRF.
//!
//! A [`ProvingKey`] evaluates a message to a deterministic [`Output`] and a
//! randomized [`Proof`]. The corresponding [`VerifyingKey`] checks both.
//!
//! In [Algorithm 4 of LaV], the public setup supplies a matrix `A` and
//! each message determines a vector `b`. With ternary secret vector `s`,
//! the key is `t = round(A*s)` and the output is `v = round(<b, s>)`.
//! Here `round` takes the integer quotient of each canonical coefficient
//! by 61. The output is one polynomial, regardless of message length.
//!
//! The prover uses fresh randomness to mask `s` in both products. LANES+
//! links the two equations, and LANES checks that the discarded remainder
//! in the output equation has a valid ternary decomposition.
//!
//! The reference and losslessly packed profiles accept prover-supplied inner
//! LANES challenges. See the [security status] before using proofs
//! from untrusted provers.
//!
//! [Algorithm 4 of LaV]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=30
//! [security status]: https://github.com/RustCrypto/VRFs/tree/master/lav-vrf#status
//!
//! # Example
//!
//! Enable the `getrandom` feature to generate keys and proofs with the system RNG.
//!
#![cfg_attr(feature = "getrandom", doc = "```")]
#![cfg_attr(not(feature = "getrandom"), doc = "```ignore")]
//! use lav_vrf::{Generate, Lav128, ProvingKey};
//!
//! let key = ProvingKey::<Lav128>::generate();
//! let (output, proof) = key.prove(b"message")?;
//! key.verifying_key().verify(b"message", &output, &proof)?;
//! # Ok::<(), Box<dyn core::error::Error>>(())
//! ```

#![cfg_attr(lav_checkct, no_std)]
#![cfg_attr(
    all(
        lav_checkct,
        any(
            target_arch = "aarch64",
            all(test, any(target_arch = "x86", target_arch = "x86_64"))
        )
    ),
    feature(core_float_math)
)]

extern crate alloc;

pub mod errors;

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
mod gaussian;
mod lanes;
mod lav;
mod prg;
mod rounding;

#[cfg(feature = "hazmat")]
pub mod hazmat;

pub use crypto_common::{Generate, rand_core};
pub use errors::*;
pub use lav::{
    Output, Proof, ProvingKey, VerifyingKey,
    params::{Lav128, ParameterSet, PublicParams},
};

#[cfg(feature = "experimental-packed")]
pub use lav::params::Lav128Packed;

#[cfg(lav_checkct)]
#[doc(hidden)]
pub mod checkct;
