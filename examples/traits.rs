trait Size {
    fn bytes(&self) -> usize;

    fn report(&self) -> String {
        format!("{} bytes", self.bytes())
    }
}

impl Size for String {
    fn bytes(&self) -> usize {
        self.len()
    }
}

impl Size for u64 {
    fn bytes(&self) -> usize {
        8
    }
}

fn largest<T: Size>(items: &[T]) -> Option<&T> {
    items.iter().max_by_key(|item| item.bytes())
}

fn total(items: &[Box<dyn Size>]) -> usize {
    items.iter().map(|item| item.bytes()).sum()
}

fn main() {
    println!("{}", 8028_u64.report());

    let keys = [String::from("theme"), String::from("background")];
    println!("{:?}", largest(&keys));

    let mixed: [Box<dyn Size>; 2] = [Box::new(8028_u64), Box::new(String::from("dark"))];
    println!("{}", total(&mixed));
}
