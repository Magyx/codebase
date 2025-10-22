use std::{
    borrow::Cow,
    collections::HashSet,
    ffi::OsString,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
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
    #[arg(short, long)]
    output: Option<String>,

    /// File extensions to include (e.g., "rs,js,py")
    #[arg(short, long, default_value = "py,java,js,hpp,cpp,h,c,rs,toml,wgsl")]
    extensions: String,

    /// Directory to exclude (e.g., "target,dist")
    #[arg(long, default_value = "target,dist,node_modules,__pycache__,.git")]
    exclude: String,
}

fn to_relative<'a>(path: &'a Path, from: &Path) -> Cow<'a, str> {
    path.strip_prefix(from)
        .expect("Failed to strip input_dir prefix")
        .to_string_lossy()
}

fn main() {
    let args = Args::parse();
    let input_dir = PathBuf::from(&args.root)
        .canonicalize()
        .expect("Failed to canonicalize root path");
    let extensions: HashSet<OsString> = args
        .extensions
        .split(',')
        .map(|s| OsString::from(s.trim_start_matches('.')))
        .collect();
    let excludes: HashSet<String> = args.exclude.split(',').map(String::from).collect();

    let file =
        std::fs::File::create(args.output.unwrap_or_else(|| {
            format!("{}.txt", input_dir.file_name().unwrap().to_str().unwrap())
        }))
        .expect("Failed to create output file");
    let mut output = BufWriter::new(file);
    for entry in walkdir::WalkDir::new(&input_dir)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            if e.file_type().is_dir() {
                let path = to_relative(e.path(), &input_dir);
                !excludes.iter().any(|c| path.contains(c))
            } else {
                e.path().extension().is_some_and(|e| extensions.contains(e))
            }
        })
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        match std::fs::read_to_string(path) {
            Ok(content) => {
                writeln!(output, "### File: {} ###", to_relative(path, &input_dir)).ok();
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
