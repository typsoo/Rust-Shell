use codecrafters_shell::errors::ShellError;
use codecrafters_shell::parser::{Command, parse_line};
use codecrafters_shell::shell::Shell;
use std::io::{self, Write};
use std::ops::ControlFlow;

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut input = String::new();

    let mut shell = match Shell::new() {
        Ok(shell) => shell,
        Err(err) => {
            eprintln!("{}", err);
            return ExitCode::FAILURE;
        }
    };

    let mut stdout = io::stdout();

    loop {
        print!("$ ");
        if let Err(err) = io::stdout().flush() {
            return ExitCode::from(1);
        }

        input.clear();

        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::from(1);
            }
        };

        match parse_line(&input) {
            Ok(Some(command)) => match shell.execute(&command, &mut stdout) {
                Ok(ControlFlow::Continue(_)) => {}
                Ok(ControlFlow::Break(code)) => return ExitCode::from(code),
                Err(err) => {
                    eprintln!("{err}");
                    shell.set_last_status(err.exit_code());
                }
            },
            Ok(None) => {}
            Err(err) => {
                let err = ShellError::from(err);
                eprintln!("{err}");
                shell.set_last_status(err.exit_code());
            }
        }
    }

    ExitCode::from(shell.last_status())
}
