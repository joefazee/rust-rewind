fn delay(attempt: u32) -> u32 {
    if attempt > 5 {
        5000
    } else {
        attempt * attempt * 200
    }
}

fn main() {
    for attempt in 1..=3 {
        println!("retry {attempt} after {} ms", delay(attempt));
    }

    let mut attempt = 1;
    let slow = loop {
        if delay(attempt) >= 1000 {
            break attempt;
        }
        attempt += 1;
    };
    println!("retry {slow} is the first slow one");
}
