fn main() {
    let number: i32 = 7;

    let status = if number > 0 {
        "Positive"
    } else if number < 0 {
        "Negative"
    } else {
        "Zero"
    };

    let kind = if number % 2 == 0 { "Even" } else { "Odd" };

    println!("===== RUST NUMBER ANALYZER =====");
    println!();
    println!("Number: {number}");
    println!("Status: {status}");
    println!("Type: {kind}");
    println!();
    println!("Counting:");
    for i in 1..=10 {
        println!("{i}");
    }
    println!();
    println!("================================");
}
