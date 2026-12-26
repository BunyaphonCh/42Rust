struct Person {
    name: String,
    age: u8,
    height: u8,
    // family_member: Vec<Person>,
}

impl Person {
    fn new(name: String, age: u8, height: u8) -> Self {
        return Self {
            name,
            age,
            height,
        };
    }

    fn say_hello(&self) {
        println!("Hello, {}", self.name);
    }

    fn happy_birthday(&mut self) {
        self.age += 1;
    }

    fn get_age(&self) -> u8 {
        self.age
    }

    fn print_age(&Self) {
        println!("Hello, {}", self.age);
    }

    // fn add_member(&mut, self, new_member: Person) {}
}

fn main() {
    let mut p1 = Person::new {
        // name: String::from("Tuner"),
        // age: 20,
        // height: 180,
        String::from("Tuner"),
        20,
        170
    };

    p1.say_hello();
    p1.happy_birthday();
    p1.print_age();
    println!("{:?}", p1);
}
