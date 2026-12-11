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
    #[error("syntax error: missing pipe target")]
    EmptyPipeSegment,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Pipeline {
    pub commands: Vec<Command>,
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

pub fn parse_line(input: &str) -> Result<Option<Pipeline>, ParseError> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Ok(None);
    }

    let mut commands = Vec::new();
    let mut current = Vec::new();

    for token in tokens {
        if token == "|" {
            if current.is_empty() {
                return Err(ParseError::EmptyPipeSegment);
            }
            commands.push(parse_command(std::mem::take(&mut current))?);
        } else {
            current.push(token);
        }
    }

    if current.is_empty() {
        return Err(ParseError::EmptyPipeSegment);
    }
    commands.push(parse_command(current)?);

    Ok(Some(Pipeline { commands }))
}

fn parse_command(tokens: Vec<String>) -> Result<Command, ParseError> {
    let mut tokens = tokens.into_iter();
    let mut words = Vec::new();
    let mut redirects = Vec::new();

    while let Some(token) = tokens.next() {
        if let Some((stream, mode)) = parse_redirect(&token) {
            let target = tokens.next().ok_or(ParseError::MissingRedirectTarget)?;
            redirects.push(Redirection {
                stream,
                mode,
                target,
            });
        } else {
            words.push(token);
        }
    }

    let mut words = words.into_iter();
    let Some(program) = words.next() else {
        return Err(ParseError::EmptyPipeSegment);
    };

    Ok(Command {
        program,
        args: words.collect(),
        redirects,
    })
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
    use super::{Command, ParseError, Pipeline, RedirectMode, Redirection, Stream, parse_line};

    fn command(program: &str, args: &[&str]) -> Command {
        Command {
            program: program.to_string(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            redirects: Vec::new(),
        }
    }

    fn single(program: &str, args: &[&str]) -> Pipeline {
        Pipeline {
            commands: vec![command(program, args)],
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
            Ok(Some(single("echo", &["hello", "world"])))
        );
    }

    #[test]
    fn program_without_args() {
        assert_eq!(parse_line("echo"), Ok(Some(single("echo", &[]))));
    }

    #[test]
    fn keeps_spaces_in_single_quotes() {
        assert_eq!(
            parse_line("echo 'hello world'"),
            Ok(Some(single("echo", &["hello world"])))
        );
    }

    #[test]
    fn keeps_spaces_in_double_quotes() {
        assert_eq!(
            parse_line("echo \"hello world\""),
            Ok(Some(single("echo", &["hello world"])))
        );
    }

    #[test]
    fn backslash_escapes_space() {
        assert_eq!(
            parse_line("echo hello\\ world"),
            Ok(Some(single("echo", &["hello world"])))
        );
    }

    #[test]
    fn empty_quotes_produce_empty_argument() {
        assert_eq!(parse_line("echo ''"), Ok(Some(single("echo", &[""]))));
    }

    #[test]
    fn adjacent_quotes_join_into_one_argument() {
        assert_eq!(
            parse_line("echo \"a\"'b'"),
            Ok(Some(single("echo", &["ab"])))
        );
    }

    #[test]
    fn trailing_whitespace_is_ignored() {
        assert_eq!(
            parse_line("echo hi   \n"),
            Ok(Some(single("echo", &["hi"])))
        );
    }

    #[test]
    fn keeps_multiple_spaces_inside_quotes() {
        assert_eq!(
            parse_line("echo \"a  b\""),
            Ok(Some(single("echo", &["a  b"])))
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
            Ok(Some(Pipeline {
                commands: vec![Command {
                    program: "echo".into(),
                    args: vec!["hi".into()],
                    redirects: vec![Redirection {
                        stream: Stream::Stdout,
                        mode: RedirectMode::Truncate,
                        target: "out.txt".into(),
                    }],
                }],
            }))
        );
    }

    #[test]
    fn parses_stdout_append_and_stderr_redirects() {
        assert_eq!(
            parse_line("echo hi 1>> out.txt 2> err.txt"),
            Ok(Some(Pipeline {
                commands: vec![Command {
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
                }],
            }))
        );
    }

    #[test]
    fn parses_stderr_append_redirect() {
        assert_eq!(
            parse_line("ls /nope 2>> err.txt"),
            Ok(Some(Pipeline {
                commands: vec![Command {
                    program: "ls".into(),
                    args: vec!["/nope".into()],
                    redirects: vec![Redirection {
                        stream: Stream::Stderr,
                        mode: RedirectMode::Append,
                        target: "err.txt".into(),
                    }],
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

    #[test]
    fn parses_multi_stage_pipeline() {
        assert_eq!(
            parse_line("cat a | grep rust | wc -l"),
            Ok(Some(Pipeline {
                commands: vec![
                    command("cat", &["a"]),
                    command("grep", &["rust"]),
                    command("wc", &["-l"]),
                ],
            }))
        );
    }

    #[test]
    fn leading_pipe_is_error() {
        assert_eq!(parse_line("| echo hi"), Err(ParseError::EmptyPipeSegment));
    }

    #[test]
    fn trailing_pipe_is_error() {
        assert_eq!(parse_line("echo hi |"), Err(ParseError::EmptyPipeSegment));
    }

    #[test]
    fn double_pipe_is_error() {
        assert_eq!(
            parse_line("echo a | | wc -l"),
            Err(ParseError::EmptyPipeSegment)
        );
    }
}
