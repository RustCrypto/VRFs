//! Canonical proof encodings. See PACKED.md and COMPACT.md for the wire layouts.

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
#[cfg(feature = "hazmat")]
use crate::{
    hazmat::{COEFFICIENTS, Hints, Lav128Compact, MAX_HINTS, STEP},
    lanes::lanes_rqhat::lanes_rqhat_intt,
};
use alloc::{boxed::Box, vec::Vec};
use core::{borrow::Borrow, marker::PhantomData};
use crypto_common::typenum::Unsigned;

#[derive(Clone, Copy)]
pub enum Format {
    Packed,
    #[cfg(feature = "hazmat")]
    Compact,
}

#[cfg(feature = "hazmat")]
const COMPACT_MAGIC: &[u8; 5] = b"LaVC\x01";

impl Proof<Lav128> {
    /// Pack a reference proof without repeating the evaluation.
    pub fn pack(&self) -> Proof<Lav128Packed> {
        Proof(encode(&self.0), PhantomData)
    }
}

impl Proof<Lav128Packed> {
    /// Borrow the canonical bytes of this experimental proof format.
    pub fn as_bytes(&self) -> &[u8] {
        self.as_ref()
    }

    /// Parse a canonical packed proof. Use the verifying key to authenticate it.
    ///
    /// # Errors
    /// Returns [`InvalidProof`] for invalid coefficients, truncation, extra bytes,
    /// or nonzero padding.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, InvalidProof> {
        Self::try_from(bytes)
    }

    /// Expand the proof using the public setup of the originating key.
    /// Verification with that key checks the result.
    pub fn unpack(&self, params: &PublicParams<Lav128>) -> Proof<Lav128> {
        Proof(self.0.expand(&params.0.pp_prime), PhantomData)
    }
}

#[derive(Clone)]
pub struct Packed<P> {
    bytes: Box<[u8]>,
    profile: PhantomData<P>,
}

pub trait WireProfile: ParameterSet<Repr = Packed<Self>> {
    const FORMAT: Format;
}
impl WireProfile for Lav128Packed {
    const FORMAT: Format = Format::Packed;
}
#[cfg(feature = "hazmat")]
impl WireProfile for Lav128Compact {
    const FORMAT: Format = Format::Compact;
}

impl<P: WireProfile> From<RoundingProof> for Packed<P> {
    fn from(proof: RoundingProof) -> Self {
        encode(&proof)
    }
}

impl<P: WireProfile> AsRef<[u8]> for Proof<P> {
    fn as_ref(&self) -> &[u8] {
        &self.0.bytes
    }
}

impl<P: WireProfile> TryFrom<&[u8]> for Proof<P> {
    type Error = InvalidProof;

    /// Parse the fixed number of bounded fields before copying any input.
    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        decode(bytes, P::FORMAT).ok_or(InvalidProof)?;
        Ok(Self(
            Packed {
                bytes: bytes.into(),
                profile: PhantomData,
            },
            PhantomData,
        ))
    }
}

impl Packed<Lav128Packed> {
    fn expand(&self, params: &LanesPublicParams) -> RoundingProof {
        // Both constructors guarantee a complete, canonical encoding.
        let mut proof = decode(&self.bytes, Format::Packed).expect("validated packed proof");
        restore_w(&mut proof, params);
        proof
    }
}

impl Sealed for Lav128Packed {
    type Repr = Packed<Self>;

    fn expand<'a>(
        proof: &'a Self::Repr,
        params: &LanesPublicParams,
    ) -> impl Borrow<RoundingProof> + 'a {
        proof.expand(params)
    }
}

#[cfg(feature = "hazmat")]
impl Sealed for Lav128Compact {
    type Repr = Packed<Self>;
    const COMPACT: bool = true;

    fn expand<'a>(proof: &'a Self::Repr, _: &LanesPublicParams) -> impl Borrow<RoundingProof> + 'a {
        decode(&proof.bytes, Format::Compact).expect("validated compact proof")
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
    ($p:ident, $field:ident, $format:ident) => {
        $field!(Code::Challenge, $p.pi.c.poly);
        $field!(Z, polys, $p.pi.z);
        $field!(F, $p.pi.f.poly);
        match $format {
            Format::Packed => {
                $field!(Code::Residue, polys, $p.t.t0);
            }
            #[cfg(feature = "hazmat")]
            Format::Compact => {
                $field!(top, $p.t.t0);
            }
        }
        $field!(Code::Residue, polys, $p.t.t);
        $field!(Code::Residue, polys, $p.pi.lanes_proof.tN);
        match $format {
            Format::Packed => {
                $field!(Code::Residue, polys, $p.pi.lanes_proof.alpha[..4]);
                $field!(Code::Residue, $p.pi.lanes_proof.gamma);
                $field!(Code::Residue, $p.pi.lanes_proof.h.poly);
                $field!(Code::Residue, $p.pi.lanes_proof.v.poly);
                $field!(Code::Residue, $p.pi.lanes_proof.v_prime.poly);
                $field!(Code::Ternary, $p.pi.lanes_proof.c.poly);
                $field!(INNER_Z, polys, $p.pi.lanes_proof.z);
            }
            #[cfg(feature = "hazmat")]
            Format::Compact => {
                $field!(Code::Residue, $p.pi.lanes_proof.h.poly);
                $field!(INNER_Z, polys, $p.pi.lanes_proof.z[7..]);
                $field!(hints, $p.pi.lanes_proof.compact.hints);
            }
        }
    };
}

fn encode<P: WireProfile>(proof: &RoundingProof) -> Packed<P> {
    let format = P::FORMAT;
    let mut writer = Writer::default();
    #[cfg(feature = "hazmat")]
    if matches!(format, Format::Compact) {
        writer.bytes.extend_from_slice(COMPACT_MAGIC);
        writer
            .bytes
            .extend_from_slice(&proof.pi.lanes_proof.compact.seed);
        writer.pos = writer.bytes.len() * 8;
    }
    macro_rules! write {
        (top, $polys:expr) => {
            for mut p in $polys {
                lanes_rqhat_intt(&mut p);
                for x in p.poly {
                    // Truncated binary for 8193 possible high parts (0..=8192).
                    writer.truncated((x / STEP) as u32, 13, 8191);
                }
            }
        };
        (hints, $hints:expr) => {
            writer.hints(&$hints)
        };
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
    fields!(proof, write, format);
    Packed {
        bytes: writer.bytes.into_boxed_slice(),
        profile: PhantomData,
    }
}

fn decode(bytes: &[u8], format: Format) -> Option<RoundingProof> {
    #[cfg(feature = "hazmat")]
    let (bytes, seed) = match format {
        Format::Packed => (bytes, None),
        Format::Compact => {
            let (seed, body) = bytes
                .strip_prefix(COMPACT_MAGIC)?
                .split_first_chunk::<32>()?;
            (body, Some(seed))
        }
    };
    let mut reader = Reader { bytes, pos: 0 };
    let mut proof = RoundingProof::default();
    proof
        .pi
        .z
        .resize(<Lav128 as ParameterSet>::L::USIZE, Default::default());
    if matches!(format, Format::Packed) {
        proof.pi.lanes_proof.gamma.resize(64, 0);
    }
    macro_rules! read {
        (top, $polys:expr) => {
            for p in &mut $polys {
                for x in &mut p.poly {
                    *x = i64::from(reader.truncated(13, 8191)?) * STEP;
                }
                lanes_rqhat_ntt(p);
            }
        };
        (hints, $hints:expr) => {
            $hints = reader.hints()?
        };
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
    fields!(proof, read, format);
    if !reader.finish() {
        return None;
    }
    #[cfg(feature = "hazmat")]
    if let Some(seed) = seed {
        proof.pi.lanes_proof.compact.seed = *seed;
    }
    Some(proof)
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
    #[cfg(feature = "hazmat")]
    fn hints(&mut self, hints: &Hints) {
        self.bits(hints.weight() as u32, 8);
        let mut next = 0;
        for i in (0..COEFFICIENTS).filter(|&i| hints.get(i)) {
            self.rice((i - next) as u32, 3);
            next = i + 1;
        }
    }

    fn bits(&mut self, value: u32, width: u32) {
        for shift in (0..width).rev() {
            if self.pos.is_multiple_of(8) {
                self.bytes.push(0);
            }
            self.bytes[self.pos / 8] |= (((value >> shift) & 1) as u8) << (7 - self.pos % 8);
            self.pos += 1;
        }
    }

    fn truncated(&mut self, x: u32, width: u32, short: u32) {
        if x < short {
            self.bits(x, width);
        } else {
            self.bits(x + short, width + 1);
        }
    }

    fn rice(&mut self, x: u32, low: u32) {
        self.bits(x, low);
        for _ in 0..(x >> low) {
            self.bits(0, 1);
        }
        self.bits(1, 1);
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
                self.truncated(mag, 26, SHORT);
            }
            Code::Ternary => {
                debug_assert!((-1..=1).contains(&x));
                self.bits((x + 1) as u32, 2);
            }
            Code::Rice { low, bound } => {
                debug_assert!(mag <= bound);
                self.bits(sign, 1);
                self.rice(mag, low);
            }
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    #[cfg(feature = "hazmat")]
    fn hints(&mut self) -> Option<Hints> {
        let count = self.bits(8)? as usize;
        if count > MAX_HINTS {
            return None;
        }
        let mut hints = Hints::default();
        let mut next = 0;
        for _ in 0..count {
            let max_gap = (COEFFICIENTS - 1).checked_sub(next)?;
            let i = next + self.rice(3, max_gap as u32)? as usize;
            hints.set(i);
            next = i + 1;
        }
        Some(hints)
    }

    fn bits(&mut self, width: u32) -> Option<u32> {
        let mut value = 0;
        for _ in 0..width {
            let byte = self.bytes.get(self.pos / 8)?;
            value = (value << 1) | u32::from((byte >> (7 - self.pos % 8)) & 1);
            self.pos += 1;
        }
        Some(value)
    }

    fn truncated(&mut self, width: u32, short: u32) -> Option<u32> {
        let prefix = self.bits(width)?;
        if prefix < short {
            Some(prefix)
        } else {
            Some(2 * prefix + self.bits(1)? - short)
        }
    }

    fn rice(&mut self, low: u32, bound: u32) -> Option<u32> {
        let mut x = self.bits(low)?;
        while x <= bound {
            if self.bits(1)? == 1 {
                return Some(x);
            }
            x += 1 << low;
        }
        None
    }

    fn coefficient(&mut self, code: Code) -> Option<i64> {
        match code {
            Code::Challenge => {
                let word = self.bits(5)?;
                let mag = i64::from((word & 15) + 1);
                Some(if word & 16 == 0 { mag } else { -mag })
            }
            Code::Residue => self.truncated(26, SHORT).map(i64::from),
            Code::Ternary => self.bits(2).filter(|&v| v < 3).map(|v| i64::from(v) - 1),
            Code::Rice { low, bound } => {
                let sign = self.bits(1)?;
                let mag = self.rice(low, bound)?;
                if sign == 1 && mag == 0 {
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

    #[cfg(feature = "hazmat")]
    #[test]
    fn compact_encoding() {
        let bytes = include_bytes!("../../tests/data/compact/0.bin");
        let packed = include_bytes!("../../tests/data/packed/0.bin");
        let parse = |bytes: &[u8]| Proof::<Lav128Compact>::try_from(bytes);
        assert!(parse(packed).is_err());
        assert!(Proof::from_bytes(bytes).is_err()); // Original shorthand still resolves.
        for i in [0, 4, 5, 36, 37, bytes.len() - 1] {
            assert!(parse(&bytes[..i]).is_err());
        }
        let mut changed = bytes.to_vec();
        changed[4] = 2;
        assert!(parse(&changed).is_err());
        changed[4] = 1;
        *changed.last_mut().unwrap() |= 1;
        assert!(parse(&changed).is_err());
        assert!(parse(&[bytes.as_slice(), &[0]].concat()).is_err());
        let mut raw = decode(bytes, Format::Compact).unwrap();
        assert_eq!(&*encode::<Lav128Compact>(&raw).bytes, bytes);
        raw.t.t0[0].poly = core::array::from_fn(|i| [0, 8190, 8191, 8192][i % 4] * STEP);
        lanes_rqhat_ntt(&mut raw.t.t0[0]);
        let encoded = encode::<Lav128Compact>(&raw);
        let decoded = decode(&encoded.bytes, Format::Compact).unwrap();
        assert_eq!(decoded.t.t0[0].poly, raw.t.t0[0].poly);

        // Check both ends of the position space and the maximum accepted weight.
        for positions in [vec![], vec![0, 895], (768..896).collect()] {
            let mut hints = Hints::default();
            for i in positions {
                hints.set(i);
            }
            let mut writer = Writer::default();
            writer.hints(&hints);
            let mut reader = Reader {
                bytes: &writer.bytes,
                pos: 0,
            };
            let decoded = reader.hints().unwrap();
            assert!((0..COEFFICIENTS).all(|i| hints.get(i) == decoded.get(i)));
            assert!(reader.finish());
        }
        for bad in [&[129][..], &[1], &[1, 0, 0], &[]] {
            assert!(Reader { bytes: bad, pos: 0 }.hints().is_none());
        }
        let mut overflow = Writer::default();
        overflow.bits(1, 8);
        overflow.bits(0, 3);
        for _ in 0..112 {
            overflow.bits(0, 1);
        } // skip 896 zeroes
        overflow.bits(1, 1);
        assert!(
            Reader {
                bytes: &overflow.bytes,
                pos: 0
            }
            .hints()
            .is_none()
        );
    }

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
