use super::{LANES_QHAT, lanes_rqhat::lanes_modqhat};
use crate::prg::aes256ctr::aes_reader;

use super::lanes_rqhat::LanesRqhat;
#[cfg(any(
    feature = "hazmat",
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "aarch64"
))]
use super::lanes_rqhat::LanesRqhat16;

pub use crate::prg::aes256ctr::Aes256Ctr;

// Largest multiple of qhat in the 32-bit draw range (exclusive limit).
const ZZQHAT_LIMIT: u64 = (1u64 << 32) / LANES_QHAT * LANES_QHAT;

fn sample_coefficients<'a>(out: impl Iterator<Item = &'a mut i64>, ctx: &mut Aes256Ctr) {
    let mut read = aes_reader(ctx);
    for coeff in out {
        loop {
            let mut bytes = [0; 4];
            read(&mut bytes);
            let x = u64::from(u32::from_le_bytes(bytes));
            if x < ZZQHAT_LIMIT {
                *coeff = lanes_modqhat(x) as i64;
                break;
            }
        }
    }
}

#[cfg(any(
    feature = "hazmat",
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "aarch64"
))]
pub fn lanes_sampler_rqhat(out: &mut [i64], ctx: &mut Aes256Ctr) {
    sample_coefficients(out.iter_mut(), ctx);
}

pub fn lanes_sampler_rqhat_1d(out: &mut [LanesRqhat], ctx: &mut Aes256Ctr) {
    sample_coefficients(out.iter_mut().flat_map(|p| &mut p.poly), ctx);
}

#[cfg(any(
    feature = "hazmat",
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "aarch64"
))]
pub fn lanes_sampler_c(out: &mut LanesRqhat16, ctx: &mut Aes256Ctr) {
    out.poly.fill(0);
    let mut read = aes_reader(ctx);
    let mut bytes = [0; 8];
    read(&mut bytes[..6]);
    let mut signs = u64::from_le_bytes(bytes);
    for i in 0..4 {
        for j in 21..32 {
            let index = loop {
                let mut byte = [0];
                read(&mut byte);
                let x = usize::from(byte[0] & 31);
                if x <= j {
                    break 4 * x + i;
                }
            };
            out.poly[4 * j + i] = out.poly[index];
            out.poly[index] = 1 - 2 * (signs & 1) as i16;
            signs >>= 1;
        }
    }
}
