use rewind::Store;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let store = Arc::new(Mutex::new(Store::default()));
    let mut threads = Vec::new();

    for n in 0..1000 {
        let store = Arc::clone(&store);
        threads.push(thread::spawn(move || {
            store.lock().unwrap().set(format!("key{n}"), n.to_string());
        }));
    }
    for thread in threads {
        thread.join().unwrap();
    }

    let mut undone = 0;
    while store.lock().unwrap().undo() {
        undone += 1;
    }
    println!("{undone} writes");
}
