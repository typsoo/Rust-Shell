#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Normal,
    InSingleQuote,
    InDoubleQuote(bool),
    AfterBackslash,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("syntax error: unterminated quote")]
    UnterminatedQuote,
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
    let mut words = tokenize(input)?.into_iter();
    let Some(program) = words.next() else {
        return Ok(None);
    };

    Ok(Some(Command {
        program,
        args: words.collect(),
    }))
}
#[cfg(test)]
mod tests {
    use super::{Command, ParseError, parse_line};

    fn command(program: &str, args: &[&str]) -> Command {
        Command {
            program: program.to_string(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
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
}
