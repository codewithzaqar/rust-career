use std::collections::HashMap;

fn main() {
    let mut contacts: Vec<String> = Vec::new();

    contacts.push(String::from("Alex"));
    contacts.push(String::from("David"));
    contacts.push(String::from("Zaqar"));

    println!("===== CONTACT MANAGER =====");

    for contact in &contacts {
        println!("Contact: {}", contact);
    }

    println!("Total: {}", contacts.len());

    let mut user = HashMap::new();

    user.insert("name", "Zaqar");
    user.insert("phone", "+374XXXXXXXX");

    println!("User: {}", user["name"]);
    println!("Phone: {}", user["phone"]);

    println!("============================");
}

