
use std::io;  // Import the io module 
fn main() {
    println!("Guess the number!");  // Print a message to the console

    println!("Please input your guess.");  // Print a message to the console

    let mut guess = String::new();  // Create a mutable variable
    
    io::stdin().  // Call the stdin() function from the io module
    read_line(&mut guess)  // Call the read_line() method on the stdin object
    .expect("Failed to read line");  // Handle the result with expect()
    
    println!("You guessed: {}", guess);  // Print the guess
    println!("You guessed: {guess}");  // Print the guess using string interpolation


}
