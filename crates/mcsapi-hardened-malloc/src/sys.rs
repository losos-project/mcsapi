//! The C interface `libhardened_malloc.so` exports, from upstream's
//! `include/h_malloc.h`.
//!
//! The library exports the standard names, not `h_`-prefixed ones (that
//! prefix exists only for builds that define `H_MALLOC_PREFIX`), so these
//! bind to whichever object comes first in the process's symbol scope. The
//! link order makes that `hardened_malloc`, and [`binding`](crate::binding) checks it.

use core::ffi::{c_int, c_void};

unsafe extern "C" {
    /// `size` bytes with any contents, or null.
    pub fn malloc(size: usize) -> *mut c_void;
    /// `nmemb` times `size` bytes, all zero, or null.
    pub fn calloc(nmemb: usize, size: usize) -> *mut c_void;
    /// Moves `ptr` to an allocation of `size` bytes, or returns null and keeps
    /// it.
    pub fn realloc(ptr: *mut c_void, size: usize) -> *mut c_void;
    /// `size` bytes at a multiple of `alignment`, or null.
    pub fn aligned_alloc(alignment: usize, size: usize) -> *mut c_void;
    /// Stores `size` bytes at a multiple of `alignment` in `memptr`, and
    /// returns zero or an error number.
    pub fn posix_memalign(memptr: *mut *mut c_void, alignment: usize, size: usize) -> c_int;
    /// Frees `ptr`, which may be null.
    pub fn free(ptr: *mut c_void);

    /// Frees `ptr`, aborting unless `expected_size` falls in the size
    /// class `ptr` was allocated from (C23 `free_sized`).
    pub fn free_sized(ptr: *mut c_void, expected_size: usize);

    /// The bytes that `ptr` has room for.
    pub fn malloc_usable_size(ptr: *mut c_void) -> usize;
    /// The bytes left from `ptr` to the end of its allocation, or
    /// `usize::MAX` when `hardened_malloc` cannot tell. Checks the
    /// allocator's metadata, so it can abort on a corrupted heap.
    pub fn malloc_object_size(ptr: *const c_void) -> usize;
    /// [`malloc_object_size`] without the metadata checks.
    pub fn malloc_object_size_fast(ptr: *const c_void) -> usize;

    /// Returns freed slabs and quarantined regions to the kernel.
    pub fn malloc_trim(pad: usize) -> c_int;
    /// Only `M_PURGE` does anything; it is `malloc_trim` plus the
    /// thread caches.
    pub fn mallopt(param: c_int, value: c_int) -> c_int;
}

/// `mallopt`'s purge request, from `h_malloc.h`.
pub const M_PURGE: c_int = -101;
