struct Dog {
    colour: String,
    fur_length: f32,
}

fn trim(dog: &mut Dog) {
    dog.fur_length -= 1.0;
}

fn main() {
    let mut dog = Dog {
        colour: String::from("Brown"),
        fur_length: 5.2, 
    };

    trim(&mut dog);

    println!("{}", dog.colour);
    println!("{}", dog.fur_length);
}