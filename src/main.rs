use std::env;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

fn main() -> io::Result<()> {
    let mut input = String::new();

    loop {
        print!("$ ");
        io::stdout().flush()?;

        let bytes_read = io::stdin().read_line(&mut input)?;
        if bytes_read == 0 {
            break;
        }

        let parsed_input = parse_line(&input);
        execute_command(&parsed_input)?;
        input.clear();
    }

    Ok(())
}

fn execute_command(args: &[String]) -> io::Result<()> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        [] => Ok(()),
        ["exit", ..] => std::process::exit(0),
        ["echo", rest @ ..] => {
            println!("{}", rest.join(" "));
            Ok(())
        }
        ["type", cmd] if matches!(*cmd, "type" | "echo" | "exit") => {
            println!("{cmd} is a shell builtin");
            Ok(())
        }
        ["type", cmd] => {
            match find_executable(cmd) {
                Some(path) => println!("{cmd} is {}", path.display()),
                None => println!("{cmd}: not found"),
            }
            Ok(())
        }
        [command, arguments @ ..] => {
            match find_executable(command) {
                Some(path) => {
                    Command::new(&path)
                        .arg0(&command)
                        .args(arguments)
                        .status()?;
                }
                None => {
                    println!("{}: command not found", command);
                }
            }
            Ok(())
        }
    }
}

fn find_executable(command: &str) -> Option<PathBuf> {
    let path_var = env::var("PATH").unwrap_or_default();

    env::split_paths(&path_var)
        .map(|dir| dir.join(command))
        .find(|candidate| {
            fs::metadata(candidate)
                .is_ok_and(|meta| meta.is_file() && (meta.permissions().mode() & 0o111 != 0))
        })
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Normal,
    InSingleQuote,
    InDoubleQuote(bool),
    AfterBackslash,
}

fn parse_line(input: &str) -> Vec<String> {
    let mut parsed_input: Vec<String> = Vec::new();
    let mut state = State::Normal;
    let mut current_arg = String::new();
    let mut in_token = false;

    for c in input.trim_end().chars() {
        match (state, c) {
            (State::Normal, '\\') => {
                state = State::AfterBackslash;
            }
            (State::AfterBackslash, c) => {
                current_arg.push(c);
                state = State::Normal;
            }
            (State::Normal, '\'') => {
                state = State::InSingleQuote;
                in_token = true;
            }
            (State::Normal, '"') => {
                state = State::InDoubleQuote(false);
                in_token = true;
            }

            (State::Normal, c) if c.is_ascii_whitespace() => {
                if in_token {
                    parsed_input.push(std::mem::take(&mut current_arg));
                    in_token = false;
                }
            }
            (State::Normal, c) => {
                current_arg.push(c);
                in_token = true;
            }

            (State::InSingleQuote, '\'') => {
                state = State::Normal;
            }
            (State::InDoubleQuote(false), '"') => {
                state = State::Normal;
            }
            (State::InDoubleQuote(false), '\\') => {
                state = State::InDoubleQuote(true);
            }
            (State::InDoubleQuote(true), c) => {
                current_arg.push(c);
                state = State::InDoubleQuote(false);
            }
            (State::InSingleQuote | State::InDoubleQuote(false), c) => {
                current_arg.push(c);
            }
        }
    }

    if in_token {
        parsed_input.push(current_arg);
    }

    parsed_input
}
