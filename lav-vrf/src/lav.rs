//! LaV keys, proofs, and evaluation.

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(feature = "experimental-packed")]
mod encoding;
#[cfg(test)]
mod kats;
pub(crate) mod params;
pub(crate) mod sampler;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod x86;

use crate::{
    Generate, InvalidEncoding, InvalidProof, UnsupportedCpu,
    lanes::plus::{self, rq},
    prg::Aes256Ctr,
    rounding,
};
use alloc::{vec, vec::Vec};
use core::{borrow::Borrow, marker::PhantomData};
use crypto_common::{
    array::{Array, ArraySize},
    rand_core::{CryptoRng, TryCryptoRng},
    typenum::Unsigned,
};

use params::{Expanded, Lav128, ParameterSet, PublicParams};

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
        sampler::ternary_1d(&mut key.s, &mut Aes256Ctr::new(seed, 0));
        let mut s_ntt = Array::default();
        to_crt_ntt(&mut s_ntt, &key.s);
        for (dst, row) in key.verifying_key.t.iter_mut().zip(&params.0.a_crt) {
            let mut product = rq::Crt::default();
            rq::crt_inner_product_ntt(&mut product, row, &s_ntt);
            rq::rp_intt(&mut product.poly_p);
            rq::crt_to_rounding(dst, &product);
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
    /// Returns [`UnsupportedCpu`] before reading from `rng` if this CPU is
    /// neither AArch64 nor x86 with AVX2, FMA, and SSE4.1.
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

const POLY_BYTES: usize = 32 * core::mem::size_of::<u32>();

fn check_canonical_poly(poly: &[i64; 32]) -> Result<(), InvalidEncoding> {
    for &coeff in poly {
        let value = u64::try_from(coeff).map_err(|_| InvalidEncoding)?;
        if value >= rq::P {
            return Err(InvalidEncoding);
        }
    }
    Ok(())
}

fn encode_poly_le(poly: &[i64; 32], dst: &mut [u8]) {
    debug_assert_eq!(dst.len(), POLY_BYTES);
    for (chunk, &coeff) in dst.chunks_exact_mut(4).zip(poly) {
        chunk.copy_from_slice(&(coeff as u32).to_le_bytes());
    }
}

fn decode_poly_le(src: &[u8]) -> Result<rq::Poly, InvalidEncoding> {
    if src.len() != POLY_BYTES {
        return Err(InvalidEncoding);
    }
    let mut poly = [0i64; 32];
    for (dst, chunk) in poly.iter_mut().zip(src.chunks_exact(4)) {
        let value = u32::from_le_bytes(chunk.try_into().expect("4-byte chunk"));
        if u64::from(value) >= rq::P {
            return Err(InvalidEncoding);
        }
        *dst = i64::from(value);
    }
    Ok(rq::Poly { poly })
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

impl<P: ParameterSet> Output<P> {
    /// Length of a serialized [`Output`] in bytes (`32 * 4 = 128`).
    pub const BYTE_LEN: usize = POLY_BYTES;

    /// Return the 32 coefficients of the rounded VRF value in reference order.
    pub fn as_coefficients(&self) -> &[i64; 32] {
        &self.0.poly
    }

    /// Construct an [`Output`] from 32 canonical coefficients in reference order.
    /// Use [`VerifyingKey::verify`] to authenticate the value for a message and proof.
    ///
    /// # Errors
    /// Returns [`InvalidEncoding`] if any coefficient is outside `0..2_281_701_377`.
    pub fn from_coefficients(coeffs: &[i64; 32]) -> Result<Self, InvalidEncoding> {
        check_canonical_poly(coeffs)?;
        Ok(Self(rq::Poly { poly: *coeffs }, PhantomData))
    }

    /// Encode this [`Output`] as 128 bytes of little-endian canonical `u32` coefficients.
    pub fn to_bytes(&self) -> [u8; POLY_BYTES] {
        let mut bytes = [0u8; POLY_BYTES];
        encode_poly_le(&self.0.poly, &mut bytes);
        bytes
    }

    /// Parse an [`Output`] from 128 bytes of little-endian canonical `u32` coefficients.
    ///
    /// # Errors
    /// Returns [`InvalidEncoding`] if the slice length is wrong or any residue is non-canonical.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, InvalidEncoding> {
        Ok(Self(decode_poly_le(bytes)?, PhantomData))
    }
}

/// A randomized proof that a VRF output is correct for a key and message.
#[derive(Clone)]
pub struct Proof<P: ParameterSet = Lav128>(P::Repr, PhantomData<P>);

fn to_crt_ntt<L: ArraySize>(out: &mut Array<rq::Crt, L>, input: &Array<rq::Poly, L>) {
    for (dst, src) in out.iter_mut().zip(input) {
        rq::to_crt(dst, src);
        rq::rp_ntt(&mut dst.poly_p);
    }
}

fn public_key_ntt<P: ParameterSet>(out: &mut Array<rq::Crt, P::N>, pk: &VerifyingKey<P>) {
    for (dst, src) in out.iter_mut().zip(&pk.t) {
        rq::rounding_mulq0_to_crt(dst, src);
        rq::rp_ntt(&mut dst.poly_p);
    }
}

// Return (high, low) as in the reference power2round.
fn power2round<P: ParameterSet>(a: i64) -> (i64, i64) {
    let high = (a + (1 << (P::K - 1)) - 1) >> P::K;
    (high, a - (high << P::K))
}

fn write_high_bits<P: ParameterSet>(out: &mut [u8], w: &rq::Poly) {
    for (bytes, &coeff) in out.chunks_exact_mut(2).zip(&w.poly) {
        let (high, _) = power2round::<P>(coeff);
        bytes.copy_from_slice(&(high as u16).to_le_bytes());
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
fn eval_callback<P: ParameterSet>(out: &mut [u8], pp: &Expanded<P>, y: &[rq::Crt]) {
    let mut y_ntt = Array::<_, P::L>::default();
    y_ntt.copy_from_slice(y);
    for poly in &mut y_ntt {
        rq::rp_ntt(&mut poly.poly_p);
    }

    for (bytes, row) in out.chunks_exact_mut(2 * 32).zip(&pp.a_crt) {
        let mut product = rq::Crt::default();
        let mut w = rq::Poly::default();
        rq::crt_inner_product_ntt(&mut product, row, &y_ntt);
        rq::rp_intt(&mut product.poly_p);
        rq::from_crt(&mut w, &product);
        write_high_bits::<P>(bytes, &w);
    }
}

fn compute_w2<P: ParameterSet>(
    w2: &mut Array<rq::Poly, P::N>,
    pp: &Expanded<P>,
    z: &Array<rq::Poly, P::L>,
    c: &rq::Poly,
    q0t_ntt: &Array<rq::Crt, P::N>,
) {
    let mut z_ntt = Array::default();
    to_crt_ntt(&mut z_ntt, z);
    let mut c_ntt = rq::Crt::default();
    rq::to_crt(&mut c_ntt, c);
    rq::rp_ntt(&mut c_ntt.poly_p);

    for i in 0..P::N::USIZE {
        let mut az = rq::Crt::default();
        let mut ct = rq::Crt::default();
        rq::crt_inner_product_nomodq_ntt(&mut az, &pp.a_crt[i], &z_ntt);
        rq::crt_mul_ntt(&mut ct, &c_ntt, &q0t_ntt[i]);
        rq::crt_sub_assign(&mut az, &ct);
        rq::rp_intt(&mut az.poly_p);
        rq::from_crt(&mut w2[i], &az);
    }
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
) -> (Output<P>, Proof<P>) {
    let pk = sk.verifying_key();
    let pp = &pk.params.0;
    let mut b = Array::<_, P::L>::default();
    let mut s = Array::<_, P::L>::default();
    sampler::g_crt(&mut b, msg);
    let mut bs = rq::Crt::default();
    for (dst, src) in s.iter_mut().zip(&sk.s) {
        rq::to_crt(dst, src);
    }
    rq::crt_inner_product_nomodq(&mut bs, &b, &s);
    let mut v = rq::Poly::default();
    rq::crt_to_rounding(&mut v, &bs);

    let ulp = rounding::Ulp { B_crt: &b, v: &v };
    let rho = plus::Rho {
        #[cfg(feature = "hazmat")]
        statement: P::COMPACT.then(|| crate::hazmat::statement(pk.params.seed(), &pk.t, &v, msg)),
        rho_len: 2 * P::N::USIZE * 32,
        callback: &|bytes, y| eval_callback(bytes, pp, y),
    };
    let mut q0t_ntt = Array::default();
    public_key_ntt(&mut q0t_ntt, pk);
    let mut w2 = Array::default();
    let mut sigma = rounding::Proof::default();
    #[cfg(feature = "hazmat")]
    let compact_seed = rho.statement.map(|s| crate::hazmat::coins(seed, &s));
    #[cfg(feature = "hazmat")]
    let seed = compact_seed.as_ref().unwrap_or(seed);
    let mut ctx = Aes256Ctr::new(seed, 0);
    loop {
        if !rounding::prove(&mut sigma, &pp.pp_prime, &ulp, &sk.s, &mut ctx, Some(&rho)) {
            continue;
        }
        let z = sigma.pi.z.as_slice().try_into().expect("prover dimension");
        compute_w2(&mut w2, pp, z, &sigma.pi.c, &q0t_ntt);

        // Accumulate the norm check across every coefficient before branching.
        let bound = P::REJECTION_BOUND;
        let mut reject = 0u64;
        for poly in &w2 {
            for &coeff in &poly.poly {
                let (_, low) = power2round::<P>(coeff);
                let x = low as u64;
                reject |= bound.wrapping_sub(x) | x.wrapping_sub(bound.wrapping_neg());
            }
        }
        if reject >> 63 == 0 {
            return (Output(v, PhantomData), Proof(sigma.into(), PhantomData));
        }
    }
}

impl<P: ParameterSet> VerifyingKey<P> {
    /// Length of a serialized [`VerifyingKey`] in bytes (`P::N * 32 * 4`).
    pub const BYTE_LEN: usize = P::N::USIZE * POLY_BYTES;

    /// Borrow the public setup used to generate this key.
    pub fn public_params(&self) -> &PublicParams<P> {
        &self.params
    }

    /// Iterate over the `P::N` coefficient arrays of the rounded public key `t`
    /// in reference order.
    pub fn as_coefficients(&self) -> impl ExactSizeIterator<Item = &[i64; 32]> {
        self.t.iter().map(|p| &p.poly)
    }

    /// Reconstruct a [`VerifyingKey`] from `params` and `P::N` canonical coefficient arrays.
    ///
    /// # Errors
    /// Returns [`InvalidEncoding`] if `coeffs.len() != P::N` or any coefficient is
    /// outside `0..2_281_701_377`.
    pub fn from_coefficients(
        params: &PublicParams<P>,
        coeffs: &[[i64; 32]],
    ) -> Result<Self, InvalidEncoding> {
        if coeffs.len() != P::N::USIZE {
            return Err(InvalidEncoding);
        }
        let mut t = Array::<rq::Poly, P::N>::default();
        for (dst, src) in t.iter_mut().zip(coeffs) {
            check_canonical_poly(src)?;
            dst.poly = *src;
        }
        Ok(Self {
            params: params.clone(),
            t,
        })
    }

    /// Encode the rounded public key `t` as `P::N * 32 * 4` bytes of little-endian
    /// canonical `u32` coefficients in reference order.
    /// The [public setup seed][PublicParams::seed] is supplied separately.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![0u8; Self::BYTE_LEN];
        for (dst, poly) in bytes.chunks_exact_mut(POLY_BYTES).zip(&self.t) {
            encode_poly_le(&poly.poly, dst);
        }
        bytes
    }

    /// Reconstruct a [`VerifyingKey`] from `params` and `Self::BYTE_LEN` bytes of
    /// little-endian canonical `u32` coefficients.
    ///
    /// # Errors
    /// Returns [`InvalidEncoding`] if `bytes.len() != Self::BYTE_LEN` or any residue
    /// is non-canonical.
    pub fn from_bytes(params: &PublicParams<P>, bytes: &[u8]) -> Result<Self, InvalidEncoding> {
        if bytes.len() != Self::BYTE_LEN {
            return Err(InvalidEncoding);
        }
        let mut t = Array::<rq::Poly, P::N>::default();
        for (dst, chunk) in t.iter_mut().zip(bytes.chunks_exact(POLY_BYTES)) {
            *dst = decode_poly_le(chunk)?;
        }
        Ok(Self {
            params: params.clone(),
            t,
        })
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
        let pp = &self.params.0;
        let expanded = P::expand(&proof.0, &pp.pp_prime);
        let proof = expanded.borrow();
        let z = proof.pi.z.as_slice().try_into().map_err(|_| InvalidProof)?;
        let mut b = Array::<_, P::L>::default();
        sampler::g_crt(&mut b, msg);
        let mut q0t_ntt = Array::default();
        public_key_ntt(&mut q0t_ntt, self);
        let mut w2 = Array::default();
        compute_w2(&mut w2, pp, z, &proof.pi.c, &q0t_ntt);

        let ulp = rounding::Ulp {
            B_crt: &b,
            v: &output.0,
        };
        let rho = plus::Rho {
            #[cfg(feature = "hazmat")]
            statement: P::COMPACT.then(|| crate::hazmat::statement(self.params.seed(), &self.t, &output.0, msg)),
            rho_len: 2 * P::N::USIZE * 32,
            callback: &|out, _| {
                for (bytes, poly) in out.chunks_exact_mut(2 * 32).zip(&w2) {
                    write_high_bits::<P>(bytes, poly);
                }
            },
        };
        match rounding::verify(&pp.pp_prime, &ulp, proof, Some(&rho)) {
            1 => Ok(()),
            _ => Err(InvalidProof),
        }
    }
}
