use std::io::{self, Write};

fn main() {
    let mut input = String::new();

    print!("Enter number: ");
    io::stdout()
        .flush()
        .unwrap();
    // io::stdin()
    //     .read_line(&mut input)
    //     .unwrap();
    // let name = input.trim();
    // println!("Hello, {}!", name);
    // input.clear();

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    let number: i32 = input.trim().parse().expect("Invalid number");

    println!("You entered: {}", number);
}
