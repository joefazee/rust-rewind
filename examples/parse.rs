use rewind::Command;

fn main() {
    for line in ["SET theme dark", "GET", "JUMP", ""] {
        println!("{:?}", Command::parse(line));
    }
}
