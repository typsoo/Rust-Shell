use std::env;
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use crate::builtins::Builtin;
use crate::errors::ShellError;
use crate::exec;
use crate::parser::{Command, Pipeline, Stream};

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
        self.last_status = new_status;
    }

    pub fn cwd(&self) -> &Path {
        self.cwd.as_path()
    }

    pub fn execute(
        &mut self,
        pipeline: &Pipeline,
        out: &mut impl Write,
    ) -> Result<ControlFlow<u8>, ShellError> {
        match pipeline.commands.as_slice() {
            [] => Ok(ControlFlow::Continue(())),
            [command] => self.execute_single(command, out),
            commands => {
                let code = exec::run_pipeline(commands, &self.cwd)?;
                self.last_status = code;
                Ok(ControlFlow::Continue(()))
            }
        }
    }

    fn execute_single(
        &mut self,
        command: &Command,
        out: &mut impl Write,
    ) -> Result<ControlFlow<u8>, ShellError> {
        if let Some(builtin) = Builtin::from_name(&command.program) {
            let mut stdout_file = None;
            for redir in &command.redirects {
                let file = exec::open_redirect(redir, &self.cwd)?;
                if redir.stream == Stream::Stdout {
                    stdout_file = Some(file);
                }
            }

            let flow = match stdout_file {
                Some(mut file) => {
                    builtin.run(&command.args, &mut self.cwd, self.last_status, &mut file)?
                }
                None => builtin.run(&command.args, &mut self.cwd, self.last_status, out)?,
            };

            return match flow {
                ControlFlow::Continue(status) => {
                    self.last_status = status;
                    Ok(ControlFlow::Continue(()))
                }
                ControlFlow::Break(code) => Ok(ControlFlow::Break(code)),
            };
        }

        let code = exec::run_external(
            &command.program,
            &command.args,
            &command.redirects,
            &self.cwd,
        )?;
        self.last_status = code;
        Ok(ControlFlow::Continue(()))
    }
}
