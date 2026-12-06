pub mod lanes_plus;
pub mod lanes_plus_rq;
#[cfg(test)]
mod tests;

/// Small CRT modulus used by LANES+ and the rounding proof.
pub(crate) const LANES_PLUS_Q0: u64 = 61;
