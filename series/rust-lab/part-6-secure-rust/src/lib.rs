//! Safe wrappers around unsafe code, and a panic-safe guard.

/// First byte of a slice, using an unchecked read behind a real check.
pub fn first_byte(v: &[u8]) -> Option<u8> {
    if v.is_empty() {
        return None;
    }
    // SAFETY: the slice is non-empty, so index 0 is in bounds.
    Some(unsafe { *v.get_unchecked(0) })
}

/// Restores `*flag = false` when dropped, even during a panic.
struct ResetOnDrop<'a> {
    flag: &'a mut bool,
}

impl Drop for ResetOnDrop<'_> {
    fn drop(&mut self) {
        *self.flag = false;
    }
}

/// Run `f` with `busy` set to true. If `f` panics, the guard still
/// resets `busy`: the invariant can't be left broken.
pub fn with_busy<R>(busy: &mut bool, f: impl FnOnce() -> R) -> R {
    *busy = true;
    let _guard = ResetOnDrop { flag: busy };
    f() // the guard drops after this, on return OR on panic
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    #[test]
    fn first_byte_is_safe_on_empty_input() {
        assert_eq!(first_byte(&[]), None);
        assert_eq!(first_byte(b"rust"), Some(b'r'));
    }

    #[test]
    fn guard_restores_state_after_a_panic() {
        let mut busy = false;
        let result = catch_unwind(AssertUnwindSafe(|| {
            with_busy(&mut busy, || panic!("user code failed"))
        }));
        assert!(result.is_err());
        assert!(!busy, "busy must be reset even though f panicked");
    }

    #[test]
    fn guard_returns_the_value() {
        let mut busy = false;
        assert_eq!(with_busy(&mut busy, || 42), 42);
        assert!(!busy);
    }
}
