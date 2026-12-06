const LAV_L: usize = 40;

pub mod lav;
pub mod lav_sampler;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod x86;
