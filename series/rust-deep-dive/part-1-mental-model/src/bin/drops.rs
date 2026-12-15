//! Deterministic destruction: values are dropped in reverse order
//! at the end of their scope. No finalizers, no GC timing.
use std::rc::{Rc, Weak};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        let _c = Noisy("c");
        println!("inner scope ends");
    } // c, then b: reverse declaration order
    let moved = Noisy("moved");
    take(moved); // dropped inside take(), not here
    println!("-- Rc and Weak");

    // Rc: shared ownership, freed when the last owner goes
    let shared = Rc::new(Noisy("shared"));
    let weak: Weak<Noisy> = Rc::downgrade(&shared);
    let second = Rc::clone(&shared);
    println!("strong = {}", Rc::strong_count(&shared)); // 2
    drop(shared);
    println!("still alive: {}", weak.upgrade().is_some()); // true
    drop(second); // last strong owner: "drop shared" prints now
    println!("still alive: {}", weak.upgrade().is_some()); // false
} // finally: a

fn take(n: Noisy) {
    println!("take got {}", n.0);
}
