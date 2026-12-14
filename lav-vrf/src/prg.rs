//! AES-256-CTR pseudorandom generator and uniform draws for LaV.
//!
//! The reference counts four AES blocks as a 64-byte squeeze block. Each
//! sampler call starts at a fresh squeeze block, even when the previous
//! call used only part of one. This convention fixes the stream position
//! for every subsequent draw from a common seed.

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) mod gaussian;

use aes::Aes256Enc;
use ctr::{
    Ctr64BE,
    cipher::{KeyIvInit, StreamCipher},
};

/// LaV encrypts `nonce.to_le_bytes() || counter.to_be_bytes()` for
/// consecutive 64-bit counters starting at zero.
pub struct Aes256Ctr(Ctr64BE<Aes256Enc>);

impl Aes256Ctr {
    pub fn new(key: &[u8; 32], nonce: u64) -> Self {
        let mut iv = [0; 16];
        iv[..8].copy_from_slice(&nonce.to_le_bytes());
        Self(Ctr64BE::new(key.into(), &iv.into()))
    }

    /// Fill the output with consecutive keystream bytes.
    ///
    /// # Panics
    ///
    /// Panics if the requested output would exceed the remaining keystream.
    pub fn fill(&mut self, out: &mut [u8]) {
        self.0.write_keystream(out);
    }

    /// Read whole words for one sampler call. A word that would straddle
    /// a block boundary starts at byte zero of the next block instead.
    pub(crate) fn draws(&mut self) -> impl FnMut(&mut [u8]) + '_ {
        let mut block = [0; 64];
        let mut pos = block.len();
        move |out| {
            if block.len() - pos < out.len() {
                self.fill(&mut block);
                pos = 0;
            }
            out.copy_from_slice(&block[pos..pos + out.len()]);
            pos += out.len();
        }
    }
}

/// Read one little-endian word of `N` bytes.
#[inline]
pub(crate) fn draw<const N: usize>(read: &mut impl FnMut(&mut [u8])) -> u64 {
    let mut word = [0; 8];
    read(&mut word[..N]);
    u64::from_le_bytes(word)
}

/// Draw a word that can be reduced modulo `Q` without bias.
///
/// A uniform `N`-byte word ranges over `R = 2^(8N)` values. Keep only the
/// first `floor(R/Q) * Q`, so each residue has exactly `floor(R/Q)` preimages.
/// The caller chooses the reduction appropriate to its ring.
#[inline]
pub(crate) fn uniform_word<const N: usize, const Q: u64>(read: &mut impl FnMut(&mut [u8])) -> u64 {
    let limit = const { (1u64 << (8 * N)) / Q * Q };
    loop {
        let x = draw::<N>(read);
        if x < limit {
            return x;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_draw_discards_short_tail() {
        let key = [0x42; 32];
        let mut expected = [0; 192];
        Aes256Ctr::new(&key, 0).fill(&mut expected);
        let mut ctx = Aes256Ctr::new(&key, 0);

        // Twelve 5-byte words leave four bytes, so word 13 starts at 64.
        let mut word = [0; 5];
        {
            let mut read = ctx.draws();
            for chunk in expected[..60].chunks_exact(5) {
                read(&mut word);
                assert_eq!(word.as_slice(), chunk);
            }
            read(&mut word);
            assert_eq!(word, expected[64..69]);
        }

        // A new sampler skips even a tail large enough for another word.
        ctx.draws()(&mut word);
        assert_eq!(word, expected[128..133]);
    }
}
