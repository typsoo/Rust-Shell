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
            break; // Обработка EOF (Ctrl+D)
        }

        execute_command(input.trim())?;
        input.clear();
    }

    Ok(())
}

fn execute_command(input: &str) -> io::Result<()> {
    let args: Vec<&str> = input.split_ascii_whitespace().collect();

    match args.as_slice() {
        [] => Ok(()), // Пустая строка — ничего не делаем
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
                    // Запуск по полному пути с наследованием потоков ввода/вывода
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
