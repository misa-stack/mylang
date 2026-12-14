mod ast;
mod codegen;
mod lexer;
mod parser;
mod semantic;

fn main() {
    for (input, show_rust) in [
        ("nvm bracho + 124 ;", false),
        ("let x =    10 + 20;", false),
        ("let x = -12310 + 20 * 124-124 ;", false),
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
                    if show_rust {
                        match codegen::generate_rust(&statements) {
                            Ok(source) => println!("Generated Rust:\n{source}"),
                            Err(error) => eprintln!("Code generation error: {error}"),
                        }
                    }
                }
                Err(error) => println!("Semantic error: {error}"),
            },
            Err(error) => println!("Syntax error: {error}"),
        }
    }
}
