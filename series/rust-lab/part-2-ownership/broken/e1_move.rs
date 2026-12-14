// Does NOT compile: E0382 (use of a moved value)
fn main() {
    let name = String::from("Cipher Bridge");
    let owner = name; // ownership moves to `owner`
    println!("{name}"); // `name` no longer owns anything
    println!("{owner}");
}
