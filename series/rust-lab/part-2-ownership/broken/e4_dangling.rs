// Does NOT compile: E0597 (borrowed value does not live long enough)
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let outer = String::from("a long string");
    let result;
    {
        let inner = String::from("short");
        result = longest(&outer, &inner);
    } // `inner` is freed here...
    println!("{result}"); // ...but `result` might still point at it
}
