fn main() {
    hi();
    hi();
    greeting("Bell");
    println!("{}", add(3, 2));
    println!("{:?}", divide(3.0, 0.0));
    // add(a: 2, b: 3);
}

fn hi() {
    println!("hello");
}

fn greeting(name: &str) {
    println!("greeting {}!", name);
}

fn add(a:i32, b:i32) -> i32 {
    return a+b;
}

fn divide(a:f32, b:f32) -> Option<f32> {
    if b == 0.0 {
        println!("cannot divided by zero");
        return None;
    }
    Some(a/b)
}