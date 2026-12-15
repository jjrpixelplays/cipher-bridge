//! A lending iterator with a GAT (generic associated type).
//! std's Iterator can't hand out overlapping &mut borrows of its own
//! buffer; a GAT lets each item borrow from the iterator itself.
pub trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

/// Overlapping mutable windows: [0..n], [1..n+1], ...
pub struct WindowsMut<'s, T> {
    slice: &'s mut [T],
    size: usize,
    start: usize,
}

impl<'s, T> WindowsMut<'s, T> {
    pub fn new(slice: &'s mut [T], size: usize) -> Self {
        assert!(size > 0, "window size must be at least 1");
        WindowsMut { slice, size, start: 0 }
    }
}

impl<'s, T> LendingIterator for WindowsMut<'s, T> {
    type Item<'a>
        = &'a mut [T]
    where
        Self: 'a;

    fn next(&mut self) -> Option<&mut [T]> {
        let w = self.slice.get_mut(self.start..self.start + self.size)?;
        self.start += 1;
        Some(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_sum_in_place() {
        let mut v = [1, 2, 3, 4];
        let mut it = WindowsMut::new(&mut v, 2);
        while let Some(w) = it.next() {
            w[1] += w[0]; // each window sees the previous write
        }
        assert_eq!(v, [1, 3, 6, 10]);
    }
}
