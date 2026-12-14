//! Find duplicate files by hashing them on several threads at once.
pub mod sha256;

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// Every regular file under `root` (symlinks are not followed).
pub fn walk(root: &Path) -> io::Result<Vec<PathBuf>> {
    let (mut files, mut dirs) = (Vec::new(), vec![root.to_path_buf()]);
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                dirs.push(entry.path());
            } else if kind.is_file() {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    Ok(files)
}

/// SHA-256 of one file, read in 64 KiB chunks.
pub fn hash_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = sha256::Sha256::default();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(sha256::hex(&hasher.finish()));
        }
        hasher.update(&buf[..n]);
    }
}

/// Hash all files using `workers` threads.
/// Shared work queue: Arc<Mutex<..>>. Results: an mpsc channel.
pub fn hash_all(
    files: Vec<PathBuf>,
    workers: usize,
) -> Vec<(PathBuf, io::Result<String>)> {
    let queue = Arc::new(Mutex::new(files));
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for _ in 0..workers.max(1) {
        let queue = Arc::clone(&queue); // one handle per thread
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            loop {
                // Lock only long enough to take one job
                let job = queue.lock().unwrap().pop();
                let Some(path) = job else { break };
                let digest = hash_file(&path);
                tx.send((path, digest)).unwrap();
            }
        }));
    }
    drop(tx); // close our sender so `rx` ends when the workers finish
    let results: Vec<_> = rx.into_iter().collect();
    for h in handles {
        h.join().expect("worker thread panicked");
    }
    results
}

/// Group paths by digest; keep only groups with 2 or more files.
pub fn duplicates(
    results: &[(PathBuf, io::Result<String>)],
) -> Vec<(String, Vec<PathBuf>)> {
    let mut groups: HashMap<&str, Vec<PathBuf>> = HashMap::new();
    for (path, digest) in results {
        if let Ok(d) = digest {
            groups.entry(d).or_default().push(path.clone());
        }
    }
    let mut dups: Vec<_> = groups
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|(d, mut paths)| {
            paths.sort();
            (d.to_string(), paths)
        })
        .collect();
    dups.sort();
    dups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_duplicates_with_many_threads() {
        let dir = std::env::temp_dir().join("dupfind_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("a.txt"), "same").unwrap();
        fs::write(dir.join("sub/b.txt"), "same").unwrap();
        fs::write(dir.join("c.txt"), "different").unwrap();
        let files = walk(&dir).unwrap();
        assert_eq!(files.len(), 3);
        for workers in [1, 4] {
            let dups = duplicates(&hash_all(files.clone(), workers));
            assert_eq!(dups.len(), 1);
            assert_eq!(dups[0].1.len(), 2);
        }
        fs::remove_dir_all(&dir).unwrap();
    }
}
