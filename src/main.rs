use std::{
    collections::HashSet,
    ffi::{OsStr, OsString},
    io::{BufWriter, Write},
    path::{Component, PathBuf},
};

use clap::Parser;

/// Concatenate codebase files into a single file.
#[derive(Parser, Debug)]
#[command(version)]
struct Args {
    /// Root directory of the codebase
    #[arg(short, long, default_value = ".")]
    root: String,

    /// Output file path
    #[arg(short, long, default_value = "codebase.txt")]
    output: String,

    /// File extensions to include (e.g., "rs,js,py")
    #[arg(short, long, default_value = "py,java,js,cpp,h,rs,toml,wgsl")]
    extensions: String,

    /// Directory to exclude (e.g., "target,dist")
    #[arg(long, default_value = "target,dist,node_modules,__pycache__,.git")]
    exclude: String,
}

fn main() {
    let args = Args::parse();
    let input_dir = PathBuf::from(&args.root)
        .canonicalize()
        .expect("Failed to canonicalize root path");
    let output_file = input_dir.join(&args.output);
    let extensions: HashSet<OsString> = args
        .extensions
        .split(',')
        .map(|s| OsString::from(s.trim_start_matches('.')))
        .collect();
    let excludes: HashSet<Component> = args
        .exclude
        .split(',')
        .map(|s| Component::Normal(OsStr::new(s.trim())))
        .collect();

    let file = std::fs::File::create(&output_file).expect("Failed to create output file");
    let mut output = BufWriter::new(file);
    for entry in walkdir::WalkDir::new(&input_dir)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            if e.file_type().is_dir() {
                !e.path().components().any(|c| excludes.contains(&c))
            } else {
                e.path()
                    .extension()
                    .map_or(false, |e| extensions.contains(e))
            }
        })
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        if path == output_file {
            continue;
        }

        match std::fs::read_to_string(&path) {
            Ok(content) => {
                let relative_path = path
                    .strip_prefix(&input_dir)
                    .expect("Failed to strip input_dir prefix")
                    .to_string_lossy()
                    .into_owned();
                writeln!(output, "### File: {}\n", relative_path).ok();
                writeln!(output, "{}", content).ok();
                writeln!(output).ok();
            }
            Err(read_err) => {
                eprintln!("Skipping {} due to error: {}", path.display(), read_err);
                continue;
            }
        }
    }
}

