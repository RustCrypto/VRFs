//! Error types.

/// A proof failed verification for the supplied message, output, and key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidProof;

impl core::fmt::Display for InvalidProof {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("invalid LaV proof")
    }
}

impl core::error::Error for InvalidProof {}

/// A verifying key or VRF output encoding had an invalid length or non-canonical residue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidEncoding;

impl core::fmt::Display for InvalidEncoding {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("invalid LaV key or output encoding")
    }
}

impl core::error::Error for InvalidEncoding {}

/// The CPU lacks a feature required for LaV proof generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsupportedCpu;

impl core::fmt::Display for UnsupportedCpu {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(
            "LaV proof generation requires AArch64 with NEON, or x86 with AVX2, FMA, and SSE4.1",
        )
    }
}

impl core::error::Error for UnsupportedCpu {}
