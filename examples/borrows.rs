fn main() {
    let mut log = vec![String::from("SET theme dark")];
    add(&mut log, "UNDO");
    println!("{} lines", log.len());

    let first = &log[0];
    println!("{first}");
    log.push(String::from("GET theme"));
}

fn add(log: &mut Vec<String>, line: &str) {
    log.push(line.to_string());
}
