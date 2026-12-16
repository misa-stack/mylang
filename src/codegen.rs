use crate::ast::{Expr, Operator, Statement, UnaryOperator};

// Program generation

pub fn generate_rust(statements: &[Statement]) -> Result<String, String> {
    match statements {
        [
            Statement::Function {
                name,
                parameters,
                body,
            },
        ] => emit_function(name, parameters, body),

        _ => Err("Expected one main function".into()),
    }
}

// Function generation

fn emit_function(name: &str, parameters: &[String], body: &[Statement]) -> Result<String, String> {
    if name != "main" || !parameters.is_empty() {
        return Err("Expected a parameterless main function".into());
    }

    let mut source = format!("fn {name}() {{\n");

    for statement in body {
        let statement = emit_statement(statement)?;
        source.push_str(&format!("    {statement}\n"));
    }

    source.push_str("}\n");

    Ok(source)
}

// Statement generation

fn emit_statement(statement: &Statement) -> Result<String, String> {
    match statement {
        Statement::Let { name, value } => {
            let name = rust_name(name);
            let value = emit_expr(value)?;

            Ok(format!("let mut {name}: i64 = {value};"))
        }

        Statement::Assign { name, value } => {
            let name = rust_name(name);
            let value = emit_expr(value)?;

            Ok(format!("{name} = {value};"))
        }

        Statement::Call(Expr::Call { name, arguments }) if name == "print" => {
            let [argument] = arguments.as_slice() else {
                return Err("print expects one argument".into());
            };

            let value = emit_expr(argument)?;

            Ok(format!("println!(\"{{}}\", {value});"))
        }

        _ => Err("Unsupported statement".into()),
    }
}

// Expression generation

fn emit_expr(expr: &Expr) -> Result<String, String> {
    match expr {
        Expr::Number(number) => Ok(format!("{number}i64")),

        Expr::Identifier(name) => Ok(rust_name(name)),

        Expr::Unary {
            operator: UnaryOperator::Negate,
            operand,
        } => Ok(format!("-{}", emit_operand(operand)?)),

        Expr::Binary {
            left,
            operator,
            right,
        } => {
            let operator = match operator {
                Operator::Add => '+',
                Operator::Subtract => '-',
                Operator::Multiply => '*',
                Operator::Divide => '/',
                Operator::Modulo => '%',
            };

            let left = emit_operand(left)?;
            let right = emit_operand(right)?;

            Ok(format!("{left} {operator} {right}"))
        }

        Expr::Call { .. } => Err("Unsupported function call".into()),
    }
}

// Helper functions

fn emit_operand(expr: &Expr) -> Result<String, String> {
    let source = emit_expr(expr)?;

    match expr {
        Expr::Binary { .. } | Expr::Unary { .. } => Ok(format!("({source})")),

        _ => Ok(source),
    }
}

fn rust_name(name: &str) -> String {
    format!("mylang_{name}")
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexer, parser, semantic};

    #[test]
    fn generates_integer_declarations_and_print() {
        let tokens =
            lexer::tokenize("fn main() { let x = 10 + 20 * 3; let type = x; print(type); }")
                .unwrap();

        let statements = parser::parse(&tokens).unwrap();
        semantic::check_program(&statements).unwrap();

        assert_eq!(
            generate_rust(&statements),
            Ok(concat!(
                "fn main() {\n",
                "    let mut mylang_x: i64 = 10i64 + (20i64 * 3i64);\n",
                "    let mut mylang_type: i64 = mylang_x;\n",
                "    println!(\"{}\", mylang_type);\n",
                "}\n",
            )
            .into())
        );
    }

    #[test]
    fn generates_variable_reassignment() {
        let tokens = lexer::tokenize("fn main() { let x = 10; x = 20; print(x); }").unwrap();

        let statements = parser::parse(&tokens).unwrap();
        semantic::check_program(&statements).unwrap();

        assert_eq!(
            generate_rust(&statements),
            Ok(concat!(
                "fn main() {\n",
                "    let mut mylang_x: i64 = 10i64;\n",
                "    mylang_x = 20i64;\n",
                "    println!(\"{}\", mylang_x);\n",
                "}\n",
            )
            .into())
        );
    }
}
