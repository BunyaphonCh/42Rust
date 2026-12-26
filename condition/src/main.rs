// use std::io;

fn main() {
    // let age: i32 = 18;
    // let has_ticket: bool = false;
    // if age >= 18 && has_ticket {
    //     println!("Welcome");
    // } else {
    //     println!("your age or ticket not valid");
    // }
    // if !has_ticket {
    //     println!("abc");
    // }

    // let score: i32 = 80;
    // if score >= 80 {
    //     println!("A");
    // }
    // else if score >= 70 {
    //     println!("B");
    // }

    // let score: i32 = 50;
    // let result: () = if score >= 50 {"pass"} else {"fail"};
    // println("{}", result);

    // let day: i32 = 3;
    // match day {
    //     1 => println!("Monday"),
    //     2 => println!("Tuesday"),
    //     3 => println!("Wedday"),
    //     _ => println!("Other"),
    // }

    // let mut num: String = String::new();
    // println!("Enter num");
    // io::stdin().read_line( &mut num).expect("failed to read line");
    // let age:i32 = match num.trim().parse() {
    //     Ok(n) => n,
    //     Err(_) => 0,
    // };
    // println!("age is {}", age);

    // let day:i32 = 7;
    // match day {
    //     0..7 => 7 printl!("day"),
    //     _ => println!("other");
    // }

    // let score: i32 = 85;
    // match score {
    //     80..=100 => println!("A"),
    //     70..=79 => println!("B"),
    //     60..=69 => println!("C"),
    //     50..=59 => println!("D"),
    //     0..=49 => println!("F"),
    //     _ => println!("invalid score")
    // }

    // let age: i32 = 10;
    // for i: i32 in 1..4{
    //     let mut age: i32 = 10;
    //     age += i;
    // }
    // println!("age {}", age);

    // let age: i32 = 18;
    // while age >= 15 {
    //     println!("Welcome");
    // }

    // let mut count: i32 = 1;
    // loop {
    //     if count == 5 {
    //         count += 1;
    //         continue;
    //     }
    //     println!("count = {}", count);
    //     if count == 10 {
    //         break;
    //     }
    //     count += 1;
    // }

    // let t1: (&str, i32, f64, bool) = ("Alice", 20, 3.5, true);
    // println!("{}", t1.0);
    // println!("{}", t1.3);
    // t1.0 = "John";
    // println!("{}", t1.0);
    // println!("{:?}", t1);

    // let a = [1,2,3];
    // println!("{:?}", a[0]);
    // println!("{}", a.len());

    // let a = [1,2,3,4,5];
    // println!("{:?}", a.get(5));

    // let b = [1,2,3,4,5];
    // println!("{:?},{:?}", b.first(), b.last());

    // let score = [80,75,60,35,42,0,26];
    // for s in score{
    //     println!("{}", s);
    // }
    // score.sort();
    // println!("{:?}", score);

    let mut v1:Vec<i32> = Vec::new();
    v1.push(1);
    v1.insert(0, 20);
    v1.extend((7,8]);
    v1.remove(index: 2)
    printl("{:?}", v1);
}