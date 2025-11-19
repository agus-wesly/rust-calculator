use rand::Rng;
use std::cmp::Ordering;
use std::io::{self, stdin};

fn main() -> io::Result<()> {
    let mut rng = rand::rng();
    let r1 = rng.random_range(0..=10);

    loop {
        println!("Guess some number from 0 into 10!");
        println!("Please input your guess");

        let mut s = String::new();
        stdin().read_line(&mut s)?;

        let s: i32 = match s.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed : {s}");
        // println!("Actual : {r1}");

        match s.cmp(&r1) {
            Ordering::Less => println!("Less"),
            Ordering::Greater => println!("Greater"),
            Ordering::Equal => {
                println!("It's equal, You win !");
                break
            },
        }
    }
    Ok(())
}
