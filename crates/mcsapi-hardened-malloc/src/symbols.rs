//! Which allocator the process's symbols bind to, checked before `main`.

use core::ffi::{c_char, c_int, c_void};
use core::ptr;

/// Where the process's allocator symbols bind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    /// Every symbol [`HardenedMalloc`](crate::HardenedMalloc) calls resolves
    /// into the object that defines `malloc_object_size`, which only
    /// `hardened_malloc` exports.
    Hardened,
    /// At least one resolves elsewhere: another allocator was preloaded
    /// ahead of `hardened_malloc`, so the Rust heap would mix two allocators.
    Mixed,
    /// `hardened_malloc` is not loaded at all. A program that links this crate
    /// but never calls into it gets this: the linker drops a library nothing
    /// references.
    Absent,
}

/// glibc's `Dl_info`: which loaded object an address is in, and which symbol.
#[repr(C)]
struct DlInfo {
    file: *const c_char,
    base: *mut c_void,
    symbol: *const c_char,
    address: *mut c_void,
}

unsafe extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dladdr(addr: *const c_void, info: *mut DlInfo) -> c_int;
    fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    fn abort() -> !;
}

/// glibc's `RTLD_DEFAULT`: look a symbol up in the global scope, the way the
/// calls above are bound.
const RTLD_DEFAULT: *mut c_void = ptr::null_mut();

fn object_of(symbol: &core::ffi::CStr) -> *mut c_void {
    let mut info = DlInfo {
        file: ptr::null(),
        base: ptr::null_mut(),
        symbol: ptr::null(),
        address: ptr::null_mut(),
    };
    unsafe {
        let addr = dlsym(RTLD_DEFAULT, symbol.as_ptr());
        if addr.is_null() || dladdr(addr, &raw mut info) == 0 {
            return ptr::null_mut();
        }
    }
    info.base
}

/// Checks where `malloc` and the rest bind in this process.
#[must_use]
pub fn binding() -> Binding {
    let hardened = object_of(c"malloc_object_size");
    let all = [
        c"malloc",
        c"calloc",
        c"realloc",
        c"posix_memalign",
        c"free",
        c"free_sized",
    ];
    if hardened.is_null() {
        Binding::Absent
    } else if all.iter().all(|s| object_of(s) == hardened) {
        Binding::Hardened
    } else {
        Binding::Mixed
    }
}

/// Runs [`binding`] before `main` in every program that links this crate, and
/// aborts if it is [`Binding::Mixed`]: a heap split between two allocators
/// crashes later, somewhere unrelated, and silently loses the hardening until
/// then. `LD_PRELOAD` of another allocator (jemalloc, a leak checker) is how a
/// process gets there. [`Binding::Absent`] is fine: nothing calls in.
extern "C" fn check_binding() {
    if binding() == Binding::Mixed {
        const MSG: &[u8] = b"mcsapi-hardened-malloc: malloc does not bind to hardened_malloc \
            (another allocator is preloaded ahead of it); refusing to run with two heaps\n";
        unsafe {
            write(2, MSG.as_ptr().cast(), MSG.len());
            abort();
        }
    }
}

#[used]
#[unsafe(link_section = ".init_array")]
static CHECK_BINDING: extern "C" fn() = check_binding;
