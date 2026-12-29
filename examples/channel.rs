use std::sync::mpsc;
use std::thread;

fn main() {
    let (sender, receiver) = mpsc::channel();

    for worker in 1..=3 {
        let sender = sender.clone();
        thread::spawn(move || {
            sender.send(format!("worker {worker} is done")).unwrap();
        });
    }
    drop(sender);

    for message in receiver {
        println!("{message}");
    }
}
