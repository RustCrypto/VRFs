use crate::lanes_plus::lanes_plus_rq::{lanes_plus_modp, lanes_plus_modq0};
use shake::{ExtendableOutput, Shake256, Update, XofReader};

pub use crate::lanes_plus::lanes_plus_rq::{LANES_PLUS_Rq, LANES_PLUS_Rq_CRT};
pub use crate::prg::aes256ctr::Aes256Ctr as aes256ctr_ctx;

pub type size_t = usize;
pub type int8_t = i8;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint64_t = u64;

// The reference AES sampler starts a new 64-byte block whenever a draw
// won't fit. The unused tail belongs to the previous block.
fn aes_reader(ctx: &mut aes256ctr_ctx) -> impl FnMut(&mut [u8]) + '_ {
    let mut block = [0u8; 64];
    let mut pos = block.len();
    move |out| {
        if block.len() - pos < out.len() {
            ctx.fill(&mut block);
            pos = 0;
        }
        out.copy_from_slice(&block[pos..pos + out.len()]);
        pos += out.len();
    }
}

#[inline]
fn sample_below<const N: usize>(read: &mut impl FnMut(&mut [u8]), bound: u64) -> u64 {
    let mut bytes = [0; 8];
    loop {
        read(&mut bytes[..N]);
        let x = u64::from_le_bytes(bytes);
        if x < bound {
            return x;
        }
    }
}

fn sample_crt(out: &mut [LANES_PLUS_Rq_CRT], mut read: impl FnMut(&mut [u8])) {
    for poly in out {
        for (q0, p) in poly.poly_q0.iter_mut().zip(&mut poly.poly_p) {
            *q0 = lanes_plus_modq0(sample_below::<1>(&mut read, 244)) as i32;
            *p = lanes_plus_modp(sample_below::<5>(&mut read, 1_097_498_362_337)) as i64;
        }
    }
}

pub fn lav_sampler_rq_crt_1d(out: &mut [LANES_PLUS_Rq_CRT], ctx: &mut aes256ctr_ctx) {
    sample_crt(out, aes_reader(ctx));
}

#[inline]
fn mod3(a: u16) -> u16 {
    let c = a.wrapping_mul(21846);
    (((c >> 8) + 1) * 3) >> 8
}

pub fn lav_sampler_ternary_1d(out: &mut [LANES_PLUS_Rq], ctx: &mut aes256ctr_ctx) {
    let mut read = aes_reader(ctx);
    for poly in out {
        for coeff in &mut poly.poly {
            let x = sample_below::<1>(&mut read, 255);
            *coeff = i64::from(mod3(x as u16)) - 1;
        }
    }
}

pub fn lav_sampler_g_crt(out: &mut [LANES_PLUS_Rq_CRT; super::LAV_L], msg: &[u8]) {
    let mut xof = Shake256::default().chain(msg).finalize_xof();
    sample_crt(out, |bytes| xof.read(bytes));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_draw_discards_short_tail() {
        let key = [0x42; 32];
        let mut expected = [0; 128];
        aes256ctr_ctx::new(&key, 0).fill(&mut expected);
        let mut ctx = aes256ctr_ctx::new(&key, 0);
        let mut read = aes_reader(&mut ctx);

        let mut draw = [0; 5];
        for chunk in expected[..60].chunks_exact(5) {
            read(&mut draw);
            assert_eq!(draw.as_slice(), chunk);
        }
        read(&mut draw);
        assert_eq!(draw, expected[64..69]);
    }
}
