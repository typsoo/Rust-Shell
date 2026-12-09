mod cd;
mod type_cmd;

use std::io::Write;
use std::ops::ControlFlow;
use std::path::PathBuf;

use crate::errors::ShellError;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Builtin {
    Echo,
    Type,
    Exit,
    Pwd,
    Cd,
}

impl Builtin {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "echo" => Some(Self::Echo),
            "type" => Some(Self::Type),
            "exit" => Some(Self::Exit),
            "pwd" => Some(Self::Pwd),
            "cd" => Some(Self::Cd),
            _ => None,
        }
    }

    pub fn run(
        self,
        args: &[String],
        cwd: &mut PathBuf,
        last_status: u8,
        out: &mut impl Write,
    ) -> Result<ControlFlow<u8, u8>, ShellError> {
        let status = match self {
            Self::Exit => return Ok(ControlFlow::Break(last_status)),
            Self::Echo => {
                writeln!(out, "{}", args.join(" "))?;
                0
            }
            Self::Type => type_cmd::run(args, cwd, out)?,
            Self::Pwd => {
                writeln!(out, "{}", cwd.display())?;
                0
            }
            Self::Cd => cd::run(args, cwd)?,
        };

        Ok(ControlFlow::Continue(status))
    }
}
