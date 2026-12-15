// Does NOT compile: "future cannot be sent between threads
// safely". An Rc held across .await makes the whole future !Send,
// and a multi-threaded executor's spawn requires Send.
use std::future::Future;
use std::rc::Rc;

fn spawn<F: Future<Output = ()> + Send + 'static>(_f: F) {}

async fn checkpoint() {}

fn main() {
    spawn(async {
        let counter = Rc::new(5);
        checkpoint().await; // `counter` is still alive here
        println!("{counter}");
    });
}
