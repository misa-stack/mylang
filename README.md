# mylang

![Language](https://img.shields.io/badge/written%20in-Rust-orange?logo=rust&logoColor=white)
![Status](https://img.shields.io/badge/status-in%20development-blue)

**A small, Rust-inspired compiled programming language built from scratch in Rust.**

## Why I started this project

I started this project to understand what actually happens between writing a line of code and running a native executable. Instead of just learning how to use programming languages, I want to learn how to build one.

My goal is to explore compiler design while improving my understanding of Rust, ownership, memory management, recursion, algorithms and data structures. This is primarily an educational project, not an attempt to replace Rust or C++.

## Language syntax

The language currently uses a minimal Rust-inspired syntax:

```rust
fn add(a,b) {
    return a+b;
}

fn main() {
    let x=10;
    let y=-20;
    let result=add(x,y);

    result=result*2;
    print(result);
}
```

This example illustrates syntax supported by the compiler front end. Native execution currently supports one parameterless `main` containing `let` declarations, integer expressions and `print` calls.

Whitespace is optional wherever token boundaries are unambiguous: `let x=10+20;` and `let x = 10 + 20 ;` produce the same tokens. Keywords and identifiers still need to be distinguishable (`letx` is an identifier, not a declaration).

Unary negation supports numbers, variables and expressions, including `-5`, `-x`, `-(5+3)` and `10*-5`. The lexer emits a minus token; the parser distinguishes unary negation from binary subtraction.

## Compiler architecture

```mermaid
flowchart TD
    A[Source code] --> B[Lexer]
    B --> C[Parser]
    C --> D[Abstract Syntax Tree]
    D --> E[Semantic analysis]
    E --> F[Rust code generation]
    F --> G[rustc]
    G --> H[Native executable]
```

The final built-in demo follows this pipeline. It generates Rust source, compiles it with `rustc` and runs the resulting executable.

## Current progress

- [x] Lexer and token classification
- [x] Whitespace-independent tokenization using a peekable iterator
- [x] Syntax validation
- [x] Variable declarations and assignments
- [x] Arithmetic expressions and parentheses
- [x] Function declarations, parameters and calls
- [x] Return statements
- [x] Abstract syntax tree (AST)
- [x] Operator precedence and left associativity (precedence climbing)
- [x] Unary negation
- [x] Semantic analysis and isolated function scopes
- [x] Variable declaration and assignment validation
- [x] Function signature collection, forward calls and recursion
- [x] Function existence, argument count and duplicate declaration checks
- [x] Return value and void call validation
- [ ] Structured lexer errors (replace panics with `Result`)
- [ ] Source locations for diagnostics
- [ ] Static type system
- [x] Rust code generation and native execution for the built-in demo
- [ ] Conditions and loops
- [ ] Standard library and compiler optimizations

The front end supports the broader syntax described above. The native backend supports the subset used in the final demo.

## Project structure

```text
mylang/
├── Cargo.toml
└── src/
    ├── main.rs      # Entry point and compiler front-end demonstration
    ├── lexer.rs     # Converts source code into tokens
    ├── parser.rs    # Builds the AST from tokens
    ├── ast.rs       # Expressions, statements and operators
    ├── semantic.rs  # Checks scopes, declarations and function calls
    ├── codegen.rs   # Emits Rust source from the AST
    └── runner.rs    # Compiles and runs the generated Rust
```

## Getting started

You need Rust and Cargo installed. From the project directory, run:

```bash
cargo run
```

To check whether the Rust project compiles:

```bash
cargo check
```

To run the unit tests:

```bash
cargo test
```

The final `cargo run` demo prints `70` under `Program output`. It uses `rustc` from your `PATH` and cleans up its temporary source file and executable after the run. A command-line interface for compiling mylang source files is planned.

## Design philosophy

- **KISS — Keep It Simple, Stupid.** Prefer simple, understandable implementations.
- **DRY — Don't Repeat Yourself.** Reuse shared compiler logic where appropriate.
- **YAGNI — You Aren't Gonna Need It.** Implement features when they become necessary, rather than designing everything in advance.
- **Learn by building.** Write the core compiler components myself and understand the decisions behind them.

## First major milestone

Compile a complete program written in mylang into a working native executable.

The goal is not just to make a language that works, but to understand why it works.
