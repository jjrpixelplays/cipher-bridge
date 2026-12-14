use std::time::Instant;
use std::{env, path::Path, thread};

fn main() -> std::io::Result<()> {
    let mut args = env::args().skip(1);
    let root = args.next().unwrap_or_else(|| ".".into());
    // Default: one worker per CPU core
    let workers =
        args.next().and_then(|n| n.parse().ok()).unwrap_or_else(|| {
            thread::available_parallelism().map_or(4, |n| n.get())
        });

    let start = Instant::now();
    let files = dupfind::walk(Path::new(&root))?;
    let count = files.len();
    let results = dupfind::hash_all(files, workers);
    for (path, r) in &results {
        if let Err(e) = r {
            eprintln!("skipped {}: {e}", path.display());
        }
    }
    let dups = dupfind::duplicates(&results);
    for (digest, paths) in &dups {
        println!("{}  ({} copies)", &digest[..16], paths.len());
        for p in paths {
            println!("    {}", p.display());
        }
    }
    eprintln!(
        "{count} files, {} duplicate groups, {workers} threads, {:.2?}",
        dups.len(),
        start.elapsed()
    );
    Ok(())
}
