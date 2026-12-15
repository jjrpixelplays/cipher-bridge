//! BUG on purpose: reading memory that was never initialised.
use std::hint::black_box;
use std::mem::MaybeUninit;

fn main() {
    let buf: Box<MaybeUninit<[u8; 16]>> = Box::new_uninit();
    // UB: we never wrote to buf, but we claim it's initialised
    let bytes = unsafe { buf.assume_init() };
    if black_box(bytes[0]) == 7 {
        println!("seven");
    } else {
        println!("not seven (but it could be anything)");
    }
}
