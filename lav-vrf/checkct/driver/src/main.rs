#![no_std]
#![no_main]

#[cfg(ctverify_wasmcop)]
extern crate ctverify_macros as checkct_macros;
#[cfg(ctverify_wasmcop)]
checkct_macros::wasmcop!();

mod driver;
#[cfg(not(ctverify_wasmcop))]
mod rng;

#[cfg(not(ctverify_wasmcop))]
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    panic!()
}

#[cfg(not(ctverify_wasmcop))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    __checkct_panic()
}

/// The analysis of a path stops when it reaches this function.
#[cfg(not(ctverify_wasmcop))]
#[expect(clippy::empty_loop)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn __checkct_panic() -> ! {
    loop {}
}
