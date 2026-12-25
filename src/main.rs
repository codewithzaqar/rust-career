struct User<'a> {
    name: &'a str,
    role: &'a str,
}

fn main() {
    let name = "Zaqar";
    let role = "Rust Developer";

    let user = User {
        name,
        role,
    };

    println!("{} - {}", user.name, user.role);
}
