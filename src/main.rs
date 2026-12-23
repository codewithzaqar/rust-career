mod calculator {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
}

use calculator::add;

fn main() {
    println!("Result: {}", add(10, 5));
}
