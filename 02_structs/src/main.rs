struct Dog {
    colour: String,
    fur_length: f32,
}

// similar to python instance method
impl Dog {
    fn trim(&mut self) {
        self.fur_length -= 1.0;
    }
}

// simple function taking dog structure as input
fn dye(dog: &mut Dog, new_colour: String) {
    dog.colour = new_colour
}

fn main() {
    let mut dog = Dog {
        colour: String::from("Brown"),
        fur_length: 5.2, 
    };

    dog.trim(); // acting as function of struct

    dye(&mut dog, String::from("Green")); // acting with struct as input

    println!("{}", dog.colour);
    println!("{}", dog.fur_length);
}