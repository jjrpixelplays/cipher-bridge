//! Parse web access logs and flag suspicious requests.

/// Why a line could not be parsed.
#[derive(Debug, PartialEq)]
pub enum ParseError {
    NoRequest,
    BadStatus(String),
}

/// One request. `&'a str` borrows from the line: no copying.
#[derive(Debug, PartialEq)]
pub struct Entry<'a> {
    pub ip: &'a str,
    pub method: &'a str,
    pub path: &'a str,
    pub status: u16,
}

/// Parse one line in Apache/nginx "combined" format.
pub fn parse(line: &str) -> Result<Entry<'_>, ParseError> {
    let ip = line.split(' ').next().unwrap_or("");
    let (_, rest) = line.split_once('"').ok_or(ParseError::NoRequest)?;
    let (req, rest) =
        rest.split_once('"').ok_or(ParseError::NoRequest)?;
    let mut parts = req.split(' ');
    let method = parts.next().unwrap_or("");
    let path = parts.next().ok_or(ParseError::NoRequest)?;
    let code = rest.split_whitespace().next().unwrap_or("");
    let bad = || ParseError::BadStatus(code.to_string());
    let status = code.parse().map_err(|_| bad())?;
    Ok(Entry { ip, method, path, status })
}

/// A detection rule. Any type that implements this can be plugged in.
pub trait Rule {
    fn name(&self) -> &'static str;
    fn hit(&self, e: &Entry) -> bool;
}

/// Flags paths containing any of the given lowercase markers.
pub struct PathContains {
    pub name: &'static str,
    pub markers: &'static [&'static str],
}

impl Rule for PathContains {
    fn name(&self) -> &'static str {
        self.name
    }
    fn hit(&self, e: &Entry) -> bool {
        let p = e.path.to_ascii_lowercase();
        self.markers.iter().any(|m| p.contains(m))
    }
}

/// Flags server errors (5xx): often a sign that probing hit something.
pub struct ServerError;

impl Rule for ServerError {
    fn name(&self) -> &'static str {
        "server-error"
    }
    fn hit(&self, e: &Entry) -> bool {
        (500..600).contains(&e.status)
    }
}

/// The default rule set. `Box<dyn Rule>` lets different types share a Vec.
pub fn default_rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(PathContains {
            name: "path-traversal",
            markers: &["../", "..%2f", "%2e%2e"],
        }),
        Box::new(PathContains {
            name: "secret-files",
            markers: &["/.env", "/.git/", "wp-config", "id_rsa"],
        }),
        Box::new(PathContains {
            name: "sql-injection",
            markers: &[
                "'%20or",
                "%27%20or",
                "union%20select",
                "union+select",
            ],
        }),
        Box::new(ServerError),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: &str = r#"203.0.113.9 - - [14/Dec/2026:10:00:00 +0000] "GET /index.html HTTP/1.1" 200 512 "-" "curl/8.0""#;

    #[test]
    fn parses_a_combined_line() {
        let e = parse(OK).unwrap();
        assert_eq!(e.ip, "203.0.113.9");
        assert_eq!(
            (e.method, e.path, e.status),
            ("GET", "/index.html", 200)
        );
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(parse("not a log line"), Err(ParseError::NoRequest));
        let bad = r#"1.2.3.4 - - [x] "GET / HTTP/1.1" abc 1"#;
        assert_eq!(parse(bad), Err(ParseError::BadStatus("abc".into())));
    }

    #[test]
    fn rules_flag_attacks() {
        let line =
            OK.replace("/index.html", "/static/..%2F..%2Fetc/passwd");
        let e = parse(&line).unwrap();
        let hits: Vec<_> = default_rules()
            .iter()
            .filter(|r| r.hit(&e))
            .map(|r| r.name())
            .collect();
        assert_eq!(hits, ["path-traversal"]);
    }
}
