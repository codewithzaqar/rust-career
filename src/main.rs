enum Status {
    Online,
    Offline,
    Busy,
}

struct User {
    name: String,
    age: u32,
    status: Status,
}

impl User {
    fn introduce(&self) {
        println!("Name: {}", self.name);
        println!("Age: {}", self.age);

        match self.status {
            Status::Online => println!("Status: Online"),
            Status::Offline => println!("Status: Offline"),
            Status::Busy => println!("Status: Busy"),
        }
    }
}

fn main() {
    println!("===== USER MANAGER =====");
    
    // Create users with different statuses
    let user1 = User {
        name: String::from("Zaqar"),
        age: 18,
        status: Status::Online,
    };
    
    let user2 = User {
        name: String::from("Alice"),
        age: 25,
        status: Status::Offline,
    };
    
    let user3 = User {
        name: String::from("Bob"),
        age: 30,
        status: Status::Busy,
    };
    
    // Display all users
    user1.introduce();
    println!();
    user2.introduce();
    println!();
    user3.introduce();
    
    println!("========================");
}
