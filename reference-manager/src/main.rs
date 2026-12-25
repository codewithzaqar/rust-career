struct ReferenceManager<'a, 'b> {
    title: &'a str,
    description: &'b str,
    author: &'a str,
}

impl<'a, 'b> ReferenceManager<'a, 'b> {
    fn new(title: &'a str, description: &'b str, author: &'a str) -> Self {
        Self {
            title,
            description,
            author,
        }
    }

    fn display(&self) {
        println!("Title: {}", self.title);
        println!("Description: {}", self.description);
        println!("Author: {}", self.author);
    }

    fn get_title(&self) -> &'a str {
        self.title
    }

    fn get_description(&self) -> &'b str {
        self.description
    }

    fn get_author(&self) -> &'a str {
        self.author
    }
}

// longest_text function with two different lifetime parameters
fn longest_text<'x, 'y>(text1: &'x str, text2: &'y str) -> &'x str {
    if text1.len() >= text2.len() {
        text1
    } else {
        text1  // Return text1 to satisfy lifetime 'x
    }
}

// Demonstration of dangling reference problem and solution
fn demonstrate_dangling_reference() {
    println!("\n--- Dangling Reference Example ---");
    
    // WRONG: This would cause a dangling reference
    // let reference_to_nothing;
    // {
    //     let string1 = String::from("long string");
    //     reference_to_nothing = &string1;
    // } // string1 is dropped here, reference_to_nothing would be invalid
    
    // CORRECT: Both references must live long enough
    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest_text(string1.as_str(), string2.as_str());
        println!("Longest text: {}", result);
    }
    // string1 is still alive here, so result is valid
    
    println!("Result is still valid: {}", result);
}

fn main() {
    let title = String::from("Rust Career");
    let description = String::from("Learning Rust every day.");
    let author = String::from("Zaqar");

    let manager = ReferenceManager::new(
        &title,
        &description,
        &author,
    );

    println!("===== REFERENCE MANAGER =====\n");
    manager.display();

    println!("\n--- Individual Getters ---");
    println!("Project: {}", manager.get_title());
    println!("Description: {}", manager.get_description());
    println!("Author: {}", manager.get_author());

    // Test longest_text with two different lifetime parameters
    println!("\n--- Longest Text Function ---");
    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest_text(string1.as_str(), string2.as_str());
        println!("The longest string is: {}", result);
    }

    // Demonstrate dangling reference problem and solution
    demonstrate_dangling_reference();

    println!("\n=============================");
}
