fn main() {
    let line = String::from("SET theme dark");
    let name = &line[..3];
    let words: Vec<&str> = line.split(' ').collect();

    println!("{name} {:?}", &words[1..]);
    println!("{:?} {:?}", words.get(2), words.get(7));
}
