//! Borrowed vs owned parsing of 1,000,000 request heads.
use std::hint::black_box;
use std::time::Instant;
use zerocopy::{OwnedHead, parse_head};

fn main() {
    let reqs: Vec<String> = (0..1_000_000)
        .map(|i| {
            format!(
                "GET /item/{i} HTTP/1.1\r\nHost: shop.example\r\n\
                 User-Agent: bench/1.0\r\nAccept: */*\r\n\
                 X-Request-Id: {i}\r\n\r\n"
            )
        })
        .collect();

    for round in 1..=3 {
        let t = Instant::now();
        let mut n = 0;
        for r in &reqs {
            let h = parse_head(r).unwrap();
            n += black_box(&h).headers.len();
        }
        let borrowed = t.elapsed();

        let t = Instant::now();
        let mut m = 0;
        for r in &reqs {
            let h = OwnedHead::from(&parse_head(r).unwrap());
            m += black_box(&h).headers.len();
        }
        let owned = t.elapsed();
        assert_eq!(n, m);
        println!(
            "round {round}: borrowed {borrowed:.0?}  owned {owned:.0?}"
        );
    }
}
