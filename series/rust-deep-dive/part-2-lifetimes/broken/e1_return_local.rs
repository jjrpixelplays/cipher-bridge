// Does NOT compile: E0515. You can't return a reference to data
// that's freed when the function returns. Return an owned String.
fn greeting(name: &str) -> &str {
    let s = format!("hello, {name}");
    &s
}

fn main() {
    println!("{}", greeting("rust"));
}
