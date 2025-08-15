use std::{io::Write, path::PathBuf};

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
    let output_file = input_dir.join(args.output);
    let extensions: Vec<&str> = args.extensions.split(',').collect();
    let excludes: Vec<&str> = args.exclude.split(',').collect();

    let input_dir = input_dir.to_str().expect("Failed to convert input directory to string");
    let mut output = std::fs::File::create(&output_file)
        .expect("Failed to create output file");
    for entry in walkdir::WalkDir::new(&input_dir)
        .into_iter()
        .filter_map(Result::ok)
    {
        if entry.file_type().is_file() {
            let path = entry.path();
            if !excludes.iter().any(|e| path.starts_with(e)) {
                if extensions.iter().any(|ext| path.extension().map_or(false, |e| e.to_str() == Some(*ext))) {
                    match std::fs::read_to_string(&path) {
                        Err(read_err) => {
                            eprintln!("Skipping {} due to error: {}", path.display(), read_err);
                            continue;
                        }
                        Ok(content) => {
                            let relative_path = path.to_str()
                                                    .expect("Failed to convert file path to string")
                                                    .replace(input_dir, ".");
                            _ = output.write_all(format!("### File: {}\n", relative_path).as_bytes());
                            _ = output.write_all(content.as_bytes());
                            _ = output.write_all(b"\n\n");
                        }
                    }
                } else {
                    continue;
                }
            }
        }
    }
}