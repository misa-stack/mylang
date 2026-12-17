use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::{self, Command};

pub fn compile_and_run(source: &str) -> Result<String, String> {
    let temp_root = env::temp_dir();
    let mut builder = fs::DirBuilder::new();

    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }

    let mut attempt = 0;

    let directory = loop {
        let path = temp_root.join(format!("mylang-{}-{attempt}", process::id()));

        match builder.create(&path) {
            Ok(()) => break path,

            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                attempt += 1;
            }

            Err(error) => {
                return Err(format!("Could not create temporary directory: {error}"));
            }
        }
    };

    let result = run_in_directory(source, &directory);

    if let Err(error) = fs::remove_dir_all(&directory) {
        eprintln!("Could not remove {}: {error}", directory.display());
    }

    result
}

fn run_in_directory(source: &str, directory: &Path) -> Result<String, String> {
    let source_file = directory.join("generated.rs");

    let executable = directory.join(format!("generated{}", env::consts::EXE_SUFFIX));

    fs::write(&source_file, source).map_err(|error| format!("Could not write Rust: {error}"))?;

    let compilation = Command::new("rustc")
        .arg("--edition=2024")
        .arg(&source_file)
        .arg("-o")
        .arg(&executable)
        .output()
        .map_err(|error| format!("Could not start rustc: {error}"))?;

    let diagnostics = String::from_utf8_lossy(&compilation.stderr);

    if !compilation.status.success() {
        return Err(format!(
            "rustc failed ({}):\n{diagnostics}",
            compilation.status
        ));
    }

    eprint!("{diagnostics}");

    let output = Command::new(&executable)
        .output()
        .map_err(|error| format!("Could not run the generated program: {error}"))?;

    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        return Err(format!(
            "Generated program failed ({}):\n{stderr}",
            output.status
        ));
    }

    eprint!("{stderr}");

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{codegen, lexer, parser, semantic};

    fn run_source(input: &str) -> Result<String, String> {
        let tokens = lexer::tokenize(input).unwrap();
        let statements = parser::parse(&tokens)?;

        semantic::check_program(&statements)?;

        let source = codegen::generate_rust(&statements)?;

        compile_and_run(&source)
    }

    #[test]
    fn runs_generated_rust_and_returns_stdout() {
        assert_eq!(
            run_source(
                "fn void main() {
                    let int x = 10 + 20 * 3;
                    print(x);
                }"
            ),
            Ok("70\n".into())
        );
    }

    #[test]
    fn runs_typed_functions() {
        assert_eq!(
            run_source(
                "fn int add(int a, int b) {
                    return a + b;
                }

                fn void main() {
                    let int x = add(10, 20);
                    print(x);
                }"
            ),
            Ok("30\n".into())
        );
    }

    #[test]
    fn runs_string_variables() {
        assert_eq!(
            run_source(
                r#"fn void main() {
                    let string x = "Hello";
                    print(x);

                    x = "World";
                    print(x);
                }"#
            ),
            Ok("Hello\nWorld\n".into())
        );
    }

    #[test]
    fn runs_string_functions() {
        assert_eq!(
            run_source(
                r#"fn string identity(string x) {
                    return x;
                }

                fn void main() {
                    let string name = "Michal";
                    print(identity(name));
                    print(name);
                }"#
            ),
            Ok("Michal\nMichal\n".into())
        );
    }

    #[test]
    fn runs_escaped_strings() {
        assert_eq!(
            run_source(
                r#"fn void main() {
                    print("Hello\nWorld");
                    print("\"quoted\"");
                }"#
            ),
            Ok("Hello\nWorld\n\"quoted\"\n".into())
        );
    }

    #[test]
    fn runs_string_aliases() {
        assert_eq!(
            run_source(
                r#"recepie nah main() {
                    hmm yapping name = "Hello";
                    yap(name);
                }"#
            ),
            Ok("Hello\n".into())
        );
    }

    #[test]
    fn reports_rustc_errors() {
        let error = compile_and_run("fn main() { missing(); }").unwrap_err();

        assert!(error.starts_with("rustc failed"), "{error}");
        assert!(error.contains("missing"), "{error}");
    }

    #[test]
    fn reports_a_failing_executable() {
        let error = compile_and_run("fn main() { panic!(\"example failure\"); }").unwrap_err();

        assert!(error.starts_with("Generated program failed"), "{error}");
        assert!(error.contains("example failure"), "{error}");
    }
}
