use codecrafters_shell::errors::ShellError;
use codecrafters_shell::parser::{Command, parse_line};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command as ProcessCommand, ExitCode};

fn main() -> ExitCode {
    let mut input = String::new();
    let mut last_status: u8 = 0;

    loop {
        print!("$ ");
        if let Err(err) = io::stdout().flush() {
            eprintln!("shell: {err}");
            return ExitCode::from(1);
        }

        input.clear();

        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) => {
                eprintln!("shell: {err}");
                return ExitCode::from(1);
            }
        };



        match parse_line(&input) {
            Ok(Some(command)) if command.program == "exit" => break,
            Ok(Some(command)) => match execute_command(&command) {
                Ok(code) => last_status = code,
                Err(err) => {
                    eprintln!("shell: {err}");
                    last_status = err.exit_code();
                }
            },
            Ok(None) => {}
            Err(err) => {
                let err = ShellError::from(err);
                eprintln!("shell: {err}");
                last_status = err.exit_code();
            }
        }
    }

    ExitCode::from(last_status)
}

fn execute_command(command: &Command) -> Result<u8, ShellError> {
    match command.program.as_str() {
        "exit" => Ok(0),
        "echo" => {
            println!("{}", command.args.join(" "));
            Ok(0)
        }
        "type" => execute_type(&command.args),
        program => run_external(program, &command.args),
    }
}

fn execute_type(args: &[String]) -> Result<u8, ShellError> {
    let [cmd] = args else {
        return run_external("type", args);
    };

    if matches!(cmd.as_str(), "type" | "echo" | "exit") {
        println!("{cmd} is a shell builtin");
        Ok(0)
    } else if let Some(path) = find_executable(cmd) {
        println!("{cmd} is {}", path.display());
        Ok(0)
    } else {
        println!("{cmd}: not found");
        Ok(1)
    }
}

fn run_external(program: &str, args: &[String]) -> Result<u8, ShellError> {

    let Some(path) = find_executable(program) else {
        return Err(ShellError::CommandNotFound(program.to_string()));
    };
    let status = ProcessCommand::new(&path)
        .arg0(program)
        .args(args)
        .status()?;

    let code = status.code().and_then(|c|
        u8::try_from(c).ok()).unwrap_or(1);

    Ok(code)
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
