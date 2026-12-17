#[derive(Debug, PartialEq, Eq)]
pub enum LexerError {
    UnexpectedCharacter(char),
    IntegerOverflow(String),
    UnterminatedString,
    InvalidEscape(char),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Number(i64),
    StringLiteral(String),
    Identifier(String),

    // Keywords
    Let,
    Fn,
    Return,

    // Types
    Int,
    StringType,
    Void,

    // Arithmetic operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    // Assignment
    Equal,

    // Delimiters
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Semicolon,
    Comma,

    Eof,
}

fn classify(buffer: &str) -> Token {
    match buffer {
        // Keywords
        "let" | "hmm" => Token::Let,
        "fn" | "recepie" => Token::Fn,
        "return" | "yeet" => Token::Return,

        // Types
        "int" | "number" => Token::Int,
        "string" | "yapping" => Token::StringType,
        "void" | "nah" => Token::Void,

        // Built-in function aliases
        "yap" => Token::Identifier("print".into()),

        _ => Token::Identifier(buffer.to_string()),
    }
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, LexerError> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        // Whitespace

        if c.is_whitespace() {
            continue;
        }

        // Strings

        if c == '"' {
            let mut value = String::new();

            loop {
                match chars.next() {
                    Some('"') => break,

                    Some('\\') => match chars.next() {
                        Some('n') => value.push('\n'),
                        Some('t') => value.push('\t'),
                        Some('r') => value.push('\r'),
                        Some('"') => value.push('"'),
                        Some('\\') => value.push('\\'),
                        Some('0') => value.push('\0'),

                        Some(c) => {
                            return Err(LexerError::InvalidEscape(c));
                        }

                        None => {
                            return Err(LexerError::UnterminatedString);
                        }
                    },

                    Some(c) => value.push(c),

                    None => {
                        return Err(LexerError::UnterminatedString);
                    }
                }
            }

            tokens.push(Token::StringLiteral(value));
            continue;
        }

        // Identifiers and keywords

        if c.is_ascii_alphabetic() || c == '_' {
            let mut buffer = String::from(c);

            while let Some(&next) = chars.peek() {
                if next.is_ascii_alphanumeric() || next == '_' {
                    buffer.push(chars.next().unwrap());
                } else {
                    break;
                }
            }

            tokens.push(classify(&buffer));
        }
        // Numbers
        else if c.is_ascii_digit() {
            let mut buffer = String::from(c);

            while let Some(&next) = chars.peek() {
                if next.is_ascii_digit() {
                    buffer.push(chars.next().unwrap());
                } else {
                    break;
                }
            }

            let number = buffer
                .parse::<i64>()
                .map_err(|_| LexerError::IntegerOverflow(buffer))?;

            tokens.push(Token::Number(number));
        }
        // Symbols
        else {
            match c {
                '+' => tokens.push(Token::Plus),
                '-' => tokens.push(Token::Minus),
                '*' => tokens.push(Token::Star),
                '/' => tokens.push(Token::Slash),
                '%' => tokens.push(Token::Percent),
                '=' => tokens.push(Token::Equal),

                '(' => tokens.push(Token::LeftParen),
                ')' => tokens.push(Token::RightParen),
                '{' => tokens.push(Token::LeftBrace),
                '}' => tokens.push(Token::RightBrace),
                ';' => tokens.push(Token::Semicolon),
                ',' => tokens.push(Token::Comma),

                _ => return Err(LexerError::UnexpectedCharacter(c)),
            }
        }
    }

    tokens.push(Token::Eof);

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_without_spaces_around_symbols() {
        assert_eq!(
            tokenize("let int x=10+20;"),
            Ok(vec![
                Token::Let,
                Token::Int,
                Token::Identifier("x".into()),
                Token::Equal,
                Token::Number(10),
                Token::Plus,
                Token::Number(20),
                Token::Semicolon,
                Token::Eof,
            ])
        );
    }

    #[test]
    fn recognizes_types() {
        assert_eq!(
            tokenize("int string void integer"),
            Ok(vec![
                Token::Int,
                Token::StringType,
                Token::Void,
                Token::Identifier("integer".into()),
                Token::Eof,
            ])
        );
    }

    #[test]
    fn tokenizes_strings() {
        assert_eq!(
            tokenize(r#"let string x = "Hello world";"#),
            Ok(vec![
                Token::Let,
                Token::StringType,
                Token::Identifier("x".into()),
                Token::Equal,
                Token::StringLiteral("Hello world".into()),
                Token::Semicolon,
                Token::Eof,
            ])
        );
    }

    #[test]
    fn tokenizes_empty_string() {
        assert_eq!(
            tokenize(r#""""#),
            Ok(vec![Token::StringLiteral(String::new()), Token::Eof,])
        );
    }

    #[test]
    fn tokenizes_escaped_strings() {
        assert_eq!(
            tokenize(r#""Hello\nWorld\t\"test\"""#),
            Ok(vec![
                Token::StringLiteral("Hello\nWorld\t\"test\"".into()),
                Token::Eof,
            ])
        );
    }

    #[test]
    fn rejects_unterminated_string() {
        assert_eq!(tokenize("\"Hello"), Err(LexerError::UnterminatedString));
    }

    #[test]
    fn rejects_invalid_escape() {
        assert_eq!(
            tokenize(r#""Hello\q""#),
            Err(LexerError::InvalidEscape('q'))
        );
    }

    #[test]
    fn supports_meme_syntax() {
        assert_eq!(
            tokenize(
                r#"recepie nah main() {
                    hmm yapping x = "Hello";
                    yap(x);
                }"#
            ),
            tokenize(
                r#"fn void main() {
                    let string x = "Hello";
                    print(x);
                }"#
            )
        );
    }

    #[test]
    fn rejects_invalid_character() {
        assert_eq!(
            tokenize("let int x=@;"),
            Err(LexerError::UnexpectedCharacter('@'))
        );
    }

    #[test]
    fn rejects_integer_overflow() {
        let overflow = "9223372036854775808";

        assert_eq!(
            tokenize("9223372036854775807"),
            Ok(vec![Token::Number(i64::MAX), Token::Eof])
        );

        assert_eq!(
            tokenize(overflow),
            Err(LexerError::IntegerOverflow(overflow.into()))
        );
    }
}
