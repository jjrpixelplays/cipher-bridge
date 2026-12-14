// Does NOT compile: E0502. Java throws ConcurrentModificationException
// at runtime; Rust rejects it before the program ever runs.
fn main() {
    let mut users = vec!["ana", "bob", "eve"];
    for u in &users {
        if *u == "eve" {
            users.push("mallory");
        }
    }
}
