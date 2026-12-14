use loghunt::{default_rules, parse};
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader};
use std::{env, fs::File};

fn main() -> io::Result<()> {
    let path = env::args().nth(1).expect("usage: loghunt <access.log>");
    let mut reader = BufReader::new(File::open(path)?);
    let rules = default_rules();
    let mut hits: HashMap<&str, usize> = HashMap::new();
    let mut by_ip: HashMap<String, usize> = HashMap::new();
    let (mut total, mut bad) = (0usize, 0usize);
    let mut line = String::new(); // reused for every line: no realloc

    while reader.read_line(&mut line)? > 0 {
        total += 1;
        match parse(line.trim_end()) {
            Ok(e) => {
                let mut flagged = false;
                for r in &rules {
                    if r.hit(&e) {
                        *hits.entry(r.name()).or_default() += 1;
                        flagged = true;
                    }
                }
                if flagged {
                    *by_ip.entry(e.ip.to_string()).or_default() += 1;
                }
            }
            Err(_) => bad += 1,
        }
        line.clear();
    }

    println!("lines: {total}  unparsed: {bad}");
    let mut rule_hits: Vec<_> = hits.into_iter().collect();
    rule_hits.sort();
    for (name, n) in rule_hits {
        println!("{name:>15}: {n}");
    }
    let mut top: Vec<_> = by_ip.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("top suspicious IPs:");
    for (ip, n) in top.iter().take(5) {
        println!("  {ip:<15} {n}");
    }
    Ok(())
}
