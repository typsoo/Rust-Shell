use std::path::PathBuf;

use crate::parser::ParseError;

#[derive(Debug, thiserror::Error)]
pub enum ShellError {
    #[error(transparent)]
    Parse(#[from] ParseError),

    #[error("{0}: command not found")]
    CommandNotFound(String),

    #[error("{}: permission denied", .0.display())]
    PermissionDenied(PathBuf),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error("cd: No such file or directory: {0}")]
    NoSuchDirectory(String),

    #[error("cd: {0}: Not a directory")]
    NotADirectory(String),
}

impl ShellError {
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Parse(_) => 2,
            Self::CommandNotFound(_) => 127,
            Self::PermissionDenied(_) => 126,
            Self::Io(_) => 1,
            Self::NoSuchDirectory(_) | Self::NotADirectory(_) => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::path::PathBuf;

    use super::ShellError;
    use crate::parser::ParseError;

    #[test]
    fn exit_codes_match_unix_conventions() {
        assert_eq!(
            ShellError::from(ParseError::UnterminatedQuote).exit_code(),
            2
        );
        assert_eq!(ShellError::CommandNotFound("foo".into()).exit_code(), 127);
        assert_eq!(
            ShellError::PermissionDenied(PathBuf::from("/tmp/secret")).exit_code(),
            126
        );
        assert_eq!(
            ShellError::from(io::Error::other("disk error")).exit_code(),
            1
        );

        println!(
            "{}",
            ShellError::PermissionDenied(PathBuf::from("/tmp/secret"))
        );
        ShellError::PermissionDenied(PathBuf::from("/tmp/secret"));
    }
}
