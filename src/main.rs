use std::cmp::Ordering;
use std::io;
use std::io::Write; // for Flush

use rand::Rng;

fn main() {

    // Define min/max bounds, and generate a random number within that range [inclusive, inclusive].
    let min: i32 = 0;
    let max: i32 = 10;
    let secret_number: i32 = rand::thread_rng().gen_range(min..=max);

    loop {
        // Print prompt without newline, and flush buffer to stdout.
        print!("Guess between {min} and {max}: ");
        io::stdout().flush().expect("Failed to flush to stdout!");
        let mut guess: String = String::new();

        // Read from stdin. This returns an io::Result which can either be Ok(n) or Err(e).
        let result: io::Result<usize> = io::stdin().read_line(&mut guess);
        result.expect("Failed to read line!");

        // Try to parse the trimmed guess String to i32. Use a match statement to capture the Result
        // and return the num if the String was parsable, and just continue the loop if an Error occurred.
        let guess_num: i32 = match guess.trim().parse::<i32>() {
            Ok(num) => num,
            Err(_) => continue,
        };

        // Use built-in compare function (cmp) which returns an Ordering enum.
        match guess_num.cmp(&secret_number) {
            Ordering::Equal => {
                println!("WINNER!");
                break; // exit loop and quit
            }
            Ordering::Greater => println!("Too high (actual number was {secret_number})"),
            Ordering::Less => println!("Too low (actual number was {secret_number})"),
        }
    }

}