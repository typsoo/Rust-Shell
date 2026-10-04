#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        display_prompt();
        let mut input = String::new();

        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        if input == "exit" {
            break;
        }
        println!("{}: command not found", input);
    }
}

fn display_prompt() {
    print!("$ ");
    io::stdout().flush().unwrap();
}
