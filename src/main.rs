mod ast;
mod codegen;
mod lexer;
mod parser;
mod runner;
mod semantic;

use std::process::ExitCode;

fn main() -> ExitCode {
    for (input, run_output) in [
        ("nvm bracho + 124 ;", false),
        ("let x =    10 + 20;", false),
        (
            "fn main() {let x = -12310 + 20 * (124 - 124) ; print(x);}",
            true,
        ),
        ("let x = 10 + 20 * 3 ; let y = ( 10 + 20 ) * 3 ;", false),
        (
            "fn main() { let x = 10 + 20 * 3; let y = x; print(y); }",
            true,
        ),
    ] {
        let tokens = match lexer::tokenize(input) {
            Ok(tokens) => tokens,
            Err(error) => {
                eprintln!("Lexing error: {error:?}");
                continue;
            }
        };
        println!("\nInput: {input}");
        println!("Tokens: {tokens:#?}");
        match parser::parse(&tokens) {
            Ok(statements) => match semantic::check_program(&statements) {
                Ok(()) => {
                    println!("AST: {statements:#?}");
                    if run_output && let Err(error) = run_generated(&statements) {
                        eprintln!("{error}");
                        return ExitCode::FAILURE;
                    }
                }
                Err(error) => println!("Semantic error: {error}"),
            },
            Err(error) => println!("Syntax error: {error}"),
        }
    }
    ExitCode::SUCCESS
}

fn run_generated(statements: &[ast::Statement]) -> Result<(), String> {
    let source = codegen::generate_rust(statements)
        .map_err(|error| format!("Code generation error: {error}"))?;
    println!("Generated Rust:\n{source}");
    let output = runner::compile_and_run(&source)?;
    print!("Program output:\n{output}");
    Ok(())
}
