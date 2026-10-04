use itertools::Itertools;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::{
    collections::HashSet,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

fn main() -> Result<(), io::Error> {
    let builtin_commands: HashSet<&str> = HashSet::from(["exit", "echo", "type"]);
    let mut input = String::new();
    let mut path: String = std::env::var("PATH").unwrap_or_default();

    loop {
        print!("$ ");
        io::stdout().flush()?;

        io::stdin().read_line(&mut input)?;

        execute_command(&builtin_commands, &input, &mut path);
        input.clear();
    }
}

fn execute_command(builtin_commands: &HashSet<&str>, input: &String, path: &mut String) {
    let mut parsed_input = input.trim().split_ascii_whitespace();

    let command = parsed_input.next().unwrap_or("");
    let arguments = parsed_input.join(" ");

    match command {
        "exit" => std::process::exit(0),
        "echo" => {
            println!("{}", arguments);
        }
        "type" => {
            if builtin_commands.contains(arguments.as_str()) {
                println!("{} is a shell builtin", arguments);
            } else {
                let message = is_executable_command(&arguments, &path)
                    .map(|location| format!("{} is {}", arguments, location.display()))
                    .unwrap_or_else(|| format!("{}: not found", arguments));

                println!("{}", message);
            }
        }
        _ => {
            println!("{}: command not found", format!("{}{}", command, arguments));
        }
    }
}

fn is_executable_command(command: &str, path: &str) -> Option<PathBuf> {
    path.split(':')
        .map(|directory| Path::new(directory).join(command))
        .find_map(|candidate| {
            let metadata = fs::metadata(&candidate).ok()?;

            let is_executable = metadata.is_file() && metadata.permissions().mode() & 0o111 != 0;

            is_executable.then_some(candidate)
        })
}
