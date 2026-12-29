use rewind::{Store, session};
use std::io;

fn main() -> io::Result<()> {
    let mut store = Store::default();
    session(io::stdin().lock(), io::stdout(), &mut store)
}
