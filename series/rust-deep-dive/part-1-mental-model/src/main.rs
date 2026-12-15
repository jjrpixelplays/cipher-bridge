//! Print the size and alignment of common types on this machine.
use std::mem::{align_of, size_of};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::Arc;

#[allow(dead_code)] // only used as `dyn Shape` to measure pointers
trait Shape {
    fn area(&self) -> f64;
}

#[allow(dead_code)] // fields exist only to be measured
struct Mixed {
    a: u8,
    b: u32,
    c: u8,
}

#[allow(dead_code)]
#[repr(C)] // C layout: fields stay in declaration order
struct MixedC {
    a: u8,
    b: u32,
    c: u8,
}

macro_rules! show {
    ($($t:ty),+ $(,)?) => {$(
        println!("{:<24} size {:>2}  align {}",
            stringify!($t), size_of::<$t>(), align_of::<$t>());
    )+};
}

fn main() {
    println!("-- primitives and pointers");
    show!(u8, u32, u64, char, &u64, Box<u64>);
    println!("-- fat pointers: pointer + length or vtable");
    show!(&[u64], &str, Box<[u64]>, &dyn Shape, Box<dyn Shape>);
    println!("-- owning containers (the header lives on the stack)");
    show!(String, Vec<u64>, Rc<u64>, Arc<u64>);
    println!("-- niche optimisation: Option costs nothing here");
    show!(Option<&u64>, Option<Box<u64>>, Option<NonZeroU32>);
    println!("-- ...but not here: u32 has no spare bit pattern");
    show!(Option<u32>, Option<u64>);
    println!("-- struct layout: Rust may reorder fields, C may not");
    show!(Mixed, MixedC);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn niche_guarantees_hold() {
        // Documented guarantees in std's Option docs
        assert_eq!(size_of::<Option<&u64>>(), size_of::<&u64>());
        assert_eq!(size_of::<Option<Box<u64>>>(), size_of::<Box<u64>>());
        assert_eq!(size_of::<Option<NonZeroU32>>(), 4);
    }

    #[test]
    fn fat_pointers_are_two_words() {
        let w = size_of::<usize>();
        assert_eq!(size_of::<&[u8]>(), 2 * w);
        assert_eq!(size_of::<&dyn Shape>(), 2 * w);
    }

    #[test]
    fn repr_c_keeps_padding() {
        // u8 + 3 padding + u32 + u8 + 3 padding = 12
        assert_eq!(size_of::<MixedC>(), 12);
        assert!(size_of::<Mixed>() <= size_of::<MixedC>());
    }
}
