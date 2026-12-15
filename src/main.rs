mod ast;
mod codegen;
mod lexer;
mod parser;
mod read;
mod runner;
mod semantic;

use std::process::ExitCode;

fn main() -> ExitCode {
    let input = match read::read() {
        Ok(content) => content,
        Err(error) => {
            eprintln!("File error: {error}");
            return ExitCode::FAILURE;
        }
    };

    let tokens = match lexer::tokenize(&input) {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("Lexing error: {error:?}");
            return ExitCode::FAILURE;
        }
    };

    println!("Input:\n{input}");
    println!("Tokens: {tokens:#?}");

    let statements = match parser::parse(&tokens) {
        Ok(statements) => statements,
        Err(error) => {
            eprintln!("Syntax error: {error}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(error) = semantic::check_program(&statements) {
        eprintln!("Semantic error: {error}");
        return ExitCode::FAILURE;
    }

    println!("AST: {statements:#?}");

    if let Err(error) = run_generated(&statements) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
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
