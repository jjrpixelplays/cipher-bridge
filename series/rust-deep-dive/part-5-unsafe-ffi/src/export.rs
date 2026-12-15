//! Rust functions exported for C callers. See include/ffi_lab.h.
use std::ffi::{CStr, CString, c_char};

/// Plain values cross the boundary as-is.
#[unsafe(no_mangle)] // edition 2024: no_mangle is an unsafe attribute
pub extern "C" fn rd_add(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

/// Count words in a C string. Returns -1 for NULL or invalid UTF-8.
///
/// # Safety
/// `s` must be NULL or point to a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rd_word_count(s: *const c_char) -> i64 {
    if s.is_null() {
        return -1;
    }
    // SAFETY: the caller promises a valid NUL-terminated string.
    let c = unsafe { CStr::from_ptr(s) };
    match c.to_str() {
        Ok(text) => text.split_whitespace().count() as i64,
        Err(_) => -1,
    }
}

/// A Rust-allocated string for C. Free it with rd_string_free,
/// never with C's free(): different allocators.
#[unsafe(no_mangle)]
pub extern "C" fn rd_version() -> *mut c_char {
    let v = format!("ffi_lab {}", env!("CARGO_PKG_VERSION"));
    CString::new(v).expect("no NUL in version").into_raw()
}

/// # Safety
/// `p` must come from rd_version (or be NULL), and be freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rd_string_free(p: *mut c_char) {
    if !p.is_null() {
        // SAFETY: p came from CString::into_raw in rd_version.
        drop(unsafe { CString::from_raw(p) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_work_from_rust_too() {
        assert_eq!(rd_add(i32::MAX, 1), i32::MIN); // wraps, never UB
        let s = CString::new("one two  three").unwrap();
        // SAFETY: s is a valid C string.
        assert_eq!(unsafe { rd_word_count(s.as_ptr()) }, 3);
        // SAFETY: NULL is explicitly allowed.
        assert_eq!(unsafe { rd_word_count(std::ptr::null()) }, -1);
        let v = rd_version();
        // SAFETY: v came from rd_version and is freed once.
        unsafe { rd_string_free(v) };
    }
}
