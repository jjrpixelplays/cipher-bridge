//! The data race from broken/c2_race.rs, fixed with an atomic counter.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let hits = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..8 {
            // Shared borrow is fine: the atomic handles the syncing
            s.spawn(|| {
                for _ in 0..100_000 {
                    hits.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("hits = {}", hits.load(Ordering::Relaxed)); // always 800000
}
