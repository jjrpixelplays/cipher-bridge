/// Line, word and byte counts for a piece of text.
#[derive(Debug, PartialEq)]
pub struct Counts {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

/// Count lines, whitespace-separated words and UTF-8 bytes.
pub fn count(text: &str) -> Counts {
    Counts {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        bytes: text.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_simple_text() {
        let c = count("hello rust\nfrom cipher bridge\n");
        assert_eq!(c, Counts { lines: 2, words: 5, bytes: 30 });
    }

    #[test]
    fn empty_input_is_all_zero() {
        assert_eq!(count(""), Counts { lines: 0, words: 0, bytes: 0 });
    }

    #[test]
    fn bytes_are_utf8_bytes_not_chars() {
        // "é" is one character but two bytes in UTF-8
        assert_eq!(count("café").bytes, 5);
    }
}
