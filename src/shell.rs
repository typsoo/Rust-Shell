use std::env;
use std::fs;
use std::io::Write;
use std::ops::ControlFlow;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command as ProcessCommand;

use crate::errors::ShellError;
use crate::parser::Command;

#[derive(Debug, Default)]
pub struct Shell {
    last_status: u8,
}

impl Shell {
    pub fn new(last_status: u8) -> Self {
        Self { last_status }
    }
    pub fn last_status(&self) -> u8 {
        self.last_status
    }
    pub fn set_last_status(&mut self, new_status: u8) {
        self.last_status = new_status
    }

    pub fn execute(
        &mut self,
        command: &Command,
        out: &mut impl Write,
    ) -> Result<ControlFlow<u8>, ShellError> {
        match command.program.as_str() {
            "exit" => Ok(ControlFlow::Break(self.last_status)),
            "echo" => {
                writeln!(out, "{}", command.args.join(" "))?;
                self.last_status = 0;
                Ok(ControlFlow::Continue(()))
            }
            "type" => {
                let code = execute_type(&command.args, out)?;
                self.last_status = code;
                Ok(ControlFlow::Continue(()))
            }
            program => {
                let code = run_external(program, &command.args)?;
                self.last_status = code;
                Ok(ControlFlow::Continue(()))
            }
        }
    }
}

fn execute_type(args: &[String], out: &mut impl Write) -> Result<u8, ShellError> {
    let [cmd] = args else {
        return run_external("type", args);
    };

    if matches!(cmd.as_str(), "type" | "echo" | "exit") {
        writeln!(out, "{cmd} is a shell builtin")?;
        Ok(0)
    } else if let Some(path) = find_executable(cmd) {
        writeln!(out, "{cmd} is {}", path.display())?;
        Ok(0)
    } else {
        writeln!(out, "{cmd}: not found")?;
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

    let code = status
        .code()
        .and_then(|c| u8::try_from(c).ok())
        .unwrap_or(1);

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
