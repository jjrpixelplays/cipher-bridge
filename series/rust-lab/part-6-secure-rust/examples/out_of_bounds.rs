//! BUG on purpose: an unchecked read past the end of a slice.
//! Debug builds catch it at runtime: "unsafe precondition(s) violated".
fn main() {
    let v = [1u8, 2, 3];
    let i = std::env::args().count() + 9; // 10: out of bounds
    let x = unsafe { *v.get_unchecked(i) }; // undefined behaviour
    println!("read {x}");
}
