use std::collections::HashMap;

fn main() {
    let log = ["SET theme", "GET theme", "GET font", "GET theme"];

    let reads: Vec<&str> = log
        .iter()
        .filter_map(|line| line.strip_prefix("GET "))
        .collect();
    println!("{reads:?}");

    let mut hits: HashMap<&str, u32> = HashMap::new();
    for key in reads {
        *hits.entry(key).or_default() += 1;
    }
    println!("{:?}", hits.iter().max_by_key(|entry| entry.1));
}
