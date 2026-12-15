//! Static vs dynamic dispatch over 10 million shapes.
use std::hint::black_box;
use std::time::Instant;
use typestate::shapes::{Shape, Square, total_dyn, total_static};

fn main() {
    let n = 10_000_000;
    let stat: Vec<Square> =
        (0..n).map(|i| Square(i as f64 % 7.0)).collect();
    let dynv: Vec<Box<dyn Shape>> = (0..n)
        .map(|i| Box::new(Square(i as f64 % 7.0)) as Box<dyn Shape>)
        .collect();
    for round in 1..=3 {
        let t = Instant::now();
        let a = total_static(black_box(&stat));
        let ts = t.elapsed();
        let t = Instant::now();
        let b = total_dyn(black_box(&dynv));
        let td = t.elapsed();
        assert_eq!(a, b);
        println!("round {round}: static {ts:.1?}  dyn {td:.1?}");
    }
}
