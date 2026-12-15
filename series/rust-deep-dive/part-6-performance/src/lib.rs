//! Three ways to write the same loop, and what the compiler makes of them.

/// Sum of squares of the even values: indexed loop.
#[inline(never)]
#[allow(clippy::needless_range_loop)] // on purpose: the C-style way
pub fn sum_sq_even_index(v: &[i32]) -> i64 {
    let mut total = 0i64;
    for i in 0..v.len() {
        let x = v[i] as i64; // bounds check (often removed, not always)
        if x % 2 == 0 {
            total += x * x;
        }
    }
    total
}

/// Same thing with iterators: no indexes, no bounds checks.
#[inline(never)]
pub fn sum_sq_even_iter(v: &[i32]) -> i64 {
    v.iter()
        .map(|&x| x as i64)
        .filter(|x| x % 2 == 0)
        .map(|x| x * x)
        .sum()
}

/// Branch-free, 8 independent accumulators: easy for the compiler to
/// turn into SIMD instructions.
#[inline(never)]
pub fn sum_sq_even_lanes(v: &[i32]) -> i64 {
    let mut acc = [0i64; 8];
    let chunks = v.chunks_exact(8);
    let tail = chunks.remainder();
    for c in chunks {
        for j in 0..8 {
            let x = c[j] as i64;
            let keep = (x & 1) ^ 1; // 1 if even, 0 if odd
            acc[j] += keep * x * x;
        }
    }
    acc.iter().sum::<i64>() + sum_sq_even_iter(tail)
}

/// Moving average over windows of 4 with array_windows (Rust 1.94+):
/// each window is a fixed-size array, so there are no bounds checks.
pub fn moving_avg4(v: &[f32]) -> Vec<f32> {
    v.array_windows::<4>()
        .map(|[a, b, c, d]| (a + b + c + d) / 4.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_versions_agree() {
        let v: Vec<i32> = (-1000..1003).collect(); // not a multiple of 8
        let expect = sum_sq_even_index(&v);
        assert_eq!(sum_sq_even_iter(&v), expect);
        assert_eq!(sum_sq_even_lanes(&v), expect);
        assert_eq!(sum_sq_even_lanes(&[2, 3]), 4); // tail only
    }

    #[test]
    fn moving_average() {
        assert_eq!(moving_avg4(&[1.0, 2.0, 3.0, 4.0, 5.0]), [2.5, 3.5]);
        assert!(moving_avg4(&[1.0, 2.0]).is_empty());
    }
}
