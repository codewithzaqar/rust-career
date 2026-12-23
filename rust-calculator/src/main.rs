mod calculator;

fn main() {
    let a = 20;
    let b = 5;

    println!("Addition: {}", calculator::add(a, b));
    println!("Subtraction: {}", calculator::subtract(a, b));
    println!("Multiplication: {}", calculator::multiply(a, b));
    println!("Dividition: {}", calculator::divide(a, b));
}
