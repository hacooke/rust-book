use std::{cmp::Ordering, io};

use rand::Rng;

fn main() {
    let target = rand::thread_rng().gen_range(1..=100);
    println!("Guess the number!\n[Secret number: {target}]");

    loop {
        let guess = match take_input(false) {
            Ok(val) => val,
            Err(_) => continue,
        };
        match guess.cmp(&target) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        }
    }
}

fn take_input(verbose: bool) -> Result<u32, std::num::ParseIntError> {
    println!("Please input your guess.");
    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    let result = guess.trim().parse::<u32>();

    if verbose && let Ok(num) = result {
        println!("You guessed: {num:?}");
    }

    result
}
