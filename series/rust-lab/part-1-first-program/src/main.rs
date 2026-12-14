use std::{
    env, fs,
    io::{self, Read},
    process,
};

fn main() {
    // Read the file named on the command line, or stdin if none
    let text = match env::args().nth(1) {
        Some(path) => fs::read_to_string(&path).unwrap_or_else(|e| {
            eprintln!("wcr: {path}: {e}");
            process::exit(1);
        }),
        None => {
            let mut s = String::new();
            io::stdin().read_to_string(&mut s).expect("read stdin");
            s
        }
    };
    let c = wcr::count(&text);
    println!("{:>8} {:>8} {:>8}", c.lines, c.words, c.bytes);
}
