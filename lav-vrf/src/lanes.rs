pub mod lanes;
pub mod lanes_mp;
pub mod lanes_rqhat;
pub mod lanes_sampler;
#[cfg(test)]
mod tests;

/// Modulus of the LANES polynomial ring.
pub(crate) const LANES_QHAT: u64 = 67_112_897;
