fn pick<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.is_empty() { fallback } else { value }
}

fn main() {
    let theme = String::from("dark");
    println!("{}", pick(&theme, "system"));
}
