use crate::ast::{Expr, Operator, Statement, Type, UnaryOperator};

// Program generation

pub fn generate_rust(statements: &[Statement]) -> Result<String, String> {
    let mut source = String::from("#![allow(unused_mut)]\n");

    let mut has_main = false;

    for statement in statements {
        match statement {
            Statement::Function {
                name,
                return_type,
                parameters,
                body,
            } => {
                if name == "main" {
                    has_main = true;
                }

                source.push_str(&emit_function(name, *return_type, parameters, body)?);
            }

            _ => {
                return Err("Expected function declaration".into());
            }
        }
    }

    if !has_main {
        return Err("Missing main function".into());
    }

    Ok(source)
}

// Type generation

fn rust_type(var_type: Type) -> &'static str {
    match var_type {
        Type::Int => "i64",
        Type::String => "String",
        Type::Void => "()",
    }
}

// Function generation

fn emit_function(
    name: &str,
    return_type: Type,
    parameters: &[(Type, String)],
    body: &[Statement],
) -> Result<String, String> {
    if name == "main" && (return_type != Type::Void || !parameters.is_empty()) {
        return Err("Invalid main function signature".into());
    }

    let name = rust_function_name(name);

    let parameters = parameters
        .iter()
        .map(|(param_type, param_name)| {
            format!("mut {}: {}", rust_name(param_name), rust_type(*param_type))
        })
        .collect::<Vec<_>>()
        .join(", ");

    let return_type = if return_type == Type::Void {
        String::new()
    } else {
        format!(" -> {}", rust_type(return_type))
    };

    let mut source = format!("fn {name}({parameters}){return_type} {{\n");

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
        Statement::Let {
            name,
            var_type,
            value,
        } => {
            let name = rust_name(name);
            let var_type = rust_type(*var_type);
            let value = emit_expr(value)?;

            Ok(format!("let mut {name}: {var_type} = {value};"))
        }

        Statement::Assign { name, value } => {
            let name = rust_name(name);
            let value = emit_expr(value)?;

            Ok(format!("{name} = {value};"))
        }

        Statement::Return(Some(value)) => {
            let value = emit_expr(value)?;

            Ok(format!("return {value};"))
        }

        Statement::Return(None) => Ok("return;".into()),

        Statement::Call(Expr::Call { name, arguments }) if name == "print" => {
            let [argument] = arguments.as_slice() else {
                return Err("print expects one argument".into());
            };

            let value = emit_expr(argument)?;

            Ok(format!("println!(\"{{}}\", {value});"))
        }

        Statement::Call(expr) => {
            let expr = emit_expr(expr)?;

            Ok(format!("{expr};"))
        }

        _ => Err("Unsupported statement".into()),
    }
}

// Expression generation

fn emit_expr(expr: &Expr) -> Result<String, String> {
    match expr {
        Expr::Number(number) => Ok(format!("{number}i64")),

        Expr::String(value) => Ok(format!("String::from({value:?})")),

        Expr::Identifier(name) => Ok(format!("{}.clone()", rust_name(name))),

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

        Expr::Call { name, arguments } => {
            if name == "print" {
                return Err("print cannot be used as a value".into());
            }

            let arguments = arguments
                .iter()
                .map(emit_expr)
                .collect::<Result<Vec<_>, _>>()?
                .join(", ");

            let name = rust_function_name(name);

            Ok(format!("crate::{name}({arguments})"))
        }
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

fn rust_function_name(name: &str) -> String {
    if name == "main" {
        String::from("main")
    } else {
        format!("mylang_fn_{name}")
    }
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexer, parser, semantic};

    fn generate(source: &str) -> String {
        let tokens = lexer::tokenize(source).unwrap();
        let statements = parser::parse(&tokens).unwrap();

        semantic::check_program(&statements).unwrap();

        generate_rust(&statements).unwrap()
    }

    #[test]
    fn generates_typed_variables() {
        let source = generate(
            "fn void main() {
                let int x = 10;
                print(x);
            }",
        );

        assert_eq!(
            source,
            concat!(
                "#![allow(unused_mut)]\n",
                "fn main() {\n",
                "    let mut mylang_x: i64 = 10i64;\n",
                "    println!(\"{}\", mylang_x.clone());\n",
                "}\n",
            )
        );
    }

    #[test]
    fn generates_typed_functions() {
        let source = generate(
            "fn int add(int a, int b) {
                return a + b;
            }

            fn void main() {
                print(add(10, 20));
            }",
        );

        assert!(source.contains("fn mylang_fn_add(mut mylang_a: i64, mut mylang_b: i64) -> i64"));

        assert!(source.contains("crate::mylang_fn_add(10i64, 20i64)"));
    }

    #[test]
    fn generates_variable_reassignment() {
        let source = generate(
            "fn void main() {
                let int x = 10;
                x = 20;
                print(x);
            }",
        );

        assert!(source.contains("mylang_x = 20i64;"));
    }

    #[test]
    fn generates_string_variables() {
        let source = generate(
            r#"fn void main() {
                let string x = "Hello";
                print(x);
            }"#,
        );

        assert!(source.contains(r#"let mut mylang_x: String = String::from("Hello");"#));
    }

    #[test]
    fn generates_string_functions() {
        let source = generate(
            r#"fn string identity(string x) {
                return x;
            }

            fn void main() {
                print(identity("Hello"));
            }"#,
        );

        assert!(source.contains("fn mylang_fn_identity(mut mylang_x: String) -> String"));

        assert!(source.contains(r#"crate::mylang_fn_identity(String::from("Hello"))"#));

        assert!(source.contains("return mylang_x.clone();"));
    }
}
