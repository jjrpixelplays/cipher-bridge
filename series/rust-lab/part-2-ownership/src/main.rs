//! The four broken examples in `broken/`, each fixed the Rust way.

// Borrow instead of taking ownership: the caller keeps its String
fn shout(name: &str) -> String {
    name.to_uppercase()
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    // 1. Moves: clone when you really need two owners, or borrow
    let name = String::from("Cipher Bridge");
    let copy = name.clone(); // explicit, visible cost
    println!("{} / {} / {}", shout(&name), name, copy);

    // 2. Borrows: copy the value out before mutating the vector
    let mut scores = vec![10, 20, 30];
    let first = scores[0]; // i32 is Copy: no borrow is kept
    scores.push(40);
    println!("first = {first}, all = {scores:?}");

    // 3. Iterate, collect the changes, then apply them
    let mut users = vec!["ana", "bob", "eve"];
    let extra: Vec<&str> = users
        .iter()
        .filter(|u| **u == "eve")
        .map(|_| "mallory")
        .collect();
    users.extend(extra);
    println!("users = {users:?}");

    // 4. Lifetimes: keep both strings alive as long as the result
    let outer = String::from("a long string");
    let inner = String::from("short");
    let result = longest(&outer, &inner);
    println!("longest = {result}");
}
