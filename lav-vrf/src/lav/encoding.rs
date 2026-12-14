//! Canonical, most-significant-bit-first encodings for both proof profiles.
//!
//! The packed proof omits the mask `w`, which follows from the public
//! commitment equation. The compact proof also replaces the LANES challenges
//! with a digest and uses a rounded commitment and hints. A single field
//! order drives encoding and decoding. The field dimensions and coefficient
//! bounds come from the profile, so even variable-length fields have a
//! bounded decoding cost. See PACKED.md and COMPACT.md for the wire layouts.

use super::{Proof, params::sealed::Sealed};
#[cfg(feature = "hazmat")]
use crate::hazmat::{COEFFICIENTS, Hints, Lav128Compact, MAX_HINTS, STEP};
use crate::{
    InvalidProof, Lav128, Lav128Packed, ParameterSet, PublicParams,
    lanes::{
        self,
        plus::{PHIETA_M_SIGMA_6, PHIETA_SIGMA_6},
        rqhat,
    },
    rounding,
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
        Proof(self.0.expand(&params.0.lanes), PhantomData)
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

impl<P: WireProfile> From<rounding::Proof> for Packed<P> {
    fn from(proof: rounding::Proof) -> Self {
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
    fn expand(&self, params: &lanes::PublicParams) -> rounding::Proof {
        // Both constructors guarantee a complete, canonical encoding.
        let mut proof = decode(&self.bytes, Format::Packed).expect("validated packed proof");

        // The reference verifier checks B0*z = w + c*t0. The setup and
        // the transmitted fields therefore determine w in the NTT domain.
        let inner = &mut proof.pi.lanes_proof;
        let z = inner.z.each_ref().map(rqhat::short_ntt);
        let c = rqhat::short_ntt(&inner.c);
        inner.w = params.open_mask(&proof.t.t0, &z, &c);
        proof
    }
}

impl Sealed for Lav128Packed {
    type Repr = Packed<Self>;

    fn expand<'a>(
        proof: &'a Self::Repr,
        params: &lanes::PublicParams,
    ) -> impl Borrow<rounding::Proof> + 'a {
        proof.expand(params)
    }
}

#[cfg(feature = "hazmat")]
impl Sealed for Lav128Compact {
    type Repr = Packed<Self>;
    const COMPACT: bool = true;

    fn expand<'a>(
        proof: &'a Self::Repr,
        _: &lanes::PublicParams,
    ) -> impl Borrow<rounding::Proof> + 'a {
        decode(&proof.bytes, Format::Compact).expect("validated compact proof")
    }
}

/// A coefficient's range determines its code. Small challenges use fixed
/// widths, nearly uniform residues use truncated binary, and Gaussian
/// responses use Rice codes to make small magnitudes cheap.
#[derive(Clone, Copy)]
enum Code {
    Challenge,
    Residue,
    Ternary,
    Rice { low: u32, bound: u32 },
}

/// An alphabet of `n` symbols needs `k = floor(log2(n))` or `k+1` bits
/// per symbol. Of the `2^k` prefixes, let `s` encode a complete symbol
/// and split each other prefix in two. Solving `s + 2*(2^k - s) = n`
/// gives `s = 2^(k+1) - n`.
#[derive(Clone, Copy)]
struct Truncated {
    width: u32,
    short: u32,
}

impl Truncated {
    const fn new(symbols: u32) -> Self {
        let width = symbols.ilog2();
        let short = (1 << (width + 1)) - symbols;
        Self { width, short }
    }
}

const Q: u32 = lanes::QHAT as u32;
const RESIDUE: Truncated = Truncated::new(Q);

// Q - 1 = 8192*STEP + 4032, so the last quotient is 8192. Including zero
// gives 8193 symbols. The first 8191 take 13 bits, the last two take 14.
#[cfg(feature = "hazmat")]
const TOP: Truncated = Truncated::new(1 + crate::hazmat::round_quotient(Q as i64 - 1) as u32);

// PACKED.md fixes the Rice widths. The outer bounds are the same ones the
// verifier enforces. Inner signed 16-bit coefficients can reach -2^15,
// so the decoder also checks the sign when narrowing back to i16.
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

// This is the wire order for both directions. The two small adapters below
// let the writer borrow the proof while the reader fills the same fields.
macro_rules! fields {
    ($field:ident, $format:expr, $outer:ident, $t:ident, $inner:ident) => {
        $field!(coefficients, $outer.c.poly, Code::Challenge);
        $field!(polys, $outer.z, Z);
        $field!(coefficients, $outer.f.poly, F);

        // Only the compact profile rounds the top commitment. The other
        // commitment rows always travel as full NTT residues.
        match $format {
            Format::Packed => $field!(polys, $t.t0, Code::Residue),
            #[cfg(feature = "hazmat")]
            Format::Compact => $field!(top, $t.t0),
        }
        $field!(polys, $t.t, Code::Residue);
        $field!(polys, $inner.t_n, Code::Residue);

        // The reference transcript carries both verifier moves. Compact
        // derives them from the transcript and reconstructs v and v_prime.
        match $format {
            Format::Packed => {
                $field!(polys, $inner.alpha, Code::Residue);
                $field!(coefficients, $inner.gamma, Code::Residue);
                $field!(coefficients, $inner.h.poly, Code::Residue);
                $field!(coefficients, $inner.v.poly, Code::Residue);
                $field!(coefficients, $inner.v_prime.poly, Code::Residue);
                $field!(coefficients, $inner.c.poly, Code::Ternary);
                $field!(polys, $inner.z, INNER_Z);
            }
            #[cfg(feature = "hazmat")]
            Format::Compact => {
                $field!(coefficients, $inner.h.poly, Code::Residue);
                $field!(polys, $inner.z[7..], INNER_Z);
                $field!(hints, $inner.compact.hints);
            }
        }
    };
}

fn encode<P: WireProfile>(proof: &rounding::Proof) -> Packed<P> {
    let mut writer = Writer::default();
    let outer = &proof.pi;
    let t = &proof.t;
    let inner = &outer.lanes_proof;

    // The compact verifier needs the final seed to start reconstruction.
    // Its header ends at a byte boundary before the variable-length body.
    #[cfg(feature = "hazmat")]
    if matches!(P::FORMAT, Format::Compact) {
        writer.bytes.extend_from_slice(COMPACT_MAGIC);
        writer.bytes.extend_from_slice(&inner.compact.seed);
        writer.pos = writer.bytes.len() * 8;
    }

    macro_rules! write {
        (polys, $polys:expr, $code:expr) => {
            for p in &$polys {
                writer.coefficients(&p.poly, $code);
            }
        };
        ($method:ident, $field:expr $(, $code:expr)?) => {
            writer.$method(&$field $(, $code)?)
        };
    }
    fields!(write, P::FORMAT, outer, t, inner);
    Packed {
        bytes: writer.bytes.into_boxed_slice(),
        profile: PhantomData,
    }
}

fn decode(bytes: &[u8], format: Format) -> Option<rounding::Proof> {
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

    // Only the reference proof sends gamma. In compact proofs the first
    // seven z polynomials stay zero so B0*z uses only transmitted responses.
    let mut reader = Reader { bytes, pos: 0 };
    let mut proof = rounding::Proof::default();
    let outer = &mut proof.pi;
    let t = &mut proof.t;
    let inner = &mut outer.lanes_proof;
    outer
        .z
        .resize(<Lav128 as ParameterSet>::L::USIZE, Default::default());
    if matches!(format, Format::Packed) {
        inner.gamma.resize(lanes::EQUATIONS, 0);
    }
    #[cfg(feature = "hazmat")]
    if let Some(seed) = seed {
        inner.compact.seed = *seed;
    }

    macro_rules! read {
        (hints, $hints:expr) => {
            $hints = reader.hints()?
        };
        (polys, $polys:expr, $code:expr) => {
            for p in &mut $polys {
                reader.coefficients(&mut p.poly, $code)?;
            }
        };
        ($method:ident, $field:expr $(, $code:expr)?) => {
            reader.$method(&mut $field $(, $code)?)?
        };
    }
    fields!(read, format, outer, t, inner);
    reader.finish().then_some(proof)
}

#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    pos: usize,
}

impl Writer {
    fn coefficients<T: Copy + Into<i64>>(&mut self, values: &[T], code: Code) {
        for &x in values {
            self.coefficient(code, x.into());
        }
    }

    /// The prover already rounded t0 before hashing it. Invert the NTT
    /// on a copy of `STEP*T`. Division here is exact and loses no more bits.
    #[cfg(feature = "hazmat")]
    fn top(&mut self, polys: &[rqhat::Poly]) {
        for mut p in polys.iter().copied() {
            rqhat::intt(&mut p);
            for x in p.poly {
                debug_assert_eq!(x % STEP, 0);
                self.truncated((x / STEP) as u32, TOP);
            }
        }
    }

    /// Encode each set position by the number of zeros since the previous
    /// one. Starting the next gap at i + 1 forces strictly increasing indices.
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

    // The first long word starts at prefix s followed by a zero, i.e.
    // at 2*s. Adding s to each remaining symbol x >= s achieves this.
    fn truncated(&mut self, x: u32, Truncated { width, short }: Truncated) {
        if x < short {
            self.bits(x, width);
        } else {
            self.bits(x + short, width + 1);
        }
    }

    // Split x = quotient * 2^low + remainder. The remainder comes first,
    // followed by one zero per unit of the quotient and a terminating one.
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
                // Magnitudes start at one, so all 16 fit in four bits.
                debug_assert!((1..=16).contains(&mag));
                self.bits((sign << 4) | (mag - 1), 5);
            }
            Code::Residue => {
                debug_assert!((0..i64::from(Q)).contains(&x));
                self.truncated(mag, RESIDUE);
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
    fn coefficients<T: TryFrom<i64>>(&mut self, values: &mut [T], code: Code) -> Option<()> {
        for x in values {
            *x = self.coefficient(code)?.try_into().ok()?;
        }
        Some(())
    }

    // Restore the rounded commitment exactly as the outer transcript saw it.
    #[cfg(feature = "hazmat")]
    fn top(&mut self, polys: &mut [rqhat::Poly]) -> Option<()> {
        for p in polys {
            for x in &mut p.poly {
                *x = i64::from(self.truncated(TOP)?) * STEP;
            }
            rqhat::ntt(p);
        }
        Some(())
    }

    #[cfg(feature = "hazmat")]
    fn hints(&mut self) -> Option<Hints> {
        let count = self.bits(8)? as usize;
        if count > MAX_HINTS {
            return None;
        }
        let mut hints = Hints::default();
        let mut next = 0;
        for _ in 0..count {
            // The largest legal gap lands on the very last coefficient.
            // Once that index is used, there is no room for another gap.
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

    // Long prefixes require one more bit before undoing the offset s.
    fn truncated(&mut self, Truncated { width, short }: Truncated) -> Option<u32> {
        let prefix = self.bits(width)?;
        if prefix < short {
            Some(prefix)
        } else {
            Some(2 * prefix + self.bits(1)? - short)
        }
    }

    // Each leading zero of the unary quotient adds 2^low to the value.
    // Stop as soon as the bound is exceeded, even without a terminator.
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
            Code::Residue => self.truncated(RESIDUE).map(i64::from),
            Code::Ternary => self.bits(2).filter(|&v| v < 3).map(|v| i64::from(v) - 1),
            Code::Rice { low, bound } => {
                let sign = self.bits(1)?;
                let mag = i64::from(self.rice(low, bound)?);
                // A separate sign bit would otherwise admit negative zero.
                if sign == 1 && mag == 0 {
                    return None;
                }
                Some(if sign == 0 { mag } else { -mag })
            }
        }
    }

    // Only the unused low bits of the final byte may remain, all zero.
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
        rqhat::ntt(&mut raw.t.t0[0]);
        let encoded = encode::<Lav128Compact>(&raw);
        let decoded = decode(&encoded.bytes, Format::Compact).unwrap();
        assert_eq!(decoded.t.t0[0].poly, raw.t.t0[0].poly);
    }

    #[cfg(feature = "hazmat")]
    #[test]
    fn hint_positions() {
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

        // A gap of 896 runs past the last position. A gap of 895 uses
        // that position and leaves no room even for a second gap of zero.
        for (count, gap) in [(1, 896), (2, 895)] {
            let mut wire = Writer::default();
            wire.bits(count, 8);
            wire.rice(gap, 3);
            wire.rice(0, 3);
            let mut reader = Reader {
                bytes: &wire.bytes,
                pos: 0,
            };
            assert!(reader.hints().is_none());
        }
    }

    #[test]
    fn signed_response_range() {
        // Only -32768 is representable at the absolute bound. The
        // magnitude and sign checks must both pass before narrowing.
        for (sign, mag, expected) in [
            (1, 32_768, Some(i16::MIN)),
            (0, 32_768, None),
            (1, 32_769, None),
            (1, 0, None),
        ] {
            let mut wire = Writer::default();
            wire.bits(sign, 1);
            wire.rice(mag, 7);
            let mut reader = Reader {
                bytes: &wire.bytes,
                pos: 0,
            };
            let mut out = [0i16];
            let value = reader.coefficients(&mut out, INNER_Z).map(|()| out[0]);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn coefficient_boundaries() {
        for (code, values) in [
            (
                Code::Residue,
                &[
                    0,
                    i64::from(RESIDUE.short - 1),
                    i64::from(RESIDUE.short),
                    i64::from(Q - 1),
                ][..],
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
