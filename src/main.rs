fn main() {
    let first = 20;
    let second = 5;
    let bool = true;

    println!("===== RUST CALCULATOR =====");
    println!("First Number: {}", first);
    println!("Second Number: {}", second);

    println!("Addition: {}", first + second);
    println!("Subtraction: {}", first - second);
    println!("Multiplication: {}", first * second);
    println!("Division: {}", first / second);

    println!("20 > 5: {}", first >= 20 && bool);
    println!("===========================")
}
