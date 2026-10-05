#[allow(unused_imports)]
use std::io::{self, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf}; // Подключаем расширение для Unix

fn main() -> Result<(), io::Error> {
    let mut input = String::new();

    loop {
        print!("$ ");
        io::stdout().flush()?;

        io::stdin().read_line(&mut input)?;

        execute_command(&input)?
            .iter()
            .for_each(|line| println!("{}", line));

        input.clear();
    }
}

fn execute_command(input: &String) -> Result<Vec<String>, io::Error> {
    let parsed_input = input.split_ascii_whitespace().collect::<Vec<_>>();

    match parsed_input.as_slice() {
        ["exit", ..] => std::process::exit(0),
        ["echo", rest @ ..] => Ok(vec![rest.join(" ")]),
        ["type", rest @ ("type" | "echo" | "exit"), ..] => {
            Ok(vec![format!("{} is a shell builtin", rest)])
        }

        ["type", rest @ ..] => {
            let arguments = rest.join(" ");
            let message = is_executable(&arguments).map_or_else(
                || format!("{arguments}: not found"),
                |location| format!("{arguments} is {}", location.display()),
            );
            Ok(vec![message])
        }
        [command, arguments @ ..] => match is_executable(*command) {
            Some(path) => {
                let executable_name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("");

                let output = Command::new(&path).arg0(command).args(arguments).output()?;
                let stdout = String::from_utf8_lossy(&output.stdout);

                Ok(stdout.lines().map(str::to_owned).collect())
            }
            None => Ok(vec![format!("{}: command not found", *command)]),
        },
        _ => Ok(vec!["".to_string()]),
    }
}

fn is_executable(command: &str) -> Option<PathBuf> {
    let path = std::env::var("PATH").unwrap_or_default();

    std::env::split_paths(&path)
        .map(|directory| directory.join(command))
        .find_map(|candidate| {
            let metadata = fs::metadata(&candidate).ok()?;

            let is_executable = metadata.is_file() && metadata.permissions().mode() & 0o111 != 0;

            is_executable.then_some(candidate)
        })
}
