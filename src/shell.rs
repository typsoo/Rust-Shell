use crate::builtins::Builtin;
use crate::errors::ShellError;
use crate::parser::Command;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

#[derive(Debug)]
pub struct Shell {
    last_status: u8,
    cwd: PathBuf,
}

impl Shell {
    pub fn new() -> io::Result<Self> {
        Ok(Self::with_cwd(env::current_dir()?))
    }

    pub fn with_cwd(cwd: PathBuf) -> Self {
        Self {
            last_status: 0,
            cwd,
        }
    }
    pub fn last_status(&self) -> u8 {
        self.last_status
    }
    pub fn set_last_status(&mut self, new_status: u8) {
        self.last_status = new_status
    }

    pub fn cwd(&self) -> &Path {
        self.cwd.as_path()
    }

    pub fn execute(
        &mut self,
        command: &Command,
        out: &mut impl Write,
    ) -> Result<ControlFlow<u8>, ShellError> {
        if let Some(builtin) = Builtin::from_name(&command.program) {
            match builtin {
                Builtin::Exit => Ok(ControlFlow::Break(self.last_status)),
                Builtin::Echo => {
                    writeln!(out, "{}", command.args.join(" "))?;
                    self.last_status = 0;
                    Ok(ControlFlow::Continue(()))
                }
                Builtin::Type => {
                    let code = execute_type(&command.args, &self.cwd, out)?;
                    self.last_status = code;
                    Ok(ControlFlow::Continue(()))
                }
                Builtin::Cd => {
                    execute_cd(&command.args, self)?;
                    self.last_status = 0;
                    Ok(ControlFlow::Continue(()))
                }
                Builtin::Pwd => {
                    writeln!(out, "{}", self.cwd.display())?;
                    self.last_status = 0;
                    Ok(ControlFlow::Continue(()))
                }
            }
        } else {
            let code = run_external(&command.program, &command.args, &self.cwd)?;
            self.last_status = code;
            Ok(ControlFlow::Continue(()))
        }
    }
}

fn execute_cd(args: &[String], shell: &mut Shell) -> Result<(), ShellError> {
    let raw = args.first().map(String::as_str).unwrap_or("~");

    let target = if raw == "~" {
        env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| ShellError::NoSuchDirectory(raw.to_string()))?
    } else if let Some(rest) = raw.strip_prefix("~/") {
        env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(rest))
            .ok_or_else(|| ShellError::NoSuchDirectory(raw.to_string()))?
    } else {
        PathBuf::from(raw)
    };

    let candidate = if target.is_absolute() {
        target
    } else {
        shell.cwd.join(target)
    };

    let resolved = fs::canonicalize(&candidate)
        .map_err(|_| ShellError::NoSuchDirectory(raw.to_string()))?;

    if !resolved.is_dir() {
        return Err(ShellError::NotADirectory(raw.to_string()));
    }

    shell.cwd = resolved;
    Ok(())
}

fn execute_type(args: &[String], cwd: &Path, out: &mut impl Write) -> Result<u8, ShellError> {
    let [cmd] = args else {
        return run_external("type", args, cwd);
    };

    if Builtin::from_name(cmd).is_some() {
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

fn run_external(program: &str, args: &[String], cwd: &Path) -> Result<u8, ShellError> {
    let Some(path) = find_executable(program) else {
        return Err(ShellError::CommandNotFound(program.to_string()));
    };

    let status = ProcessCommand::new(&path)
        .arg0(program)
        .args(args)
        .current_dir(cwd)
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
