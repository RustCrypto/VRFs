//! Experimental proof-size research. This profile changes the LANES proof system.
//! Its concrete parameters, transcript, and zero-knowledge properties have not
//! received independent analysis. Use disposable keys for experiments.
//!
//! See the [protocol notes] for the equations, parameter choices, and test vectors.
//!
//! The compact transcript replaces two interactive LANES challenges with
//! SHAKE256 digests. Only the final digest travels with the proof. Starting
//! with its sparse challenge, the verifier reconstructs the high mask parts
//! and recomputes both rounds. The verifier compares the full digest because
//! expanding a seed to a challenge need not be one-to-one.
//!
//! [protocol notes]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/COMPACT.md

mod commitment;

pub(crate) use commitment::{
    COEFFICIENTS, Hints, MAX_HINTS, Opening, RESPONSE_BOUND, STEP, recover_mask, round_quotient,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) use commitment::{high_mask, make_hints, split_commitment};

use crate::{
    Lav128, ParameterSet,
    lanes::{
        plus::{absorb_hat, rq},
        rqhat, sampler,
    },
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
/// - **Power-of-two rounding.** For each coefficient of the seven top rows,
///   write `t0 = 8192*T + t_low` with `-4096 < t_low <= 4096`. The prover
///   hashes the NTT of `8192*T` before deriving the outer challenge. Sending
///   `T` lets the verifier reproduce that hash input exactly. The six witness
///   commitments retain full precision.
/// - **Compressed openings.** The identity block in the commitment matrix lets
///   the prover send 15 of the 22 inner response polynomials. Sparse hints let
///   the verifier recover the high parts of the seven first-round masks.
///   The discarded `t_low` stays private. See the [worked example].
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
/// [protocol notes]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/COMPACT.md
/// [worked example]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/COMPACT.md#why-the-verifier-can-still-open-the-mask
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

/// Each v1 hash begins with its zero-terminated domain and a 32-byte seed
/// or preceding digest. The remaining fields have fixed lengths, except
/// for the message at the very end of the public statement.
pub(crate) fn hash(label: &[u8], initial: &[u8; 32]) -> Shake256 {
    let mut h = Shake256::default();
    h.update(b"RustCrypto/LaV/Lav128Compact/v1/");
    h.update(label);
    h.update(&[0]);
    h.update(initial);
    h
}

fn finish(h: Shake256) -> [u8; 32] {
    let mut out = [0; 32];
    h.finalize_xof_into(&mut out);
    out
}

// The v1 statement digests encode outer coefficients as signed 64-bit
// words, including the key and output normally serialized as u32.
fn absorb_outer(h: &mut Shake256, poly: &rq::Poly) {
    let mut row = [0; 32 * 8];
    for (bytes, x) in row.chunks_exact_mut(8).zip(&poly.poly) {
        bytes.copy_from_slice(&x.to_le_bytes());
    }
    h.update(&row);
}

/// Bind the entire public claim before deriving the prover's coins or
/// hashing the outer commitment.
pub(crate) fn statement(
    setup: &[u8; 32],
    key: &[rq::Poly],
    value: &rq::Poly,
    msg: &[u8],
) -> [u8; 32] {
    let mut h = hash(b"statement", setup);
    for p in key.iter().chain([value]) {
        absorb_outer(&mut h, p);
    }
    h.update(msg);
    finish(h)
}

/// Derive the private AES key from fresh randomness and the claim digest.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn coins(seed: &[u8; 32], statement: &[u8; 32]) -> [u8; 32] {
    let mut h = hash(b"coins", seed);
    h.update(statement);
    finish(h)
}

/// Bind the full outer digest and both responses before entering LANES.
pub(crate) fn inner_statement(outer: &[u8; 32], z: &[rq::Poly], f: &rq::Poly) -> [u8; 32] {
    let mut h = hash(b"inner", outer);
    for p in z.iter().chain([f]) {
        absorb_outer(&mut h, p);
    }
    finish(h)
}

/// The first verifier move of ENS20, Fig. 3. The four polynomial weights
/// combine the ternary constraints, and the 64 scalars combine the linear
/// equations. The second round binds both challenges through their seed.
pub(crate) struct FirstRound {
    pub(crate) seed: [u8; 32],
    pub(crate) alpha: [rqhat::Poly; 4],
    pub(crate) gamma: [i64; 64],
}

/// Reproduce both first-round challenges from the same public data.
pub(crate) fn first_round(
    base: &[u8; 32],
    t_n0: &rqhat::Poly,
    high: &[rqhat::Poly; 7],
) -> FirstRound {
    // Both fields use 32-bit words. Bind the first auxiliary commitment in
    // NTT form, then the seven reconstructed high masks in coefficient order.
    let mut h = hash(b"round1", base);
    absorb_hat(&mut h, t_n0);
    for p in high {
        absorb_hat(&mut h, p);
    }
    let seed = finish(h);

    // Distinct AES nonces give the polynomial and scalar challenges
    // separate streams even when rejection sampling consumes extra words.
    let mut alpha = [rqhat::Poly::default(); 4];
    let mut gamma = [0; 64];
    sampler::polys(&mut alpha, &mut Aes256Ctr::new(&seed, 0));
    sampler::coefficients(&mut gamma, &mut Aes256Ctr::new(&seed, 1));
    FirstRound { seed, alpha, gamma }
}

/// Bind the remaining commitments and the two openings reconstructed
/// by the verifier. The result is the 32-byte seed in the proof header.
pub(crate) fn last_round(
    first: &[u8; 32],
    t_n: &[rqhat::Poly; 3],
    h: &rqhat::Poly,
    v: &rqhat::Poly,
    v_prime: &rqhat::Poly,
) -> [u8; 32] {
    let mut state = hash(b"round2", first);
    for p in [&t_n[1], &t_n[2], h, v, v_prime] {
        absorb_hat(&mut state, p);
    }
    finish(state)
}

/// Nonce 2 expands the final digest into the sparse LANES challenge.
pub(crate) fn challenge(seed: &[u8; 32]) -> rqhat::Poly16 {
    sampler::challenge(&mut Aes256Ctr::new(seed, 2))
}
