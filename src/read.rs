use std::fs;
use std::io::{Error, ErrorKind};
use std::path::Path;

pub fn read() -> Result<String, Error> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.ml");
    fs::read_to_string(path).map_err(|err| {
        if err.kind() == ErrorKind::NotFound {
            Error::new(
                ErrorKind::NotFound,
                "Couldn't find main.ml in the src folder",
            )
        } else {
            err
        }
    })
}
