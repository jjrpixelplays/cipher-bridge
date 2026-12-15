// Does NOT compile: E0597. A thread may outlive `main`'s locals, so
// spawn needs 'static data. Move an owned value in, or use scoped threads.
use std::thread;

fn spawn_logger<T: std::fmt::Display + Send + 'static>(msg: T) {
    thread::spawn(move || println!("log: {msg}")).join().unwrap();
}

fn main() {
    let local = String::from("temporary");
    spawn_logger(&local);
}
