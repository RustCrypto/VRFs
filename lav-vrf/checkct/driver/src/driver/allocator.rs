//! The crate uses alloc, but the checked entry points need no heap. Leave an
//! undefined symbol so linking fails if an entry point starts using it.
use core::alloc::{GlobalAlloc, Layout};

struct NoHeap;

#[global_allocator]
static ALLOCATOR: NoHeap = NoHeap;

unsafe extern "C" {
    fn lav_checkct_unexpected_heap_use() -> !;
}

// SAFETY: neither operation returns. A reachable call prevents linking.
unsafe impl GlobalAlloc for NoHeap {
    unsafe fn alloc(&self, _: Layout) -> *mut u8 {
        unsafe { lav_checkct_unexpected_heap_use() }
    }

    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {
        unsafe { lav_checkct_unexpected_heap_use() }
    }
}
