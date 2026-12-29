use rewind::{Store, session};
use std::io::{self, Write};
use std::time::Instant;

fn main() -> io::Result<()> {
    let mut script = Vec::new();
    for n in 0..1_000_000 {
        writeln!(script, "SET key{} {n}", n % 1000)?;
    }

    let mut store = Store::default();
    let start = Instant::now();
    session(script.as_slice(), io::sink(), &mut store)?;
    println!("1000000 commands in {:?}", start.elapsed());
    Ok(())
}
