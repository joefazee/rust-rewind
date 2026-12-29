use std::thread;

fn main() {
    let lines = ["SET theme dark", "GET theme", "SET lang en", "UNDO"];
    let (first, second) = lines.split_at(2);

    let writes = thread::scope(|scope| {
        let one = scope.spawn(|| count(first));
        let two = scope.spawn(|| count(second));
        one.join().unwrap() + two.join().unwrap()
    });
    println!("{writes} writes in {} lines", lines.len());
}

fn count(lines: &[&str]) -> usize {
    lines.iter().filter(|line| line.starts_with("SET")).count()
}
