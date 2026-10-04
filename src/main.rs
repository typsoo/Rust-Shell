use itertools::Itertools;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        display_prompt();

        let mut input = String::new();

        io::stdin().read_line(&mut input).unwrap();

        let mut input = input.trim().split_whitespace();
        let command = input.next().unwrap_or("");
        let arguments = input.join(" ");

        match command {
            "exit" => break,
            "echo" => {
                println!("{}", arguments);
            }
            _ => {
                println!(
                    "{}: command not found",
                    format!("{} {}", command, arguments)
                );
            }
        }
    }
}

fn display_prompt() {
    print!("$ ");
    io::stdout().flush().unwrap();
}
