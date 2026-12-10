#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Normal,
    InSingleQuote,
    InDoubleQuote(bool),
    AfterBackslash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedirectMode {
    Truncate,
    Append,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Redirection {
    pub stream: Stream,
    pub mode: RedirectMode,
    pub target: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub redirects: Vec<Redirection>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("syntax error: unterminated quote")]
    UnterminatedQuote,
    #[error("syntax error: missing redirect target")]
    MissingRedirectTarget,
}

fn tokenize(input: &str) -> Result<Vec<String>, ParseError> {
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

    if matches!(state, State::InSingleQuote | State::InDoubleQuote(_)) {
        return Err(ParseError::UnterminatedQuote);
    }

    if in_token {
        parsed_input.push(current_arg);
    }

    Ok(parsed_input)
}

pub fn parse_line(input: &str) -> Result<Option<Command>, ParseError> {
    let mut tokens = tokenize(input)?.into_iter();
    let Some(program) = tokens.next() else {
        return Ok(None);
    };

    let mut redirects: Vec<Redirection> = Vec::new();
    let mut args: Vec<String> = Vec::new();
    while let Some(token) = tokens.next() {
        if let Some((stream, mode)) = parse_redirect(&token) {
            let target = tokens.next().ok_or(ParseError::MissingRedirectTarget)?;
            redirects.push(Redirection {
                stream,
                mode,
                target,
            });
        } else {
            args.push(token);
        }
    }

    Ok(Some(Command {
        program,
        args,
        redirects,
    }))
}

fn parse_redirect(token: &str) -> Option<(Stream, RedirectMode)> {
    match token {
        ">" | "1>" => Some((Stream::Stdout, RedirectMode::Truncate)),
        ">>" | "1>>" => Some((Stream::Stdout, RedirectMode::Append)),
        "2>" => Some((Stream::Stderr, RedirectMode::Truncate)),
        "2>>" => Some((Stream::Stderr, RedirectMode::Append)),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::{Command, ParseError, RedirectMode, Redirection, Stream, parse_line};

    fn command(program: &str, args: &[&str]) -> Command {
        Command {
            program: program.to_string(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            redirects: Vec::new(),
        }
    }

    #[test]
    fn empty_input_is_none() {
        assert_eq!(parse_line(""), Ok(None));
    }

    #[test]
    fn whitespace_only_is_none() {
        assert_eq!(parse_line("   \n"), Ok(None));
    }

    #[test]
    fn splits_program_and_args() {
        assert_eq!(
            parse_line("echo hello world\n"),
            Ok(Some(command("echo", &["hello", "world"])))
        );
    }

    #[test]
    fn program_without_args() {
        assert_eq!(parse_line("echo"), Ok(Some(command("echo", &[]))));
    }

    #[test]
    fn keeps_spaces_in_single_quotes() {
        assert_eq!(
            parse_line("echo 'hello world'"),
            Ok(Some(command("echo", &["hello world"])))
        );
    }

    #[test]
    fn keeps_spaces_in_double_quotes() {
        assert_eq!(
            parse_line("echo \"hello world\""),
            Ok(Some(command("echo", &["hello world"])))
        );
    }

    #[test]
    fn backslash_escapes_space() {
        assert_eq!(
            parse_line("echo hello\\ world"),
            Ok(Some(command("echo", &["hello world"])))
        );
    }

    #[test]
    fn empty_quotes_produce_empty_argument() {
        assert_eq!(parse_line("echo ''"), Ok(Some(command("echo", &[""]))));
    }

    #[test]
    fn adjacent_quotes_join_into_one_argument() {
        assert_eq!(
            parse_line("echo \"a\"'b'"),
            Ok(Some(command("echo", &["ab"])))
        );
    }

    #[test]
    fn trailing_whitespace_is_ignored() {
        assert_eq!(
            parse_line("echo hi   \n"),
            Ok(Some(command("echo", &["hi"])))
        );
    }

    #[test]
    fn keeps_multiple_spaces_inside_quotes() {
        assert_eq!(
            parse_line("echo \"a  b\""),
            Ok(Some(command("echo", &["a  b"])))
        );
    }

    #[test]
    fn unterminated_double_quote_is_error() {
        assert_eq!(
            parse_line("echo \"hello"),
            Err(ParseError::UnterminatedQuote)
        );
    }

    #[test]
    fn unterminated_single_quote_is_error() {
        assert_eq!(
            parse_line("echo 'hello"),
            Err(ParseError::UnterminatedQuote)
        );
    }

    #[test]
    fn unterminated_quote_with_trailing_backslash_is_error() {
        assert_eq!(
            parse_line("echo \"hello\\"),
            Err(ParseError::UnterminatedQuote)
        );
    }

    #[test]
    fn parses_stdout_truncate_redirect() {
        assert_eq!(
            parse_line("echo hi > out.txt"),
            Ok(Some(Command {
                program: "echo".into(),
                args: vec!["hi".into()],
                redirects: vec![Redirection {
                    stream: Stream::Stdout,
                    mode: RedirectMode::Truncate,
                    target: "out.txt".into(),
                }],
            }))
        );
    }

    #[test]
    fn parses_stdout_append_and_stderr_redirects() {
        assert_eq!(
            parse_line("echo hi 1>> out.txt 2> err.txt"),
            Ok(Some(Command {
                program: "echo".into(),
                args: vec!["hi".into()],
                redirects: vec![
                    Redirection {
                        stream: Stream::Stdout,
                        mode: RedirectMode::Append,
                        target: "out.txt".into(),
                    },
                    Redirection {
                        stream: Stream::Stderr,
                        mode: RedirectMode::Truncate,
                        target: "err.txt".into(),
                    },
                ],
            }))
        );
    }

    #[test]
    fn parses_stderr_append_redirect() {
        assert_eq!(
            parse_line("ls /nope 2>> err.txt"),
            Ok(Some(Command {
                program: "ls".into(),
                args: vec!["/nope".into()],
                redirects: vec![Redirection {
                    stream: Stream::Stderr,
                    mode: RedirectMode::Append,
                    target: "err.txt".into(),
                }],
            }))
        );
    }

    #[test]
    fn missing_redirect_target_is_error() {
        assert_eq!(
            parse_line("echo hi >"),
            Err(ParseError::MissingRedirectTarget)
        );
    }
}
