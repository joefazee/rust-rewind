fn main() {
    let key = String::from("theme");
    save(&key);
    println!("{key}");

    let port = 8028;
    let same = port;
    let copy = key.clone();
    println!("{port} {same} {key} {copy}");
}

fn save(key: &str) {
    println!("saving {key}");
}
