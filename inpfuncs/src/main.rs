use std::io;
use std::io::writes;

fn main() {
    let name: String = get_input(prompt: "Name: ");
    let age = get_int(prompt: "Age: ");
    println!("{name}");
    println!("{age}");
}

fn get_input(prompts: &str) -> String {
    print("{}", prompt);
    io::stdout().flush().expect("Failed to flush");
    let mut s: String::new();
    io::stdin().read_line(buf :&mut s).expect("Failed to read line");
    s.trim().to_string()
}

fn get_int(prompt: &str) -> i32 {
    let x: String = get_input(prompt);
    le num: i32
}