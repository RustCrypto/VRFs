//! The LANES transform using the shared 32-bit modular SIMD operations.
//!
//! Only the five-stage schedule and its Plantard boundary scaling are local.
//! `module-lattice` supplies constant multiplication for both AVX2 and NEON.
//! Each butterfly returns canonical residues, so narrowing the stored `i64`
//! coefficients to `i32` is exact and every sum stays below `2*q < 2^31`.
//! LANES+ has a larger modulus and keeps the scalar Plantard implementation.

use super::{mul_const, scale};
use crate::lanes::rqhat::{QHAT, TRANSFORM};

const Q: u32 = QHAT as u32;
const _: () = assert!(2 * QHAT < 1 << 31);

// A scalar Plantard factor encodes b and computes a*b/R. Applying it to
// a = 1 recovers the ordinary modular multiplier c = b/R. The SIMD factor
// constructors encode that same c for their own multiplication algorithms.
// This preserves the existing first-stage R and final-stage 1/(32*R).
const fn multipliers(roots: &[u64; 32]) -> [u32; 32] {
    let mut out = [0; 32];
    let mut i = 0;
    while i < out.len() {
        out[i] = mul_const::<QHAT>(1, roots[i]) as u32;
        i += 1;
    }
    out
}

const FORWARD: [u32; 32] = multipliers(&TRANSFORM.forward_roots);
const INVERSE: [u32; 32] = multipliers(&TRANSFORM.inverse_roots);
const FORWARD_SCALE: u32 = scale::<QHAT>() as u32;
const INVERSE_SCALE: u32 = mul_const::<QHAT>(1, TRANSFORM.inverse_scale) as u32;

macro_rules! factors {
    ($factor:ty) => {
        const fn table(values: &[u32; 32]) -> [$factor; 32] {
            let mut out = [<$factor>::from_residue(0); 32];
            let mut i = 0;
            while i < out.len() {
                out[i] = <$factor>::from_residue(values[i]);
                i += 1;
            }
            out
        }

        const FORWARD: [$factor; 32] = table(&super::FORWARD);
        const INVERSE: [$factor; 32] = table(&super::INVERSE);
        const FORWARD_SCALE: $factor = <$factor>::from_residue(super::FORWARD_SCALE);
        const INVERSE_SCALE: $factor = <$factor>::from_residue(super::INVERSE_SCALE);
    };
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod avx2;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
cpufeatures::new!(avx2_cpuid, "avx2");

#[cfg(target_arch = "aarch64")]
mod neon;

/// Apply the forward transform if a supported vector backend is available.
pub(in crate::lanes) fn forward(coefficients: &mut [i64; 128]) -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if avx2_cpuid::get() {
        #[allow(unsafe_code)]
        // SAFETY: AVX2 support was checked before entering the whole transform.
        unsafe {
            avx2::forward(coefficients);
        }
        return true;
    }

    #[cfg(target_arch = "aarch64")]
    {
        #[allow(unsafe_code)]
        // SAFETY: this module is compiled for AArch64 only with NEON enabled.
        unsafe {
            neon::forward(coefficients);
        }
        true
    }

    #[cfg(not(target_arch = "aarch64"))]
    false
}

/// Apply the inverse transform if a supported vector backend is available.
pub(in crate::lanes) fn inverse(coefficients: &mut [i64; 128]) -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if avx2_cpuid::get() {
        #[allow(unsafe_code)]
        // SAFETY: AVX2 support was checked before entering the whole transform.
        unsafe {
            avx2::inverse(coefficients);
        }
        return true;
    }

    #[cfg(target_arch = "aarch64")]
    {
        #[allow(unsafe_code)]
        // SAFETY: this module is compiled for AArch64 only with NEON enabled.
        unsafe {
            neon::inverse(coefficients);
        }
        true
    }

    #[cfg(not(target_arch = "aarch64"))]
    false
}

/// Each stored coordinate is canonical, hence it fits the narrower SIMD lane.
#[inline]
fn narrow(coefficients: &[i64; 128]) -> [i32; 128] {
    coefficients.map(|x| x as i32)
}

/// Widen the canonical representatives without changing transcript bytes.
#[inline]
fn widen(coefficients: &mut [i64; 128], values: [i32; 128]) {
    for (dst, src) in coefficients.iter_mut().zip(values) {
        *dst = i64::from(src);
    }
}
