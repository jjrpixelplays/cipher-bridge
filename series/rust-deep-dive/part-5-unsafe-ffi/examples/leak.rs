//! BUG on purpose: a string handed to "C" is never given back.
//! into_raw() gives up ownership; only from_raw() can free it.
use std::ffi::CString;

fn main() {
    let p = CString::new("lost forever").unwrap().into_raw();
    println!("pointer {p:?} handed to C, never freed");
    // Missing: drop(unsafe { CString::from_raw(p) });
}
