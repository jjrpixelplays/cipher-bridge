//! FFI in both directions, with safe wrappers around every unsafe call.
pub mod export;

use std::ffi::{CStr, CString, NulError, c_char, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};

// Edition 2024: extern blocks must be marked `unsafe`. Rust can't
// check these signatures: they MUST match the C header exactly.
unsafe extern "C" {
    fn cb_checksum(data: *const u8, len: usize) -> u32;
    fn cb_for_each(
        xs: *const i32,
        n: usize,
        cb: extern "C" fn(i32, *mut c_void),
        ctx: *mut c_void,
    );
    fn cb_greet(name: *const c_char) -> *mut c_char;
    fn cb_free(p: *mut c_char);
}

/// FNV-1a checksum computed by the C library.
pub fn checksum(data: &[u8]) -> u32 {
    // SAFETY: pointer and length come from one valid slice; C only
    // reads `len` bytes and keeps no pointer after returning.
    unsafe { cb_checksum(data.as_ptr(), data.len()) }
}

/// Call a Rust closure from C for each element.
pub fn for_each<F: FnMut(i32)>(xs: &[i32], mut f: F) {
    // A plain `extern "C" fn` that C can call. It finds the closure
    // again through the opaque context pointer.
    extern "C" fn trampoline<G: FnMut(i32)>(x: i32, ctx: *mut c_void) {
        // SAFETY: ctx is the &mut G (= F) we pass below, alive for the call.
        let f = unsafe { &mut *(ctx as *mut G) };
        // Never let a panic unwind into C: catch it, then abort.
        if catch_unwind(AssertUnwindSafe(|| f(x))).is_err() {
            std::process::abort();
        }
    }
    let ctx = &mut f as *mut F as *mut c_void;
    // SAFETY: valid slice; trampoline::<F> matches the C callback
    // type; ctx points at `f`, which outlives this call.
    unsafe { cb_for_each(xs.as_ptr(), xs.len(), trampoline::<F>, ctx) }
}

/// Ask C to build a greeting. Interior NUL bytes are rejected.
pub fn greet(name: &str) -> Result<String, NulError> {
    let c_name = CString::new(name)?; // adds the trailing NUL
    // SAFETY: c_name is a valid NUL-terminated string for the call.
    let p = unsafe { cb_greet(c_name.as_ptr()) };
    assert!(!p.is_null(), "C ran out of memory");
    // SAFETY: p is a valid C string from cb_greet; we copy it into a
    // Rust String, then free it with the matching C deallocator.
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    // SAFETY: p came from cb_greet and is freed exactly once.
    unsafe { cb_free(p) };
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv1a(data: &[u8]) -> u32 {
        data.iter().fold(2166136261u32, |h, b| {
            (h ^ *b as u32).wrapping_mul(16777619)
        })
    }

    #[test]
    fn c_checksum_matches_rust() {
        for s in ["", "a", "Cipher Bridge", "rust deep dive"] {
            assert_eq!(checksum(s.as_bytes()), fnv1a(s.as_bytes()));
        }
        assert_eq!(checksum(b"a"), 0xe40c292c); // published test vector
    }

    #[test]
    fn closures_called_from_c() {
        let mut total = 0;
        for_each(&[1, 2, 3, 4], |x| total += x * 10);
        assert_eq!(total, 100);
    }

    #[test]
    fn strings_cross_the_boundary() {
        assert_eq!(greet("rust").unwrap(), "hello, rust");
        assert!(greet("bad\0name").is_err()); // C would truncate it
    }
}
