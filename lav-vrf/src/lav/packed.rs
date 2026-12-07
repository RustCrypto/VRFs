//! Lossless encoding of the reference proof. The field order is specified in PACKED.md.

use super::Proof;
use crate::{
    InvalidProof, Lav128, Lav128Packed, ParameterSet, PublicParams,
    lanes::{
        LANES_QHAT,
        lanes::LanesPublicParams,
        lanes_rqhat::{
            LanesRqhat, LanesRqhat16, lanes_rqhat_inner_product_b0, lanes_rqhat_mul,
            lanes_rqhat_ntt, lanes_rqhat_sub,
        },
    },
    lanes_plus::lanes_plus::{PHIETA_M_SIGMA_6, PHIETA_SIGMA_6},
    lav::params::sealed::Sealed,
    rounding::RoundingProof,
};
use alloc::{boxed::Box, vec::Vec};
use core::{borrow::Borrow, marker::PhantomData};
use crypto_common::typenum::Unsigned;

impl Proof<Lav128> {
    /// Pack a reference proof without repeating the evaluation.
    pub fn pack(&self) -> Proof<Lav128Packed> {
        Proof(encode(&self.0), PhantomData)
    }
}

impl Proof<Lav128Packed> {
    /// Borrow the canonical bytes of this experimental proof format.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0.bytes
    }

    /// Parse a canonical packed proof. Use the verifying key to authenticate it.
    ///
    /// # Errors
    /// Returns [`InvalidProof`] for invalid coefficients, truncation, extra bytes,
    /// or nonzero padding.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, InvalidProof> {
        // Parse the fixed number of bounded coefficients before copying any input.
        decode(bytes).ok_or(InvalidProof)?;
        Ok(Self(
            Packed {
                bytes: bytes.into(),
            },
            PhantomData,
        ))
    }

    /// Expand the proof using the public setup of the originating key.
    /// Verification with that key checks the result.
    pub fn unpack(&self, params: &PublicParams<Lav128>) -> Proof<Lav128> {
        Proof(self.0.expand(&params.0.pp_prime), PhantomData)
    }
}

#[derive(Clone)]
pub struct Packed {
    bytes: Box<[u8]>,
}

impl From<RoundingProof> for Packed {
    fn from(proof: RoundingProof) -> Self {
        encode(&proof)
    }
}

impl Packed {
    fn expand(&self, params: &LanesPublicParams) -> RoundingProof {
        // Both constructors guarantee a complete, canonical encoding.
        let mut proof = decode(&self.bytes).expect("validated packed proof");
        restore_w(&mut proof, params);
        proof
    }
}

impl Sealed for Lav128Packed {
    type Repr = Packed;

    fn expand<'a>(
        proof: &'a Self::Repr,
        params: &LanesPublicParams,
    ) -> impl Borrow<RoundingProof> + 'a {
        proof.expand(params)
    }
}

#[derive(Clone, Copy)]
enum Code {
    Challenge,
    Residue,
    Ternary,
    Rice { low: u32, bound: u32 },
}

const Q: u32 = LANES_QHAT as u32;
const SHORT: u32 = (1 << 27) - Q;
const Z: Code = Code::Rice {
    low: 17,
    bound: PHIETA_SIGMA_6 as u32,
};
const F: Code = Code::Rice {
    low: 19,
    bound: PHIETA_M_SIGMA_6 as u32,
};
const INNER_Z: Code = Code::Rice {
    low: 7,
    bound: 1 << 15,
};

// Walk the same fields in both directions. Only four alpha polynomials are used by LaV.
macro_rules! fields {
    ($p:ident, $field:ident) => {
        $field!(Code::Challenge, $p.pi.c.poly);
        $field!(Z, polys, $p.pi.z);
        $field!(F, $p.pi.f.poly);
        $field!(Code::Residue, polys, $p.t.t0);
        $field!(Code::Residue, polys, $p.t.t);
        $field!(Code::Residue, polys, $p.pi.lanes_proof.tN);
        $field!(Code::Residue, polys, $p.pi.lanes_proof.alpha[..4]);
        $field!(Code::Residue, $p.pi.lanes_proof.gamma);
        $field!(Code::Residue, $p.pi.lanes_proof.h.poly);
        $field!(Code::Residue, $p.pi.lanes_proof.v.poly);
        $field!(Code::Residue, $p.pi.lanes_proof.v_prime.poly);
        $field!(Code::Ternary, $p.pi.lanes_proof.c.poly);
        $field!(INNER_Z, polys, $p.pi.lanes_proof.z);
    };
}

fn encode(proof: &RoundingProof) -> Packed {
    let mut writer = Writer::default();
    macro_rules! write {
        ($code:expr, $coeffs:expr) => {
            for &x in &$coeffs {
                writer.coefficient($code, i64::from(x));
            }
        };
        ($code:expr, polys, $polys:expr) => {
            for p in &$polys {
                write!($code, p.poly);
            }
        };
    }
    fields!(proof, write);
    Packed {
        bytes: writer.bytes.into_boxed_slice(),
    }
}

fn decode(bytes: &[u8]) -> Option<RoundingProof> {
    let mut reader = Reader { bytes, pos: 0 };
    let mut proof = RoundingProof::default();
    proof
        .pi
        .z
        .resize(<Lav128 as ParameterSet>::L::USIZE, Default::default());
    proof.pi.lanes_proof.gamma.resize(64, 0);
    macro_rules! read {
        ($code:expr, $coeffs:expr) => {
            for x in &mut $coeffs {
                *x = reader.coefficient($code)?.try_into().ok()?;
            }
        };
        ($code:expr, polys, $polys:expr) => {
            for p in &mut $polys {
                read!($code, p.poly);
            }
        };
    }
    fields!(proof, read);
    reader.finish().then_some(proof)
}

fn restore_w(proof: &mut RoundingProof, params: &LanesPublicParams) {
    fn ntt(p: &LanesRqhat16) -> LanesRqhat {
        let mut out = LanesRqhat {
            poly: p.poly.map(|x| i64::from(x).rem_euclid(i64::from(Q))),
        };
        lanes_rqhat_ntt(&mut out);
        out
    }

    // The reference verifier checks B0*z = w + c*t0 in the NTT domain.
    let inner = &mut proof.pi.lanes_proof;
    let z = core::array::from_fn(|i| ntt(&inner.z[i]));
    let c = ntt(&inner.c);
    for (i, w) in inner.w.iter_mut().enumerate() {
        let b0z = lanes_rqhat_inner_product_b0(&params.B0[i], &z, i);
        let ct0 = lanes_rqhat_mul(&c, &proof.t.t0[i]);
        *w = lanes_rqhat_sub(&b0z, &ct0);
    }
}

#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    pos: usize,
}

impl Writer {
    fn bits(&mut self, value: u32, width: u32) {
        for shift in (0..width).rev() {
            if self.pos.is_multiple_of(8) {
                self.bytes.push(0);
            }
            self.bytes[self.pos / 8] |= (((value >> shift) & 1) as u8) << (7 - self.pos % 8);
            self.pos += 1;
        }
    }

    fn coefficient(&mut self, code: Code, x: i64) {
        let sign = u32::from(x < 0);
        let mag = x.unsigned_abs() as u32;
        match code {
            Code::Challenge => {
                debug_assert!((1..=16).contains(&mag));
                self.bits((sign << 4) | (mag - 1), 5);
            }
            Code::Residue => {
                debug_assert!((0..i64::from(Q)).contains(&x));
                if mag < SHORT {
                    self.bits(mag, 26);
                } else {
                    self.bits(mag + SHORT, 27);
                }
            }
            Code::Ternary => {
                debug_assert!((-1..=1).contains(&x));
                self.bits((x + 1) as u32, 2);
            }
            Code::Rice { low, bound } => {
                debug_assert!(mag <= bound);
                self.bits(sign, 1);
                self.bits(mag, low);
                for _ in 0..(mag >> low) {
                    self.bits(0, 1);
                }
                self.bits(1, 1);
            }
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn bits(&mut self, width: u32) -> Option<u32> {
        let mut value = 0;
        for _ in 0..width {
            let byte = self.bytes.get(self.pos / 8)?;
            value = (value << 1) | u32::from((byte >> (7 - self.pos % 8)) & 1);
            self.pos += 1;
        }
        Some(value)
    }

    fn coefficient(&mut self, code: Code) -> Option<i64> {
        match code {
            Code::Challenge => {
                let word = self.bits(5)?;
                let mag = i64::from((word & 15) + 1);
                Some(if word & 16 == 0 { mag } else { -mag })
            }
            Code::Residue => {
                let prefix = self.bits(26)?;
                let residue = if prefix < SHORT {
                    prefix
                } else {
                    2 * prefix + self.bits(1)? - SHORT
                };
                Some(i64::from(residue))
            }
            Code::Ternary => self.bits(2).filter(|&v| v < 3).map(|v| i64::from(v) - 1),
            Code::Rice { low, bound } => {
                let sign = self.bits(1)?;
                let mut mag = self.bits(low)?;
                while self.bits(1)? == 0 {
                    mag += 1 << low;
                    if mag > bound {
                        return None;
                    }
                }
                if mag > bound || (sign == 1 && mag == 0) {
                    return None;
                }
                Some(if sign == 0 {
                    i64::from(mag)
                } else {
                    -i64::from(mag)
                })
            }
        }
    }

    fn finish(mut self) -> bool {
        let padding = ((8 - self.pos % 8) % 8) as u32;
        self.pos.div_ceil(8) == self.bytes.len() && self.bits(padding) == Some(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coefficient_boundaries() {
        for (code, values) in [
            (
                Code::Residue,
                &[0, i64::from(SHORT - 1), i64::from(SHORT), i64::from(Q - 1)][..],
            ),
            (Code::Challenge, &[-16, -1, 1, 16]),
            (Code::Ternary, &[-1, 0, 1]),
            (Z, &[-1_318_888, -131_072, -1, 0, 1, 131_071, 1_318_888]),
            (F, &[-6_256_029, 6_256_029]),
            (INNER_Z, &[-32768, -128, 0, 127, 32767]),
        ] {
            let mut writer = Writer::default();
            for &x in values {
                writer.coefficient(code, x);
            }
            let mut reader = Reader {
                bytes: &writer.bytes,
                pos: 0,
            };
            for &x in values {
                assert_eq!(reader.coefficient(code), Some(x));
            }
            assert!(reader.finish());
        }
    }

    #[test]
    fn malformed_encodings() {
        let parse = Proof::<Lav128Packed>::from_bytes;
        let kat = include_bytes!("../../tests/data/packed/0.bin");
        for cut in [0, 20, kat.len() - 1] {
            assert!(parse(&kat[..cut]).is_err());
        }
        let mut extra = kat.to_vec();
        extra.push(0);
        assert!(parse(&extra).is_err());
        let mut padding = *kat;
        *padding.last_mut().unwrap() |= 1;
        assert!(parse(&padding).is_err());

        // The first response starts after 32 five-bit challenge coefficients.
        let mut negative_zero = *kat;
        negative_zero[20..22].copy_from_slice(&[0x80, 0]);
        negative_zero[22] = (negative_zero[22] & 0x1f) | 0x20;
        assert!(parse(&negative_zero).is_err());
        let mut over_bound = *kat;
        over_bound[20..25].fill(0);
        assert!(parse(&over_bound).is_err());

        let mut reserved = Reader {
            bytes: &[0xc0],
            pos: 0,
        };
        assert_eq!(reserved.coefficient(Code::Ternary), None);
    }
}
