use crate::{
    lanes::plus::rq,
    prg::{Aes256Ctr, aes_reader},
};
use shake::{ExtendableOutput, Shake256, Update, XofReader};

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

fn sample_crt(out: &mut [rq::Crt], mut read: impl FnMut(&mut [u8])) {
    for poly in out {
        for (q0, p) in poly.poly_q0.iter_mut().zip(&mut poly.poly_p) {
            *q0 = rq::modq0(sample_below::<1>(&mut read, 244)) as i32;
            *p = rq::modp(sample_below::<5>(&mut read, 1_097_498_362_337)) as i64;
        }
    }
}

pub fn rq_crt_1d(out: &mut [rq::Crt], ctx: &mut Aes256Ctr) {
    sample_crt(out, aes_reader(ctx));
}

#[inline]
pub(crate) fn mod3(a: u16) -> u16 {
    let c = a.wrapping_mul(21846);
    (((c >> 8) + 1) * 3) >> 8
}

pub fn ternary_1d(out: &mut [rq::Poly], ctx: &mut Aes256Ctr) {
    sample_ternary(out, aes_reader(ctx));
}

pub(crate) fn sample_ternary(out: &mut [rq::Poly], mut read: impl FnMut(&mut [u8])) {
    for poly in out {
        for coeff in &mut poly.poly {
            let x = sample_below::<1>(&mut read, 255);
            *coeff = i64::from(mod3(x as u16)) - 1;
        }
    }
}

pub fn g_crt(out: &mut [rq::Crt], msg: &[u8]) {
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
        Aes256Ctr::new(&key, 0).fill(&mut expected);
        let mut ctx = Aes256Ctr::new(&key, 0);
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
