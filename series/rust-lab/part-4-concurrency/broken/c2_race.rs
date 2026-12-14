// Does NOT compile: E0499. Two threads writing one counter is a data
// race. Fix it with an AtomicUsize or a Mutex.
use std::thread;

fn main() {
    let mut hits = 0;
    thread::scope(|s| {
        s.spawn(|| hits += 1);
        s.spawn(|| hits += 1);
    });
    println!("{hits}");
}
