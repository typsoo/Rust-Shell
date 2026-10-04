#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        display_prompt();
        get_input();
    }
}

fn get_input() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    println!("{}: command not found", input.trim());
}

fn display_prompt() {
    print!("$ ");
    io::stdout().flush().unwrap();
}
