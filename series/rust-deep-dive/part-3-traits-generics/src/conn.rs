//! Typestate: the connection's state is part of its TYPE, so calling
//! `send` on a closed connection is a compile error, not a runtime one.
use std::marker::PhantomData;

mod sealed {
    pub trait Sealed {}
}

/// Only this module can add states: outside crates can't implement it.
pub trait State: sealed::Sealed {}

pub struct Closed;
pub struct Open;
impl sealed::Sealed for Closed {}
impl sealed::Sealed for Open {}
impl State for Closed {}
impl State for Open {}

pub struct Conn<S: State> {
    addr: String,
    sent: Vec<String>,
    _state: PhantomData<S>, // zero-sized: costs nothing at runtime
}

impl Conn<Closed> {
    pub fn new(addr: &str) -> Self {
        Conn { addr: addr.into(), sent: Vec::new(), _state: PhantomData }
    }
    /// Consumes the closed connection and returns an open one.
    pub fn open(self) -> Conn<Open> {
        Conn { addr: self.addr, sent: self.sent, _state: PhantomData }
    }
}

impl Conn<Open> {
    pub fn send(&mut self, msg: &str) {
        self.sent.push(msg.to_string());
    }
    pub fn close(self) -> Conn<Closed> {
        Conn { addr: self.addr, sent: self.sent, _state: PhantomData }
    }
}

impl<S: State> Conn<S> {
    pub fn addr(&self) -> &str {
        &self.addr
    }
    pub fn sent(&self) -> &[String] {
        &self.sent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_send_close() {
        let mut c = Conn::new("db:5432").open();
        c.send("PING");
        let c = c.close();
        assert_eq!(c.sent(), ["PING"]);
        assert_eq!(c.addr(), "db:5432");
        // The state marker is free:
        assert_eq!(
            std::mem::size_of::<Conn<Open>>(),
            std::mem::size_of::<Conn<Closed>>()
        );
    }
}
