use std::collections::{HashMap, HashSet};

use crate::ast::{Expr, Statement, Type};

struct FunctionSignature {
    parameter_types: Vec<Type>,
    return_type: Type,
}

type Functions = HashMap<String, FunctionSignature>;
type Variables = HashMap<String, Type>;

pub fn check_program(statements: &[Statement]) -> Result<(), String> {
    let mut functions = Functions::new();

    // First pass: collect function signatures

    for statement in statements {
        let Statement::Function {
            name,
            return_type,
            parameters,
            ..
        } = statement
        else {
            return Err("Expected top-level function declaration".into());
        };

        if name == "print" || functions.contains_key(name) {
            return Err(format!("Duplicate function {name}"));
        }

        if name == "main" && (*return_type != Type::Void || !parameters.is_empty()) {
            return Err("Expected fn void main()".into());
        }

        let mut seen = HashSet::new();
        let mut parameter_types = Vec::new();

        for (param_type, param_name) in parameters {
            if *param_type == Type::Void {
                return Err(format!("Parameter {param_name} cannot have type void"));
            }

            if !seen.insert(param_name.clone()) {
                return Err(format!(
                    "Duplicate parameter {param_name} in function {name}"
                ));
            }

            parameter_types.push(*param_type);
        }

        functions.insert(
            name.clone(),
            FunctionSignature {
                parameter_types,
                return_type: *return_type,
            },
        );
    }

    if !functions.contains_key("main") {
        return Err("Missing main function".into());
    }

    // Second pass: check function bodies

    for statement in statements {
        if let Statement::Function {
            name,
            return_type,
            parameters,
            body,
        } = statement
        {
            let mut variables = Variables::new();

            for (param_type, param_name) in parameters {
                variables.insert(param_name.clone(), *param_type);
            }

            let mut has_return = false;

            for statement in body {
                check_statement(statement, &mut variables, &functions, *return_type)?;

                if matches!(statement, Statement::Return(Some(_))) {
                    has_return = true;
                }
            }

            if *return_type != Type::Void && !has_return {
                return Err(format!("Function {name} must return {return_type}"));
            }
        }
    }

    Ok(())
}

// Type comparison

fn expect_type(expected: Type, actual: Type) -> Result<(), String> {
    if expected == actual {
        Ok(())
    } else {
        Err(format!("Expected type {expected}, found {actual}"))
    }
}

// Statement validation

fn check_statement(
    statement: &Statement,
    variables: &mut Variables,
    functions: &Functions,
    return_type: Type,
) -> Result<(), String> {
    match statement {
        Statement::Let {
            name,
            var_type,
            value,
        } => {
            if *var_type == Type::Void {
                return Err("Variables cannot have type void".into());
            }

            let actual_type = check_expr(value, variables, functions)?;

            expect_type(*var_type, actual_type)?;

            variables.insert(name.clone(), *var_type);
        }

        Statement::Assign { name, value } => {
            let var_type = variables
                .get(name)
                .copied()
                .ok_or_else(|| format!("Unknown variable {name}"))?;

            let actual_type = check_expr(value, variables, functions)?;

            expect_type(var_type, actual_type)?;
        }

        Statement::Call(expr) => {
            check_expr(expr, variables, functions)?;
        }

        Statement::Return(value) => match value {
            Some(expr) => {
                if return_type == Type::Void {
                    return Err("Void function cannot return a value".into());
                }

                let actual_type = check_expr(expr, variables, functions)?;

                expect_type(return_type, actual_type)?;
            }

            None => {
                if return_type != Type::Void {
                    return Err("Expected return value".into());
                }
            }
        },

        Statement::Function { .. } => {
            return Err("Nested functions are not supported".into());
        }
    }

    Ok(())
}

// Expression type checking

fn check_expr(expr: &Expr, variables: &Variables, functions: &Functions) -> Result<Type, String> {
    match expr {
        Expr::Number(_) => Ok(Type::Int),

        Expr::String(_) => Ok(Type::String),

        Expr::Identifier(name) => variables
            .get(name)
            .copied()
            .ok_or_else(|| format!("Unknown variable {name}")),

        Expr::Unary { operand, .. } => {
            let operand_type = check_expr(operand, variables, functions)?;

            expect_type(Type::Int, operand_type)?;

            Ok(Type::Int)
        }

        Expr::Binary { left, right, .. } => {
            let left_type = check_expr(left, variables, functions)?;

            let right_type = check_expr(right, variables, functions)?;

            // Arithmetic currently accepts integers only.

            expect_type(Type::Int, left_type)?;
            expect_type(Type::Int, right_type)?;

            Ok(Type::Int)
        }

        Expr::Call { name, arguments } => {
            // Built-in print supports integers and strings.

            if name == "print" {
                let [argument] = arguments.as_slice() else {
                    return Err(format!(
                        "Function print expects 1 argument, got {}",
                        arguments.len()
                    ));
                };

                let argument_type = check_expr(argument, variables, functions)?;

                return match argument_type {
                    Type::Int | Type::String => Ok(Type::Void),

                    Type::Void => Err("Cannot print a void value".into()),
                };
            }

            // Custom functions

            let signature = functions
                .get(name)
                .ok_or_else(|| format!("Unknown function {name}"))?;

            if arguments.len() != signature.parameter_types.len() {
                return Err(format!(
                    "Function {name} expects {} arguments, got {}",
                    signature.parameter_types.len(),
                    arguments.len()
                ));
            }

            for (argument, expected_type) in arguments.iter().zip(signature.parameter_types.iter())
            {
                let actual_type = check_expr(argument, variables, functions)?;

                expect_type(*expected_type, actual_type)?;
            }

            Ok(signature.return_type)
        }
    }
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexer, parser};

    fn check_source(source: &str) -> Result<(), String> {
        let tokens = lexer::tokenize(source).unwrap();
        let statements = parser::parse(&tokens)?;

        check_program(&statements)
    }

    #[test]
    fn accepts_typed_variables() {
        assert!(
            check_source(
                "fn void main() {
                let int x = 10;
                let int y = x + 5;
                x = y;
                print(x);
            }"
            )
            .is_ok()
        );
    }

    #[test]
    fn accepts_typed_functions() {
        assert!(
            check_source(
                "fn int add(int a, int b) {
                return a + b;
            }
            fn void main() {
                let int x = add(10, 20);
                print(x);
            }"
            )
            .is_ok()
        );
    }

    #[test]
    fn accepts_string_variables() {
        assert!(
            check_source(
                r#"fn void main() {
                let string x = "Hello";
                x = "World";
                print(x);
            }"#
            )
            .is_ok()
        );
    }

    #[test]
    fn accepts_string_functions() {
        assert!(
            check_source(
                r#"fn string identity(string x) {
                return x;
            }
            fn void main() {
                let string value = identity("Hello");
                print(value);
            }"#
            )
            .is_ok()
        );
    }

    #[test]
    fn rejects_string_in_int_variable() {
        assert!(
            check_source(
                r#"fn void main() {
                let int x = "Hello";
            }"#
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_int_in_string_variable() {
        assert!(
            check_source(
                "fn void main() {
                let string x = 10;
            }"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_invalid_string_reassignment() {
        assert!(
            check_source(
                r#"fn void main() {
                let string x = "Hello";
                x = 10;
            }"#
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_invalid_string_return() {
        assert!(
            check_source(
                "fn string f() { return 10; }
             fn void main() {}"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_invalid_string_argument() {
        assert!(
            check_source(
                "fn string f(string x) { return x; }
             fn void main() { f(10); }"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_string_arithmetic() {
        assert!(
            check_source(
                r#"fn void main() {
                let int x = "Hello" - 10;
            }"#
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_void_variables() {
        assert!(
            check_source(
                "fn void main() {
                let void x = 10;
            }"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_void_parameters() {
        assert!(
            check_source(
                "fn void f(void x) {}
             fn void main() {}"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_invalid_assignment() {
        assert!(
            check_source(
                "fn void main() {
                let int x = print(10);
            }"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_missing_return() {
        assert!(
            check_source(
                "fn int f() {}
             fn void main() {}"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_invalid_return() {
        assert!(check_source("fn void main() { return 10; }").is_err());
    }

    #[test]
    fn rejects_bare_return_in_int_function() {
        assert!(
            check_source(
                "fn int f() { return; }
             fn void main() {}"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_unknown_variable() {
        assert!(
            check_source(
                "fn void main() {
                let int x = y;
            }"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_unknown_function() {
        assert!(check_source("fn void main() { missing(); }").is_err());
    }

    #[test]
    fn rejects_invalid_argument_count() {
        assert!(
            check_source(
                "fn int add(int a, int b) {
                return a + b;
            }
            fn void main() {
                add(10);
            }"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_wrong_argument_type() {
        assert!(
            check_source(
                "fn int f(int x) { return x; }
             fn void main() { f(print(10)); }"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_invalid_main() {
        assert!(check_source("fn int main() { return 1; }").is_err());

        assert!(check_source("fn void main(int x) {}").is_err());
    }

    #[test]
    fn rejects_missing_main() {
        assert!(check_source("fn void f() {}").is_err());
    }

    #[test]
    fn rejects_duplicate_functions_and_parameters() {
        for source in [
            "fn void f() {} fn void f() {} fn void main() {}",
            "fn void f(int x, int x) {} fn void main() {}",
            "fn void print(int x) {} fn void main() {}",
        ] {
            assert!(check_source(source).is_err());
        }
    }

    #[test]
    fn isolates_function_scopes() {
        assert!(
            check_source(
                "fn void f() { let int x = 10; }
             fn void main() { print(x); }"
            )
            .is_err()
        );
    }

    #[test]
    fn supports_forward_calls_and_recursion() {
        assert!(
            check_source(
                "fn void main() { print(add(1, 2)); }
             fn int add(int a, int b) { return a + b; }"
            )
            .is_ok()
        );

        assert!(
            check_source(
                "fn int recur(int x) { return recur(x); }
             fn void main() {}"
            )
            .is_ok()
        );
    }

    #[test]
    fn rejects_void_arithmetic() {
        assert!(
            check_source(
                "fn void main() {
                let int x = 10 + print(20);
            }"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_printing_void() {
        assert!(
            check_source(
                "fn void main() {
                print(print(10));
            }"
            )
            .is_err()
        );
    }
}
