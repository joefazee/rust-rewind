fn main() {
    let bytes: i64 = 300;
    println!("{}", bytes as u8);
    println!("{:?}", u8::try_from(bytes));

    println!("{}", "Zürich".len());
    println!("{}", "Zürich".chars().count());
}
