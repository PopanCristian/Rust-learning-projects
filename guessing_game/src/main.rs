use std::io;
use std::cmp::Ordering;

use rand::prelude::*;

fn main() {
    println!("Guess the number:");

    let secret_number: u32 = rand::rng().random_range(1..=100);

    loop {

        println!("Please input your guess.");

        let mut guess: String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Valoarea introdusa nu reprezinta un numar !");
                continue;
            }   
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("too small"),
            Ordering::Greater => println!("too big"),
            Ordering::Equal => {
                println!("Perfect match ! ");
                break;
            }
        }

    }
}
