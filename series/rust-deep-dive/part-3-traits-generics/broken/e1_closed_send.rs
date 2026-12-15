// Does NOT compile: E0599. `send` only exists on Conn<Open>.
use std::marker::PhantomData;

struct Closed;
struct Open;
struct Conn<S> {
    _s: PhantomData<S>,
}

impl Conn<Open> {
    fn send(&mut self, _msg: &str) {}
}

fn main() {
    let mut c: Conn<Closed> = Conn { _s: PhantomData };
    c.send("hello");
}
