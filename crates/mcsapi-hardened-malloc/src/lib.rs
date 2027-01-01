//! GrapheneOS's [hardened_malloc] as the Rust global allocator.
//!
//! ```
//! use mcsapi_hardened_malloc::HardenedMalloc;
//!
//! #[global_allocator]
//! static GLOBAL: HardenedMalloc = HardenedMalloc;
//!
//! fn main() {
//!     assert_eq!(mcsapi_hardened_malloc::binding(), mcsapi_hardened_malloc::Binding::Hardened);
//! }
//! ```
//!
//! The crate links the system's `libhardened_malloc.so` and builds no copy of
//! its own, so a process that the preload file already puts it in (LosOS
//! names this same library in `/etc/ld-nix.so.preload`) keeps one heap. A
//! process it is not preloaded into still gets it, for C libraries too: the
//! link puts it ahead of libc, so their `malloc` binds to it as well.
//!
//! Over std's [`System`], which would reach the same `malloc` by then,
//! [`HardenedMalloc`] adds sized deallocation. Rust knows every allocation's
//! size when it frees it, and this passes it to `hardened_malloc`'s
//! `free_sized`, which aborts when it does not match the size class it
//! allocated from. A double
//! free or a free of the wrong pointer is caught by `hardened_malloc` either way;
//! a free with a corrupted length is only caught this way.
//!
//! [`sys`] is the raw C interface, for callers that need `malloc_object_size`
//! or `malloc_trim`.
//!
//! `hardened_malloc` needs a 64-bit target and, by default, a 48-bit address
//! space: it reserves 32 GiB per size class per arena up front.
//!
//! [hardened_malloc]: https://github.com/GrapheneOS/hardened_malloc
//! [`System`]: https://doc.rust-lang.org/std/alloc/struct.System.html

#![deny(missing_docs, unsafe_op_in_unsafe_fn)]
#![no_std]

#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
compile_error!("hardened_malloc supports 64-bit Linux only");

use core::alloc::{GlobalAlloc, Layout};
use core::ptr;

mod symbols;
pub mod sys;

pub use symbols::{Binding, binding};

/// `hardened_malloc`'s `min_align` (`h_malloc.c`): every size class is a multiple
/// of 16, so `malloc` covers any alignment up to it.
const MIN_ALIGN: usize = 16;

/// `hardened_malloc` as a [`GlobalAlloc`].
///
/// Allocations aligned to 16 bytes or less go through `malloc`, `calloc` and
/// `realloc` and are freed with `free_sized`. Larger alignments go through
/// `posix_memalign` and plain `free`: `hardened_malloc` moves those to a bigger
/// size class than their length, which `free_sized` would reject.
#[derive(Clone, Copy, Debug, Default)]
pub struct HardenedMalloc;

unsafe impl GlobalAlloc for HardenedMalloc {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.align() <= MIN_ALIGN {
            unsafe { sys::malloc(layout.size()).cast() }
        } else {
            unsafe { aligned(layout) }
        }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if layout.align() <= MIN_ALIGN {
            // calloc knows fresh slots are already zero (hardened_malloc
            // zeroes on free) and skips the memset for them.
            unsafe { sys::calloc(1, layout.size()).cast() }
        } else {
            let p = unsafe { aligned(layout) };
            if !p.is_null() {
                unsafe { ptr::write_bytes(p, 0, layout.size()) };
            }
            p
        }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if layout.align() <= MIN_ALIGN {
            unsafe { sys::free_sized(ptr.cast(), layout.size()) }
        } else {
            unsafe { sys::free(ptr.cast()) }
        }
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if layout.align() <= MIN_ALIGN {
            // The block's size class follows new_size, which is what Rust
            // passes to dealloc from now on.
            return unsafe { sys::realloc(ptr.cast(), new_size).cast() };
        }
        // C has no aligned realloc.
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        let new = unsafe { self.alloc(new_layout) };
        if !new.is_null() {
            unsafe {
                ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
                self.dealloc(ptr, layout);
            }
        }
        new
    }
}

unsafe fn aligned(layout: Layout) -> *mut u8 {
    let mut p = ptr::null_mut();
    // posix_memalign rather than aligned_alloc: it takes any power of two
    // from the pointer size up, and Layout guarantees a power of two.
    let align = layout.align().max(size_of::<usize>());
    match unsafe { sys::posix_memalign(&raw mut p, align, layout.size()) } {
        0 => p.cast(),
        _ => ptr::null_mut(),
    }
}
