//! AES-256-CTR pseudorandom generator used by the LaV samplers.

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) mod gaussian;

use aes::Aes256Enc;
use ctr::{
    Ctr64BE,
    cipher::{KeyIvInit, StreamCipher},
};

/// LaV's AES-256-CTR stream.
pub struct Aes256Ctr(Ctr64BE<Aes256Enc>);

impl Aes256Ctr {
    /// Start a stream with the little-endian nonce followed by a big-endian
    /// 64-bit counter starting at zero.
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
}

// The reference AES sampler starts a new 64-byte block whenever a draw
// won't fit. The unused tail belongs to the previous block.
pub(crate) fn aes_reader(ctx: &mut Aes256Ctr) -> impl FnMut(&mut [u8]) + '_ {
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
