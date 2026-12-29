fn main() {
    let full: u8 = "255".parse().unwrap();

    println!("{:?}", full.checked_add(1));
    println!("{}", full.saturating_add(1));
    println!("{}", full.wrapping_add(1));
    println!("{}", full + 1);
}
