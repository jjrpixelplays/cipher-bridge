// Does NOT compile: E0277. Rc's counter isn't thread-safe, so Rust
// refuses to send it to another thread. Use Arc instead.
use std::rc::Rc;
use std::thread;

fn main() {
    let config = Rc::new(String::from("prod"));
    let c = Rc::clone(&config);
    let h = thread::spawn(move || println!("{c}"));
    h.join().unwrap();
}
