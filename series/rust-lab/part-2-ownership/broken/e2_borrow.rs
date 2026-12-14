// Does NOT compile: E0502 (mutable borrow while a shared borrow lives)
fn main() {
    let mut scores = vec![10, 20, 30];
    let first = &scores[0]; // shared borrow into the vector
    scores.push(40); // push may move the buffer: `first` would dangle
    println!("{first}");
}
