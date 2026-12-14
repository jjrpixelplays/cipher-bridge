//! Input rules for a note. Plain Rust, no crates: unit-tested on its own.

pub const MAX_TITLE: usize = 100;
pub const MAX_BODY: usize = 4_000;
pub const MAX_NOTES: usize = 1_000;

/// Check a note before storing it. Returns a message for the client.
pub fn check(
    title: &str,
    body: &str,
    stored: usize,
) -> Result<(), String> {
    if stored >= MAX_NOTES {
        return Err(format!("store is full ({MAX_NOTES} notes)"));
    }
    let t = title.trim();
    if t.is_empty() || t.chars().count() > MAX_TITLE {
        return Err(format!("title must be 1-{MAX_TITLE} characters"));
    }
    if body.chars().count() > MAX_BODY {
        return Err(format!(
            "body must be at most {MAX_BODY} characters"
        ));
    }
    if t.chars()
        .chain(body.chars())
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err("control characters are not allowed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_normal_note() {
        assert!(
            check("Rust Lab", "Part 5\nis about the cloud", 0).is_ok()
        );
    }

    #[test]
    fn rejects_bad_input() {
        assert!(check("   ", "x", 0).is_err());
        assert!(check(&"t".repeat(101), "x", 0).is_err());
        assert!(check("ok", &"b".repeat(4_001), 0).is_err());
        assert!(check("ok", "bell\u{7}", 0).is_err());
        assert!(check("ok", "x", MAX_NOTES).is_err());
    }

    #[test]
    fn counts_characters_not_bytes() {
        // 100 two-byte characters is still a valid title
        assert!(check(&"é".repeat(100), "", 0).is_ok());
    }
}
