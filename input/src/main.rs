use std::io::{self, Write};

fn main() {
    let mut input = String::new();

    print!("Enter your name: ");
    io::stdout()
        .flush()
        .unwrap();
    io::stdin()
        .read_line(&mut input)
        .unwrap();
    let name = input.trim();
    println!("Hello, {}!", name);
    input.clear();
}
