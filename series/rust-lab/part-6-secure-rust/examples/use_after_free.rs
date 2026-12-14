//! BUG on purpose: a raw pointer that outlives the Vec it points into.
//! Valgrind (or Miri) reports the invalid read.
fn dangling() -> *const u8 {
    #[allow(clippy::useless_vec)] // we want a heap allocation here
    let v = vec![7u8; 16];
    v.as_ptr() // `v` is freed when this function returns
}

fn main() {
    let p = dangling();
    let x = unsafe { *p }; // use after free: undefined behaviour
    println!("read {x}");
}
