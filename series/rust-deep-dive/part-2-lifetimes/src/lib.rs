//! Zero-copy parsing of an HTTP/1.1 request head.
use std::borrow::Cow;

/// A parsed request head. Every &str points into the input buffer.
#[derive(Debug, PartialEq)]
pub struct Head<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub headers: Vec<(&'a str, &'a str)>,
}

#[derive(Debug, PartialEq)]
pub enum HeadError {
    Empty,
    BadRequestLine,
    BadHeader(usize), // 1-based line number
}

/// Parse "METHOD PATH VERSION\r\nName: value\r\n...\r\n\r\n".
pub fn parse_head(input: &str) -> Result<Head<'_>, HeadError> {
    let mut lines = input.split("\r\n");
    let first = lines.next().filter(|l| !l.is_empty());
    let first = first.ok_or(HeadError::Empty)?;
    let mut p = first.split(' ');
    let (Some(method), Some(path), Some(_), None) =
        (p.next(), p.next(), p.next(), p.next())
    else {
        return Err(HeadError::BadRequestLine);
    };
    let mut headers = Vec::new();
    for (i, line) in lines.enumerate() {
        if line.is_empty() {
            break; // blank line: end of the head
        }
        let (k, v) =
            line.split_once(':').ok_or(HeadError::BadHeader(i + 2))?;
        headers.push((k.trim(), v.trim()));
    }
    Ok(Head { method, path, headers })
}

impl<'a> Head<'a> {
    /// Case-insensitive lookup. The result borrows from the INPUT ('a),
    /// not from `self`, so it can outlive this Head.
    pub fn header(&self, name: &str) -> Option<&'a str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| *v)
    }
}

/// The same head with owned Strings: what most languages do for you.
#[derive(Debug, PartialEq)]
pub struct OwnedHead {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
}

impl From<&Head<'_>> for OwnedHead {
    fn from(h: &Head<'_>) -> Self {
        OwnedHead {
            method: h.method.to_string(),
            path: h.path.to_string(),
            headers: h
                .headers
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }
}

/// Decode %XX escapes. Borrows when there's nothing to decode (the
/// common case) and allocates only when it must.
pub fn percent_decode(s: &str) -> Cow<'_, str> {
    if !s.contains('%') {
        return Cow::Borrowed(s);
    }
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push(h << 4 | l);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    Cow::Owned(String::from_utf8_lossy(&out).into_owned())
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQ: &str = "GET /a%20b HTTP/1.1\r\nHost: example.com\r\n\
                       X-Trace: 42\r\n\r\nbody ignored";

    #[test]
    fn parses_without_copying() {
        let h = parse_head(REQ).unwrap();
        assert_eq!((h.method, h.path), ("GET", "/a%20b"));
        // Same address: the slice points INTO the input buffer
        let host = h.header("host").unwrap();
        assert!(REQ.as_bytes().as_ptr_range().contains(&host.as_ptr()));
    }

    #[test]
    fn header_outlives_the_head() {
        let host;
        {
            let h = parse_head(REQ).unwrap();
            host = h.header("HOST").unwrap(); // borrows REQ, not h
        } // h is dropped here...
        assert_eq!(host, "example.com"); // ...host is still valid
    }

    #[test]
    fn errors_are_precise() {
        assert_eq!(parse_head(""), Err(HeadError::Empty));
        assert_eq!(
            parse_head("GET /\r\n"),
            Err(HeadError::BadRequestLine)
        );
        let bad = "GET / HTTP/1.1\r\nHost example.com\r\n\r\n";
        assert_eq!(parse_head(bad), Err(HeadError::BadHeader(2)));
    }

    #[test]
    fn cow_borrows_unless_it_must_allocate() {
        assert!(matches!(percent_decode("/plain"), Cow::Borrowed(_)));
        let d = percent_decode("/a%20b%2Fc");
        assert!(matches!(d, Cow::Owned(_)));
        assert_eq!(d, "/a b/c");
        assert_eq!(percent_decode("100%"), "100%"); // stray % kept
        assert_eq!(percent_decode("%zz"), "%zz"); // bad hex kept
    }
}
