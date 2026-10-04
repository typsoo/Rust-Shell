use itertools::Itertools;
use std::collections::HashSet;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    let builtin_commands = HashSet::from(["exit", "echo", "type"]);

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
            "type" => {
                if builtin_commands.contains(command) {
                    println!("{} is a shell builtin", command);
                } else {
                    println!("{}: command not found", format!("{}{}", command, arguments));
                }
            }
            _ => {
                println!("{}: command not found", format!("{}{}", command, arguments));
            }
        }
    }
}

fn display_prompt() {
    print!("$ ");
    io::stdout().flush().unwrap();
}
