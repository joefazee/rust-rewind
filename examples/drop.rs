struct Connection(u32);

impl Drop for Connection {
    fn drop(&mut self) {
        println!("closed {}", self.0);
    }
}

fn main() {
    let first = Connection(1);
    {
        let _second = Connection(2);
        println!("end of the block");
    }
    drop(first);
    println!("end of main");
}
