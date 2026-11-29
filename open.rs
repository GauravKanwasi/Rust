use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const DEFAULT_PATH: [&str; 2] = ["data", "example.txt"];

#[derive(Debug)]
struct ReadError {
    path: PathBuf,
    source: io::Error,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "failed to read {}: {}", self.path.display(), self.source)
    }
}

impl std::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

fn read_file(path: &Path) -> Result<String, ReadError> {
    fs::read_to_string(path).map_err(|source| ReadError {
        path: path.to_path_buf(),
        source,
    })
}

fn collect_paths() -> Vec<PathBuf> {
    let paths: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    if paths.is_empty() {
        vec![DEFAULT_PATH.iter().collect()]
    } else {
        paths
    }
}

fn main() -> ExitCode {
    let paths = collect_paths();
    let show_headers = paths.len() > 1;
    let mut had_error = false;

    for path in &paths {
        match read_file(path) {
            Ok(contents) => {
                if show_headers {
                    println!("==> {} <==", path.display());
                }
                print!("{contents}");
                if !contents.ends_with('\n') {
                    println!();
                }
            }
            Err(err) => {
                eprintln!("error: {err}");
                had_error = true;
            }
        }
    }

    if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
