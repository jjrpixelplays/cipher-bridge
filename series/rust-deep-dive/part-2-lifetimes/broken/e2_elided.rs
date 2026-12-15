// Does NOT compile: E0597. With the lifetime elided, the result is
// tied to &self (the Head), not to the input text. Write Option<&'a str>.
struct Head<'a> {
    host: &'a str,
}

impl<'a> Head<'a> {
    fn host(&self) -> &str {
        self.host
    }
}

fn main() {
    let input = String::from("example.com");
    let host;
    {
        let h = Head { host: &input };
        host = h.host();
    }
    println!("{host}");
}
