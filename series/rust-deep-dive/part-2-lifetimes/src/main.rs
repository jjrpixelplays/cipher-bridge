//! The `'static` myth: T: 'static means "owns all its data",
//! not "lives for the whole program".
use std::thread;

fn spawn_logger<T: std::fmt::Display + Send + 'static>(msg: T) {
    // thread::spawn requires 'static: the thread may outlive the caller
    thread::spawn(move || println!("log: {msg}")).join().unwrap();
}

fn main() {
    let owned = String::from("an owned String is 'static");
    spawn_logger(owned); // OK: no borrowed data inside
    spawn_logger(42); // OK
    spawn_logger("a literal is &'static str"); // OK

    let local = String::from("temporary");
    // spawn_logger(&local); // E0597: `local` does not live long enough
    spawn_logger(local.clone()); // fix: give the thread its own copy

    let head = "GET / HTTP/1.1\r\nHost: cipher.bridge\r\n\r\n";
    let h = zerocopy::parse_head(head).expect("valid head");
    println!("host = {:?}", h.header("host"));
}
