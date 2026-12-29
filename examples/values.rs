const LIMIT: u32 = 3;

fn main() {
    let mut writes = 0;
    writes += 1;
    println!("{writes} of {LIMIT}");

    let port = "8028";
    let port: u16 = port.parse().unwrap();
    println!("{}", port + 1);
}
