use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Let's play a guessing game!");

    let secret_number: u32 = rand::rng().random_range(1..101);

    'guessing: loop {
        println!("Please enter your guess: ");
        let mut guess: String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(number) => number,
            Err(_) => {
                println!("Please type a number!");
                continue 'guessing;
            },
        };

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break 'guessing;
            }
        }
    }
}
