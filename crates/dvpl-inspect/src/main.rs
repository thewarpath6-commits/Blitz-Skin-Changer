use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    process::ExitCode,
};

use dvpl_core::{decode, inspect, Compression};

fn usage() {
    eprintln!("Usage: dvpl-inspect <input.dvpl> [--decode-to <output-file>]");
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let Some(input) = args.next() else {
        usage();
        return Err("missing input file".into());
    };
    let mut output: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        if arg == "--decode-to" {
            if output.is_some() {
                return Err("--decode-to may only be specified once".into());
            }
            let Some(path) = args.next() else {
                return Err("--decode-to requires an output path".into());
            };
            output = Some(PathBuf::from(path));
        } else {
            usage();
            return Err(format!("unknown argument: {}", arg.to_string_lossy()));
        }
    }

    let input_path = PathBuf::from(input);
    let bytes = fs::read(&input_path)
        .map_err(|error| format!("cannot read {}: {error}", input_path.display()))?;
    let info = inspect(&bytes).map_err(|error| format!("invalid DVPL file: {error}"))?;

    let compression = match info.compression {
        Compression::None => "none".to_string(),
        Compression::Lz4 => "LZ4".to_string(),
        Compression::Lz4Hc => "LZ4-HC".to_string(),
        Compression::Rfc1951 => "RFC1951 (identified; decode unsupported)".to_string(),
        Compression::Unknown(value) => format!("unknown ({value})"),
    };

    println!("File: {}", input_path.display());
    println!("Container size: {} bytes", bytes.len());
    println!("Uncompressed size: {} bytes", info.input_size);
    println!("Stored payload size: {} bytes", info.stored_size);
    println!("Compression: {compression}");
    println!("Payload CRC32: {:08X} (verified)", info.crc32);

    if let Some(output_path) = output {
        let decoded = decode(&bytes).map_err(|error| format!("cannot decode: {error}"))?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&output_path)
            .map_err(|error| {
                format!(
                    "cannot create {} (it may already exist): {error}",
                    output_path.display()
                )
            })?;
        file.write_all(&decoded)
            .map_err(|error| format!("cannot write {}: {error}", output_path.display()))?;
        println!("Decoded output written: {}", output_path.display());
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
