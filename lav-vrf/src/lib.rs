//! LaV: Lattice VRF

mod compat;

pub mod lanes;
pub mod lanes_plus;
pub mod lav;
pub mod prg;
pub mod rounding;

/// The CPU lacks a feature required for LaV proof generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsupportedCpu;

impl core::fmt::Display for UnsupportedCpu {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("LaV proof generation requires AVX2, FMA, and SSE4.1")
    }
}

impl core::error::Error for UnsupportedCpu {}
