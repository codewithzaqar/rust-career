fn main() {
    let mut text = String::from("Rust Developer");

    let original = {
        let r1 = &text;
        r1.clone()
    };

    {
        let r2 = &mut text;
        r2.push_str(" Career");
    }

    println!("===== OWNERSHIP MANAGER =====");
    println!();
    println!("Original: {}", original);
    println!("Updated: {}", text);
    println!();
    println!("Status: Ownership maintained");
    println!("=============================");
}
