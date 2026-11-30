struct Dog {
    colour: String,
    fur_length: f32,
}

fn main() {
    let mut dog = Dog {
        colour: String::from("Brown"),
        fur_length: 5.2, 
    };

    dog.fur_length = 6.3;

    println!("{}", dog.colour);
    println!("{}", dog.fur_length);
}