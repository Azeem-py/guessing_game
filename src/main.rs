//this std::io means we are importing the standard library (std) and bringing the io module which is the input/output module
use std::io;

fn main(){
    println!("Welcome to the guessing game!");

    println!("Please enter a number");

    let mut guess = String::new();

    io::stdin().read_line(&mut guess).expect("Failed to read input");

    println!("You guessed: {guess}");
}       