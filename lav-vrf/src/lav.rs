//! LaV key generation, evaluation, and verification ([Algorithm 4]).
//!
//! Let A be the public matrix and b = G(msg) the message vector. Both
//! products `A*s` and `<b, s>` use the same ternary secret s. Dividing their
//! canonical coefficients by 61 and discarding the remainders gives the
//! verifying key t and the output v. The proof ties the two products
//! together by using the same mask y in both challenge inputs.
//!
//! [Algorithm 4]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=30

#[cfg(target_arch = "aarch64")]
mod aarch64;
mod bytes;
#[cfg(feature = "experimental-packed")]
mod encoding;
#[cfg(test)]
mod kats;
pub(crate) mod params;
pub(crate) mod sampler;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod x86;

use crate::{
    Generate, InvalidProof, UnsupportedCpu,
    lanes::plus::{self, rq},
    prg::Aes256Ctr,
};
use core::{borrow::Borrow, marker::PhantomData};
use crypto_common::{
    array::Array,
    rand_core::{CryptoRng, TryCryptoRng},
};

use params::{Expanded, Lav128, ParameterSet, PublicParams};
use shake::{Shake256, Update};

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
use module_lattice::gaussian::Sampler as GaussianSampler;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use x86::prove_with_rng;

#[cfg(target_arch = "aarch64")]
use aarch64::prove_with_rng;

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")))]
fn prove_with_rng<P: ParameterSet, R: CryptoRng + ?Sized>(
    _: &ProvingKey<P>,
    _: &mut R,
    _: &[u8],
) -> Result<(Output<P>, Proof<P>), UnsupportedCpu> {
    Err(UnsupportedCpu)
}

/// A LaV proving key and its corresponding verifying key.
pub struct ProvingKey<P: ParameterSet = Lav128> {
    s: Array<rq::Poly, P::L>,
    verifying_key: VerifyingKey<P>,
}

impl<P: ParameterSet> ProvingKey<P> {
    /// Derive a proving key from a secret, uniformly random 32-byte seed under `params`.
    pub fn from_seed(params: &PublicParams<P>, seed: &[u8; 32]) -> Self {
        let mut key = Self {
            s: Array::default(),
            verifying_key: VerifyingKey {
                params: params.clone(),
                t: Array::default(),
            },
        };

        // The secret has independent coefficients in {-1, 0, 1}. A was
        // sampled in transform order for the large prime, so transform
        // s once and reuse it for every row of A.
        sampler::ternary(&mut key.s, &mut Aes256Ctr::new(seed, 0));
        let s_ntt = Array::<_, P::L>::from_fn(|i| transform(rq::to_crt(&key.s[i])));

        // Return each product to coefficient order before rounding.
        // Each public coefficient is floor((A*s mod q) / 61).
        for (t, row) in key.verifying_key.t.iter_mut().zip(&params.0.a) {
            let product = rq::crt_dot_ntt(row, &s_ntt);
            *t = rq::crt_round(&inverse(product));
        }
        key
    }

    /// Borrow the verifying key corresponding to this proving key.
    pub fn verifying_key(&self) -> &VerifyingKey<P> {
        &self.verifying_key
    }

    /// Evaluate the VRF on `msg` using the system RNG for proof randomness.
    ///
    /// # Errors
    /// Returns [`UnsupportedCpu`] if the CPU lacks the features required by
    /// [`Self::prove_with_rng`].
    ///
    /// # Panics
    /// Panics if the system RNG fails.
    #[cfg(feature = "getrandom")]
    pub fn prove(&self, msg: &[u8]) -> Result<(Output<P>, Proof<P>), UnsupportedCpu> {
        use crypto_common::getrandom::{SysRng, rand_core::UnwrapErr};

        self.prove_with_rng(&mut UnwrapErr(SysRng), msg)
    }

    /// Evaluate the VRF on `msg`, using fresh randomness for the proof.
    ///
    /// # Errors
    /// Returns [`UnsupportedCpu`] before reading from `rng` unless this is
    /// an AArch64 target with NEON enabled or an x86 CPU with AVX2, FMA,
    /// and SSE4.1.
    pub fn prove_with_rng<R: CryptoRng + ?Sized>(
        &self,
        rng: &mut R,
        msg: &[u8],
    ) -> Result<(Output<P>, Proof<P>), UnsupportedCpu> {
        prove_with_rng(self, rng, msg)
    }
}

impl<P: ParameterSet> Generate for ProvingKey<P> {
    /// Generate a fresh public setup and an independent secret key seed.
    fn try_generate_from_rng<R: TryCryptoRng + ?Sized>(rng: &mut R) -> Result<Self, R::Error> {
        PublicParams::try_generate_from_rng(rng)?.try_generate_key_from_rng(rng)
    }
}

/// A LaV verifying key, including its public parameters.
#[derive(Clone)]
pub struct VerifyingKey<P: ParameterSet = Lav128> {
    params: PublicParams<P>,
    t: Array<rq::Poly, P::N>,
}

impl<P: ParameterSet> PartialEq for VerifyingKey<P> {
    fn eq(&self, other: &Self) -> bool {
        self.params.seed() == other.params.seed() && self.t == other.t
    }
}

impl<P: ParameterSet> Eq for VerifyingKey<P> {}

impl<P: ParameterSet> core::fmt::Debug for VerifyingKey<P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VerifyingKey")
            .field("param_seed", self.params.seed())
            .finish_non_exhaustive()
    }
}

/// The deterministic VRF value for a key and message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Output<P: ParameterSet = Lav128>(rq::Poly, PhantomData<P>);

/// A randomized proof that a VRF output is correct for a key and message.
#[derive(Clone)]
pub struct Proof<P: ParameterSet = Lav128>(P::Repr, PhantomData<P>);

/// Only the p limb has a 64th root of unity. The small limb stays in
/// coefficient order throughout a multiplication by the public matrix.
fn transform(mut a: rq::Crt) -> rq::Crt {
    rq::rp_ntt(&mut a.poly_p);
    a
}

fn inverse(mut a: rq::Crt) -> rq::Crt {
    rq::rp_intt(&mut a.poly_p);
    a
}

/// Split x = high*2^K + low with -2^(K-1) < low <= 2^(K-1).
/// Adding half a bin minus one before shifting sends ties to the lower bin.
fn power2round<P: ParameterSet>(x: i64) -> (i64, i64) {
    let high = (x + (1 << (P::K - 1)) - 1) >> P::K;
    (high, x - (high << P::K))
}

/// Both parties hash the high parts in row order. For K = 26 and
/// q = 61*p < 2^38, each rounded value fits in the reference's 16 bits.
fn absorb_high<P: ParameterSet>(h: &mut Shake256, row: &rq::Poly) {
    let mut bytes = [0; 32 * 2];
    for (dst, &x) in bytes.chunks_exact_mut(2).zip(&row.poly) {
        let (high, _) = power2round::<P>(x);
        dst.copy_from_slice(&(high as u16).to_le_bytes());
    }
    h.update(&bytes);
}

impl<P: ParameterSet> Expanded<P> {
    /// Bind y to the key equation by absorbing high(A*y) into the
    /// challenge. Only one product row needs to exist at a time.
    #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
    fn commit_high(&self, h: &mut Shake256, y: &[rq::Crt]) {
        let y = Array::<_, P::L>::from_fn(|i| transform(y[i]));
        for row in &self.a {
            let product = rq::crt_dot_ntt(row, &y);
            absorb_high::<P>(h, &rq::from_crt(&inverse(product)));
        }
    }

    /// Given z = y + c*s, recover A*z - c*61*t = A*y + c*(A*s - 61*t).
    /// The term in parentheses is the public key's rounding error.
    fn reconstruct(
        &self,
        z: &Array<rq::Poly, P::L>,
        c: &rq::Poly,
        qt: &Array<rq::Crt, P::N>,
    ) -> Array<rq::Poly, P::N> {
        // Subtract in transform order so each row needs just one inverse.
        let z = Array::<_, P::L>::from_fn(|i| transform(rq::to_crt(&z[i])));
        let c = transform(rq::to_crt(c));
        Array::from_fn(|i| {
            let az = rq::crt_dot_ntt(&self.a[i], &z);
            let ct = rq::crt_mul_ntt(&c, &qt[i]);
            rq::from_crt(&inverse(rq::crt_sub(&az, &ct)))
        })
    }
}

/// Algorithm 4, lines 19-20. Each coefficient of c times the key's
/// rounding error has magnitude at most 32*16*60. Leave the reference
/// margin of 32*16*61 below half a bin and check all low parts before
/// deciding whether to repeat the proof.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
fn accepted<P: ParameterSet>(w: &Array<rq::Poly, P::N>) -> bool {
    let bound = P::REJECTION_BOUND;
    let mut reject = 0;
    for row in w {
        for &x in &row.poly {
            let (_, low) = power2round::<P>(x);
            reject |= bound.wrapping_sub(low as u64) | bound.wrapping_add(low as u64);
        }
    }
    reject >> 63 == 0
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "avx2,fma,sse4.1")
)]
fn eval<P: ParameterSet>(
    sk: &ProvingKey<P>,
    msg: &[u8],
    seed: &[u8; 32],
    gaussian: &GaussianSampler,
) -> (Output<P>, Proof<P>) {
    // Algorithm 4, lines 13-14. Divide <b,s> by 61 once. Its quotient
    // is the deterministic output, and its small CRT limb is exactly
    // the remainder the prover needs for every attempt.
    let vk = sk.verifying_key();
    let pp = &vk.params.0;
    let mut b = Array::<_, P::L>::default();
    sampler::g_crt(&mut b, msg);
    let s = Array::<_, P::L>::from_fn(|i| rq::to_crt(&sk.s[i]));
    let product = rq::crt_dot(&b, &s);
    let v = rq::crt_round(&product);

    // Only the compact profile mixes the public statement into the
    // private coins. In both cases retries continue the same AES stream.
    let profile = vk.profile(msg, &v);
    let coins = match profile {
        plus::Profile::Reference => *seed,
        #[cfg(feature = "hazmat")]
        plus::Profile::Compact(statement) => crate::hazmat::coins(seed, &statement),
    };
    let mut rng = Aes256Ctr::new(&coins, 0);

    // Prove the rounding equation and check the margin on the mask
    // the verifier will reconstruct. Only the proof changes on retry.
    let relation = plus::Relation::new(&pp.lanes, &b, &v, profile);
    let qt = vk.transformed();
    let mut proof = crate::rounding::Proof::default();
    loop {
        if !relation.prove(
            &mut proof,
            &sk.s,
            &product.poly_q0,
            &mut rng,
            gaussian,
            |h, y| pp.commit_high(h, y),
        ) {
            continue;
        }
        let z = proof.pi.z.as_slice().try_into().expect("prover dimension");
        let w = pp.reconstruct(z, &proof.pi.c, &qt);
        if accepted::<P>(&w) {
            return (Output(v, PhantomData), Proof(proof.into(), PhantomData));
        }
    }
}

impl<P: ParameterSet> VerifyingKey<P> {
    /// Borrow the public setup used to generate this key.
    pub fn public_params(&self) -> &PublicParams<P> {
        &self.params
    }

    /// Verify the claimed VRF output for `msg`.
    ///
    /// # Errors
    /// Returns [`InvalidProof`] if the proof fails verification.
    pub fn verify(
        &self,
        msg: &[u8],
        output: &Output<P>,
        proof: &Proof<P>,
    ) -> Result<(), InvalidProof> {
        // Recover the full proof before using z. Reference proofs can
        // be borrowed directly. Packed proofs reconstruct omitted fields.
        let pp = &self.params.0;
        let expanded = P::expand(&proof.0, &pp.lanes);
        let proof = expanded.borrow();
        let z = proof.pi.z.as_slice().try_into().map_err(|_| InvalidProof)?;

        // Algorithm 4, lines 25-27. Bind the rounding proof to this message
        // and the high parts reconstructed from the public key and response.
        let mut b = Array::<_, P::L>::default();
        sampler::g_crt(&mut b, msg);
        let profile = self.profile(msg, &output.0);
        let relation = plus::Relation::new(&pp.lanes, &b, &output.0, profile);
        let w = pp.reconstruct(z, &proof.pi.c, &self.transformed());
        let valid = relation.verify(proof, |h| {
            for row in &w {
                absorb_high::<P>(h, row);
            }
        });
        valid.then_some(()).ok_or(InvalidProof)
    }

    /// Lift t to 61*t before multiplying by c in the public matrix's domain.
    fn transformed(&self) -> Array<rq::Crt, P::N> {
        Array::from_fn(|i| transform(rq::lift_rounding(&self.t[i])))
    }

    fn profile(&self, msg: &[u8], v: &rq::Poly) -> plus::Profile {
        #[cfg(feature = "hazmat")]
        if P::COMPACT {
            return plus::Profile::Compact(crate::hazmat::statement(
                self.params.seed(),
                &self.t,
                v,
                msg,
            ));
        }
        #[cfg(not(feature = "hazmat"))]
        let _ = (msg, v);
        plus::Profile::Reference
    }
}
