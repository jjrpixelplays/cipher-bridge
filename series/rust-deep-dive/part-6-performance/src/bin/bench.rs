//! Time each version on 20 million integers: best of 7 runs.
use perf_lab::*;
use std::hint::black_box;
use std::time::{Duration, Instant};

type SumFn = fn(&[i32]) -> i64;

fn best_of(f: SumFn, v: &[i32]) -> (i64, Duration) {
    let mut best = Duration::MAX;
    let mut out = 0;
    for _ in 0..7 {
        let t = Instant::now();
        out = black_box(f(black_box(v)));
        best = best.min(t.elapsed());
    }
    (out, best)
}

fn main() {
    // Pseudo-random but repeatable data (xorshift), so branches are
    // unpredictable for the indexed and iterator versions.
    let mut s = 0x2545_f491u32;
    let v: Vec<i32> = (0..20_000_000)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s % 20_000) as i32
        })
        .collect();
    let fns: [(&str, SumFn); 3] = [
        ("indexed loop", sum_sq_even_index),
        ("iterator", sum_sq_even_iter),
        ("8 lanes", sum_sq_even_lanes),
    ];
    let mut first = None;
    for (name, f) in fns {
        let (r, t) = best_of(f, &v);
        assert_eq!(*first.get_or_insert(r), r, "results must match");
        println!("{name:<13} {:>7.2} ms", t.as_secs_f64() * 1e3);
    }
}
