//! The public key t and output v are rounded polynomials modulo p.
//! Each coefficient fits in four bytes. Requiring values in 0..p makes
//! the little-endian representation unique for both imports.

use super::{Output, ParameterSet, PublicParams, VerifyingKey, rq};
use crate::InvalidEncoding;
use alloc::{vec, vec::Vec};
use core::marker::PhantomData;
use crypto_common::{array::Array, typenum::Unsigned};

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

impl<P: ParameterSet> VerifyingKey<P> {
    /// Length of a serialized [`VerifyingKey`] in bytes (`P::N * 32 * 4`).
    pub const BYTE_LEN: usize = P::N::USIZE * POLY_BYTES;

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
}
