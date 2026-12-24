// ===== INFO TRAIT =====
trait Info {
    fn info(&self) -> String;
}

// Implement Info for i32
impl Info for i32 {
    fn info(&self) -> String {
        self.to_string()
    }
}

// Implement Info for String
impl Info for String {
    fn info(&self) -> String {
        self.clone()
    }
}

// ===== GENERIC COLLECTION =====
struct Collection<T: Info> {
    items: Vec<T>,
    name: String,
}

impl<T: Info> Collection<T> {
    fn new(name: &str) -> Self {
        Collection {
            items: Vec::new(),
            name: name.to_string(),
        }
    }

    fn add(&mut self, item: T) {
        self.items.push(item);
    }

    fn remove(&mut self, index: usize) -> Option<T> {
        if index < self.items.len() {
            Some(self.items.remove(index))
        } else {
            None
        }
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn clear(&mut self) {
        self.items.clear();
    }

    fn display(&self) {
        println!("{}:", self.name);
        for item in &self.items {
            println!("{}", item.info());
        }
        println!("Total: {}", self.items.len());
    }
}

fn main() {
    // ===== Test with Numbers (i32) =====
    let mut numbers = Collection::new("Numbers");
    numbers.add(10);
    numbers.add(20);
    numbers.add(30);

    println!("--- Numbers Collection ---");
    numbers.display();
    println!("Is empty: {}", numbers.is_empty());

    // Remove element at index 1 (value 20)
    if let Some(removed) = numbers.remove(1) {
        println!("Removed: {}", removed.info());
    }

    numbers.display();
    println!("Is empty: {}", numbers.is_empty());

    // Clear all elements
    numbers.clear();
    println!("\nAfter clear:");
    numbers.display();
    println!("Is empty: {}\n", numbers.is_empty());

    // ===== Test with Names (String) =====
    let mut names = Collection::new("Names");
    names.add(String::from("Zaqar"));
    names.add(String::from("Developer"));

    println!("--- Names Collection ---");
    names.display();
    println!("Is empty: {}", names.is_empty());

    // Remove element at index 1 (value "Developer")
    if let Some(removed) = names.remove(1) {
        println!("Removed: {}", removed.info());
    }

    names.display();
    println!("Is empty: {}", names.is_empty());

    // Clear all elements
    names.clear();
    println!("\nAfter clear:");
    names.display();
    println!("Is empty: {}", names.is_empty());
}
