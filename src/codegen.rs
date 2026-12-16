use crate::ast::{Expr, Operator, Statement, UnaryOperator};

pub fn generate_rust(statements: &[Statement]) -> Result<String, String> {
    let body = match statements {
        [
            Statement::Function {
                name,
                parameters,
                body,
            },
        ] if name == "main" && parameters.is_empty() => body,
        _ => return Err("Rust generation expects one parameterless main function".into()),
    };

    let mut source = String::from("fn main() {\n");
    for statement in body {
        match statement {
            Statement::Let { name, value } => {
                let name = rust_name(name);
                let value = emit_expr(value)?;
                source.push_str(&format!("    let mut {name}: i64 = {value};\n"));
            }
            Statement::Assign { name, value } => {
                let name = rust_name(name);
                let value = emit_expr(value)?;

                source.push_str(&format!("   {name} = {value};\n"));
            }
            Statement::Call(Expr::Call { name, arguments }) if name == "print" => {
                let [argument] = arguments.as_slice() else {
                    return Err("print expects one argument".into());
                };
                let value = emit_expr(argument)?;
                source.push_str(&format!("    println!(\"{{}}\", {value});\n"));
            }
            _ => return Err("Rust generation supports let and print statements in main".into()),
        }
    }
    source.push_str("}\n");
    Ok(source)
}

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
        Expr::Call { .. } => Err("Rust generation supports print as a statement in main".into()),
    }
}

fn emit_operand(expr: &Expr) -> Result<String, String> {
    let source = emit_expr(expr)?;
    match expr {
        Expr::Binary { .. } | Expr::Unary { .. } => Ok(format!("({source})")),
        _ => Ok(source),
    }
}

fn rust_name(name: &str) -> String {
    // A mylang identifier like `type` can be a Rust keyword.
    format!("mylang_{name}")
}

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
                "    let mylang_x: i64 = 10i64 + (20i64 * 3i64);\n",
                "    let mylang_type: i64 = mylang_x;\n",
                "    println!(\"{}\", mylang_type);\n",
                "}\n",
            )
            .into())
        );
    }

    #[test]
    fn rejects_assignments_in_the_first_backend() {
        let tokens = lexer::tokenize("fn main() { let x = 10; x = 20; }").unwrap();
        let statements = parser::parse(&tokens).unwrap();
        semantic::check_program(&statements).unwrap();

        assert_eq!(
            generate_rust(&statements),
            Err("Rust generation supports let and print statements in main".into())
        );
    }
}
