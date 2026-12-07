//! Experimental proof-size research. This profile changes the LANES proof system.
//! Its concrete parameters, transcript, and zero-knowledge properties have not
//! received independent analysis. Use disposable keys for experiments.
//!
//! See the [protocol notes] for the equations, parameter choices, and test vectors.
//!
//! [protocol notes]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/COMPACT.md

mod opening;

pub(crate) use opening::{
    COEFFICIENTS, Hints, MAX_HINTS, Opening, RESPONSE_BOUND, STEP, recover_mask,
};
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) use opening::{high_mask, make_hints, split_commitment};

use crate::{
    Lav128, ParameterSet,
    lanes::{
        lanes_rqhat::{LanesRqhat, LanesRqhat16},
        lanes_sampler::{lanes_sampler_c, lanes_sampler_rqhat, lanes_sampler_rqhat_1d},
    },
    lanes_plus::lanes_plus_rq::LanesPlusRq,
    prg::aes256ctr::Aes256Ctr,
};
use shake::{ExtendableOutput, Shake256, Update};

/// The reference LaV dimensions with RustCrypto's experimental compressed opening.
///
/// The `128` identifies the source parameter set. The security level of this
/// construction is unknown. The proof format can change between crate releases.
///
/// ```
/// use lav_vrf::{Generate, Proof, ProvingKey, hazmat::Lav128Compact, rand_core::CryptoRng};
///
/// fn experiment(rng: &mut impl CryptoRng) -> Result<(), Box<dyn std::error::Error>> {
///     let key = ProvingKey::<Lav128Compact>::generate_from_rng(rng);
///     let (value, proof) = key.prove_with_rng(rng, b"proposal")?;
///     let wire: &[u8] = proof.as_ref();
///     let received = Proof::<Lav128Compact>::try_from(wire)?;
///     key.verifying_key().verify(b"proposal", &value, &received)?;
///     Ok(())
/// }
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

fn outer_poly(h: &mut Shake256, poly: &LanesPlusRq) {
    for x in poly.poly {
        h.update(&x.to_le_bytes());
    }
}

fn inner_poly(h: &mut Shake256, poly: &LanesRqhat) {
    for x in poly.poly {
        h.update(&(x as u32).to_le_bytes());
    }
}

pub(crate) fn statement(
    setup: &[u8; 32],
    key: &[LanesPlusRq],
    value: &LanesPlusRq,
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

pub(crate) fn inner_statement(outer: &[u8; 32], z: &[LanesPlusRq], f: &LanesPlusRq) -> [u8; 32] {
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
    t_n0: &LanesRqhat,
    high: &[LanesRqhat; 7],
    alpha: &mut [LanesRqhat],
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
    lanes_sampler_rqhat_1d(alpha, &mut Aes256Ctr::new(&seed, 0));
    lanes_sampler_rqhat(gamma, &mut Aes256Ctr::new(&seed, 1));
    seed
}

pub(crate) fn last_round(
    first: &[u8; 32],
    t_n: &[LanesRqhat; 3],
    h: &LanesRqhat,
    v: &LanesRqhat,
    v_prime: &LanesRqhat,
) -> [u8; 32] {
    let mut state = hash(b"round2");
    state.update(first);
    for p in [&t_n[1], &t_n[2], h, v, v_prime] {
        inner_poly(&mut state, p);
    }
    finish(state)
}

pub(crate) fn challenge(seed: &[u8; 32]) -> LanesRqhat16 {
    let mut c = LanesRqhat16::default();
    lanes_sampler_c(&mut c, &mut Aes256Ctr::new(seed, 2));
    c
}
