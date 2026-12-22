use std::fs;

fn read_file(path: &str) -> Result<String, std::io::Error> {
    let content = fs::read_to_string(path)?;

    Ok(content)
}

fn main() {
    println!("===== RUST FILE READER =====");

    match read_file("hello.txt") {
        Ok(content) => {
            println!("File read successfully!");
            println!("Content: {}", content);
        }

        Err(error) => {
            println!("Failed to read file!");
            println!("Error: {}", error);
        }
    }

    println!("============================");
}
