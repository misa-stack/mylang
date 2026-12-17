use crate::ast::{Expr, Operator, Statement, Type, UnaryOperator};
use crate::lexer::Token;

// Helper functions

fn consume(tokens: &[Token], position: &mut usize, expected: Token) -> bool {
    if tokens.get(*position) == Some(&expected) {
        *position += 1;
        true
    } else {
        false
    }
}

fn expect(tokens: &[Token], position: &mut usize, expected: Token) -> Result<(), String> {
    if consume(tokens, position, expected) {
        Ok(())
    } else {
        Err(format!(
            "Unexpected token {:?} at position {}",
            tokens.get(*position),
            *position
        ))
    }
}

fn expect_identifier(tokens: &[Token], position: &mut usize) -> Result<String, String> {
    if let Some(Token::Identifier(name)) = tokens.get(*position) {
        *position += 1;

        Ok(name.clone())
    } else {
        Err("Expected identifier".into())
    }
}

// Type parsing

fn parse_type(tokens: &[Token], position: &mut usize) -> Result<Type, String> {
    let var_type = match tokens.get(*position) {
        Some(Token::Int) => Type::Int,
        Some(Token::StringType) => Type::String,
        Some(Token::Void) => Type::Void,

        _ => {
            return Err(format!("Expected type at position {}", *position));
        }
    };

    *position += 1;

    Ok(var_type)
}

// Expressions

fn parse_value(tokens: &[Token], position: &mut usize) -> Result<Expr, String> {
    match tokens.get(*position) {
        Some(Token::Number(number)) => {
            *position += 1;

            Ok(Expr::Number(*number))
        }

        Some(Token::StringLiteral(value)) => {
            *position += 1;

            Ok(Expr::String(value.clone()))
        }

        Some(Token::Identifier(_)) => {
            let name = expect_identifier(tokens, position)?;

            if matches!(tokens.get(*position), Some(Token::LeftParen)) {
                let arguments = parse_arguments(tokens, position)?;

                Ok(Expr::Call { name, arguments })
            } else {
                Ok(Expr::Identifier(name))
            }
        }

        Some(Token::LeftParen) => {
            *position += 1;

            let expr = parse_expression(tokens, position)?;

            expect(tokens, position, Token::RightParen)?;

            Ok(expr)
        }

        _ => Err("Expected expression value".into()),
    }
}

fn parse_unary(tokens: &[Token], position: &mut usize) -> Result<Expr, String> {
    if consume(tokens, position, Token::Minus) {
        let operand = parse_unary(tokens, position)?;

        return Ok(Expr::Unary {
            operator: UnaryOperator::Negate,
            operand: Box::new(operand),
        });
    }

    parse_value(tokens, position)
}

fn peek_operator(token: Option<&Token>) -> Option<Operator> {
    match token {
        Some(Token::Plus) => Some(Operator::Add),
        Some(Token::Minus) => Some(Operator::Subtract),
        Some(Token::Star) => Some(Operator::Multiply),
        Some(Token::Slash) => Some(Operator::Divide),
        Some(Token::Percent) => Some(Operator::Modulo),

        _ => None,
    }
}

fn parse_expression(tokens: &[Token], position: &mut usize) -> Result<Expr, String> {
    parse_binary(tokens, position, 0)
}

fn parse_binary(tokens: &[Token], position: &mut usize, min_priority: u8) -> Result<Expr, String> {
    let mut left = parse_unary(tokens, position)?;

    while let Some(operator) = peek_operator(tokens.get(*position)) {
        let priority = operator.priority();

        if priority < min_priority {
            break;
        }

        *position += 1;

        let right = parse_binary(tokens, position, priority + 1)?;

        left = Expr::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        };
    }

    Ok(left)
}

// Variable declarations

fn parse_let(tokens: &[Token], position: &mut usize) -> Result<Statement, String> {
    expect(tokens, position, Token::Let)?;

    let var_type = parse_type(tokens, position)?;
    let name = expect_identifier(tokens, position)?;

    expect(tokens, position, Token::Equal)?;

    let value = parse_expression(tokens, position)?;

    expect(tokens, position, Token::Semicolon)?;

    Ok(Statement::Let {
        name,
        var_type,
        value,
    })
}

// Function arguments

fn parse_arguments(tokens: &[Token], position: &mut usize) -> Result<Vec<Expr>, String> {
    expect(tokens, position, Token::LeftParen)?;

    let mut arguments = Vec::new();

    if !consume(tokens, position, Token::RightParen) {
        loop {
            arguments.push(parse_expression(tokens, position)?);

            if !consume(tokens, position, Token::Comma) {
                break;
            }
        }

        expect(tokens, position, Token::RightParen)?;
    }

    Ok(arguments)
}

// Function declarations

fn parse_fn(tokens: &[Token], position: &mut usize) -> Result<Statement, String> {
    expect(tokens, position, Token::Fn)?;

    let return_type = parse_type(tokens, position)?;
    let name = expect_identifier(tokens, position)?;

    expect(tokens, position, Token::LeftParen)?;

    let mut parameters = Vec::new();

    if !consume(tokens, position, Token::RightParen) {
        loop {
            let param_type = parse_type(tokens, position)?;
            let param_name = expect_identifier(tokens, position)?;

            parameters.push((param_type, param_name));

            if !consume(tokens, position, Token::Comma) {
                break;
            }
        }

        expect(tokens, position, Token::RightParen)?;
    }

    expect(tokens, position, Token::LeftBrace)?;

    let mut body = Vec::new();

    while !consume(tokens, position, Token::RightBrace) {
        if matches!(tokens.get(*position), Some(Token::Eof) | None) {
            return Err("Expected '}'".into());
        }

        body.push(parse_statement(tokens, position, true)?);
    }

    Ok(Statement::Function {
        name,
        return_type,
        parameters,
        body,
    })
}

// Return statements

fn parse_return(tokens: &[Token], position: &mut usize) -> Result<Statement, String> {
    expect(tokens, position, Token::Return)?;

    if consume(tokens, position, Token::Semicolon) {
        return Ok(Statement::Return(None));
    }

    let value = parse_expression(tokens, position)?;

    expect(tokens, position, Token::Semicolon)?;

    Ok(Statement::Return(Some(value)))
}

// Assignment or function call

fn parse_identifier(tokens: &[Token], position: &mut usize) -> Result<Statement, String> {
    let name = expect_identifier(tokens, position)?;

    let statement = match tokens.get(*position) {
        Some(Token::Equal) => {
            *position += 1;

            let value = parse_expression(tokens, position)?;

            Statement::Assign { name, value }
        }

        Some(Token::LeftParen) => {
            let arguments = parse_arguments(tokens, position)?;

            Statement::Call(Expr::Call { name, arguments })
        }

        _ => {
            return Err("Expected assignment or function call".into());
        }
    };

    expect(tokens, position, Token::Semicolon)?;

    Ok(statement)
}

// Statement parser

fn parse_statement(
    tokens: &[Token],
    position: &mut usize,
    inside_function: bool,
) -> Result<Statement, String> {
    match tokens.get(*position) {
        Some(Token::Let) => parse_let(tokens, position),

        Some(Token::Fn) => {
            if inside_function {
                return Err("Nested functions are not supported".into());
            }

            parse_fn(tokens, position)
        }

        Some(Token::Return) => {
            if !inside_function {
                return Err("Return outside function".into());
            }

            parse_return(tokens, position)
        }

        Some(Token::Identifier(_)) => parse_identifier(tokens, position),

        _ => Err(format!(
            "Unexpected token {:?} at position {}",
            tokens.get(*position),
            *position
        )),
    }
}

// Main parser

pub fn parse(tokens: &[Token]) -> Result<Vec<Statement>, String> {
    let mut position = 0;
    let mut statements = Vec::new();

    while position < tokens.len() {
        if consume(tokens, &mut position, Token::Eof) {
            if position == tokens.len() {
                return Ok(statements);
            }

            return Err("Unexpected tokens after EOF".into());
        }

        statements.push(parse_statement(tokens, &mut position, false)?);
    }

    Err("Expected end of input".into())
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    fn parse_source(source: &str) -> Result<Vec<Statement>, String> {
        let tokens = tokenize(source).unwrap();

        parse(&tokens)
    }

    #[test]
    fn accepts_typed_declaration() {
        assert_eq!(
            parse_source("let int x = 10;"),
            Ok(vec![Statement::Let {
                name: "x".into(),
                var_type: Type::Int,
                value: Expr::Number(10),
            }])
        );
    }

    #[test]
    fn accepts_string_declaration() {
        assert_eq!(
            parse_source(r#"let string x = "Hello";"#),
            Ok(vec![Statement::Let {
                name: "x".into(),
                var_type: Type::String,
                value: Expr::String("Hello".into()),
            }])
        );
    }

    #[test]
    fn accepts_typed_function() {
        assert_eq!(
            parse_source("fn int identity(int x) { return x; }"),
            Ok(vec![Statement::Function {
                name: "identity".into(),
                return_type: Type::Int,
                parameters: vec![(Type::Int, "x".into())],
                body: vec![Statement::Return(Some(Expr::Identifier("x".into())))],
            }])
        );
    }

    #[test]
    fn accepts_string_function() {
        assert!(parse_source("fn string identity(string x) { return x; }").is_ok());
    }

    fn binary(left: Expr, operator: Operator, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    #[test]
    fn groups_operators_and_parentheses() {
        use Expr::Number;
        use Operator::{Add, Multiply, Subtract};

        let cases = [
            (
                "10 + 20 * 3",
                binary(Number(10), Add, binary(Number(20), Multiply, Number(3))),
            ),
            (
                "(10 + 20) * 3",
                binary(binary(Number(10), Add, Number(20)), Multiply, Number(3)),
            ),
            (
                "10 - 5 - 2",
                binary(binary(Number(10), Subtract, Number(5)), Subtract, Number(2)),
            ),
        ];

        for (input, value) in cases {
            assert_eq!(
                parse_source(&format!("let int x = {input};")),
                Ok(vec![Statement::Let {
                    name: "x".into(),
                    var_type: Type::Int,
                    value,
                }])
            );
        }
    }

    #[test]
    fn accepts_unary_minus() {
        assert_eq!(
            parse_source("let int x = -5;"),
            Ok(vec![Statement::Let {
                name: "x".into(),
                var_type: Type::Int,
                value: Expr::Unary {
                    operator: UnaryOperator::Negate,
                    operand: Box::new(Expr::Number(5)),
                },
            }])
        );
    }

    #[test]
    fn rejects_missing_operand() {
        assert!(parse_source("let int x = 10 + ;").is_err());
    }

    #[test]
    fn rejects_return_outside_function() {
        assert!(parse_source("return;").is_err());
    }

    #[test]
    fn rejects_missing_types() {
        assert!(parse_source("let x = 10;").is_err());
        assert!(parse_source("fn main() {}").is_err());
        assert!(parse_source("fn int add(a, b) {}").is_err());
    }
}
