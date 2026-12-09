//! Experimental proof-size research. This profile changes the LANES proof system.
//! Its concrete parameters, transcript, and zero-knowledge properties have not
//! received independent analysis. Use disposable keys for experiments.
//!
//! See the [protocol notes] for the equations, parameter choices, and test vectors.
//!
//! [protocol notes]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/COMPACT.md

mod commitment;

pub(crate) use commitment::{
    COEFFICIENTS, Hints, MAX_HINTS, Opening, RESPONSE_BOUND, STEP, recover_mask,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) use commitment::{high_mask, make_hints, split_commitment};

use crate::{
    Lav128, ParameterSet,
    lanes::{plus::rq, rqhat, sampler},
    prg::Aes256Ctr,
};
use shake::{ExtendableOutput, Shake256, Update};

/// A highly experimental variant of [`Lav128Packed`](crate::Lav128Packed) with proofs of about 11.4 kB.
///
/// On the three C reference test inputs, the Rust prover produces proofs of
/// 11,423–11,447 bytes, about 31% smaller than the 16,676–16,693 bytes for
/// `Lav128Packed`. Both profiles use the same setup, key derivation, and VRF
/// output function. The `hazmat` feature enables the compact proof protocol.
/// Generating a compact proof requires the proving key and fresh randomness.
///
/// **Security is unknown. Use disposable keys only.** The `128` identifies the
/// source LaV parameter set. At these compression parameters the norm bound in
/// the published binding argument exceeds the ring modulus. Zero knowledge with
/// the reference sampler is also an open question. The wire format may change
/// between releases.
///
/// # How the proof gets smaller
///
/// - **Fiat–Shamir challenges.** The proof carries one 32-byte final transcript
///   digest. The verifier re-derives the challenges for both inner LANES rounds
///   and reconstructs the two inner polynomials `v` and `v′` from the verification
///   equations.
/// - **Power-of-two rounding.** Before computing the outer challenge, the prover
///   rounds the coefficients of the seven top commitment polynomials. The encoding
///   drops 13 low bits per coefficient.
/// - **Compressed openings.** The identity block in the commitment matrix lets
///   the prover send 15 of the 22 inner response polynomials. Sparse hints let
///   the verifier recover the high parts of the seven first-round masks.
///
/// # Papers
///
/// - Esgin, Nguyen, and Seiler. *Practical Exact Proofs from Lattices: New
///   Techniques to Exploit Fully-Splitting Rings*. Figure 3 and §4.2 describe
///   the inner protocol and its Fiat–Shamir proof encoding. [ePrint 2020/518][ens20]
/// - Esgin, Steinfeld, Liu, and Ruj. *Efficient Hybrid Exact/Relaxed Lattice
///   Proofs and Applications to Rounding and VRFs*. Equation (12) estimates
///   proof size from the response entropy. Section 6.5 assumes `D = 13` and
///   estimates 10.27 KB for LaV. [ePrint 2022/141][lav-paper]
/// - Lyubashevsky, Nguyen, and Seiler. *Shorter Lattice-Based Zero-Knowledge
///   Proofs via One-Time Commitments*. Appendix B describes the compressed
///   opening and hints in Figures 5–6 and the parameter bounds in §B.4.
///   [ePrint 2020/1448][lns21]
///
/// See RustCrypto's [protocol notes] for the concrete transcript, hint bounds,
/// wire format, and test vectors.
///
/// [ens20]: https://eprint.iacr.org/2020/518.pdf#page=19
/// [lav-paper]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=34
/// [lns21]: https://eprint.iacr.org/2020/1448.pdf#page=24
/// [protocol notes]: https://github.com/RustCrypto/VRFs/blob/b0cba0eb593ee1327ea25b9d00509c862bee9e43/lav-vrf/COMPACT.md
///
/// # Example
///
/// This example uses the `getrandom` feature.
///
#[cfg_attr(feature = "getrandom", doc = "```")]
#[cfg_attr(not(feature = "getrandom"), doc = "```ignore")]
/// use lav_vrf::{Generate, Proof, ProvingKey, hazmat::Lav128Compact};
///
/// let key = ProvingKey::<Lav128Compact>::generate();
/// let result = key.prove(b"proposal");
/// # if let Err(lav_vrf::UnsupportedCpu) = result { return Ok(()); }
///
/// let (value, proof) = result?;
/// let wire: &[u8] = proof.as_ref();
/// let received = Proof::<Lav128Compact>::try_from(wire)?;
/// key.verifying_key().verify(b"proposal", &value, &received)?;
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lav128Compact;

impl ParameterSet for Lav128Compact {
    type L = <Lav128 as ParameterSet>::L;
    type N = <Lav128 as ParameterSet>::N;
    const K: u32 = Lav128::K;
    const REJECTION_BOUND: u64 = Lav128::REJECTION_BOUND;
}

pub(crate) const OUTER_DOMAIN: &[u8] = b"RustCrypto/LaV/Lav128Compact/v1/outer\0";
const DOMAIN: &[u8] = b"RustCrypto/LaV/Lav128Compact/v1/";
fn hash(label: &[u8]) -> Shake256 {
    let mut h = Shake256::default();
    h.update(DOMAIN);
    h.update(label);
    h.update(&[0]);
    h
}

fn finish(h: Shake256) -> [u8; 32] {
    let mut out = [0; 32];
    h.finalize_xof_into(&mut out);
    out
}

fn outer_poly(h: &mut Shake256, poly: &rq::Poly) {
    for x in poly.poly {
        h.update(&x.to_le_bytes());
    }
}

fn inner_poly(h: &mut Shake256, poly: &rqhat::Poly) {
    for x in poly.poly {
        h.update(&(x as u32).to_le_bytes());
    }
}

pub(crate) fn statement(
    setup: &[u8; 32],
    key: &[rq::Poly],
    value: &rq::Poly,
    msg: &[u8],
) -> [u8; 32] {
    let mut h = hash(b"statement");
    h.update(setup);
    for p in key {
        outer_poly(&mut h, p);
    }
    outer_poly(&mut h, value);
    h.update(msg);
    finish(h)
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn coins(seed: &[u8; 32], statement: &[u8; 32]) -> [u8; 32] {
    let mut h = hash(b"coins");
    h.update(seed);
    h.update(statement);
    finish(h)
}

pub(crate) fn inner_statement(outer: &[u8; 32], z: &[rq::Poly], f: &rq::Poly) -> [u8; 32] {
    let mut h = hash(b"inner");
    h.update(outer);
    for p in z {
        outer_poly(&mut h, p);
    }
    outer_poly(&mut h, f);
    finish(h)
}

pub(crate) fn first_round(
    base: &[u8; 32],
    t_n0: &rqhat::Poly,
    high: &[rqhat::Poly; 7],
    alpha: &mut [rqhat::Poly],
    gamma: &mut [i64],
) -> [u8; 32] {
    let mut h = hash(b"round1");
    h.update(base);
    inner_poly(&mut h, t_n0);
    for p in high {
        inner_poly(&mut h, p);
    }
    let seed = finish(h);
    // ENS20 Fig. 3 samples both verifier challenges in the same move.
    sampler::rqhat_1d(alpha, &mut Aes256Ctr::new(&seed, 0));
    sampler::rqhat(gamma, &mut Aes256Ctr::new(&seed, 1));
    seed
}

pub(crate) fn last_round(
    first: &[u8; 32],
    t_n: &[rqhat::Poly; 3],
    h: &rqhat::Poly,
    v: &rqhat::Poly,
    v_prime: &rqhat::Poly,
) -> [u8; 32] {
    let mut state = hash(b"round2");
    state.update(first);
    for p in [&t_n[1], &t_n[2], h, v, v_prime] {
        inner_poly(&mut state, p);
    }
    finish(state)
}

pub(crate) fn challenge(seed: &[u8; 32]) -> rqhat::Poly16 {
    let mut c = rqhat::Poly16::default();
    sampler::c(&mut c, &mut Aes256Ctr::new(seed, 2));
    c
}
