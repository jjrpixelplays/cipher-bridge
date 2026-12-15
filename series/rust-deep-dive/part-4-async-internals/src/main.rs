use mini_exec::{Executor, block_on, sleep, yield_now};
use std::time::{Duration, Instant};

async fn worker(name: &'static str) {
    for i in 1..=3 {
        println!("  {name} step {i}");
        yield_now().await; // a suspension point
    }
}

fn main() {
    println!("1. Cooperative scheduling:");
    let ex = Executor::default();
    ex.spawn(worker("A"));
    ex.spawn(worker("B"));
    ex.run();

    println!("2. Async sleep: 3 x 200 ms, overlapped");
    let t = Instant::now();
    let ex = Executor::default();
    for _ in 0..3 {
        ex.spawn(async { sleep(Duration::from_millis(200)).await });
    }
    ex.run();
    println!("  took {:.0?}", t.elapsed());

    println!("3. Blocking sleep inside async: 3 x 200 ms, serial");
    let t = Instant::now();
    let ex = Executor::default();
    for _ in 0..3 {
        // BUG on purpose: blocks the only executor thread
        ex.spawn(async {
            std::thread::sleep(Duration::from_millis(200))
        });
    }
    ex.run();
    println!("  took {:.0?}", t.elapsed());

    println!("4. A future is a state machine:");
    let fut = async {
        let buf = [0u8; 1024]; // lives across the .await below
        yield_now().await;
        buf.len()
    };
    println!("  size_of_val(&fut) = {} bytes", size_of_val(&fut));
    println!("  result = {}", block_on(fut));
}
