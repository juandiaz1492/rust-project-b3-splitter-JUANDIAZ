use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

// Shows how to use the application
fn print_help() {
    println!("Splitter - Rust Project B3");
    println!();
    println!("Usage:");
    println!("  splitter split <file> -s <size>");
    println!("  splitter unsplit <file>");
    println!("  splitter --help");
    println!();
    println!("Size examples: 1024, 500kb, 1mb, 2gb, 1M");
}

fn parse_size(input: &str) -> Result<u64, String> {
    // Separate the number from the unit
    let position = match input.find(char::is_alphabetic) {
        Some(pos) => pos,
        None => input.len(),
    };

    let (number, unit) = input.split_at(position);

    // Convert the number to u64
    let amount: u64 = match number.parse() {
        Ok(value) => value,
        Err(_) => return Err(format!("Invalid size: {input}")),
    };

    // Get the multiplier for each unit
    let multiplier: u64 = match unit.to_ascii_lowercase().as_str() {
        "" | "b" => 1,
        "kb" | "k" => 1024,
        "mb" | "m" => 1024 * 1024,
        "gb" | "g" => 1024 * 1024 * 1024,
        _ => return Err(format!("Invalid unit: {unit}")),
    };

    if amount == 0 {
        return Err(String::from("Size must be greater than zero"));
    }

    // Calculate the final size in bytes
    match amount.checked_mul(multiplier) {
        Some(bytes) => Ok(bytes),
        None => Err(format!("Size too large: {input}")),
    }
}

// Reads and checks command line arguments
fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        print_help();
        return Err(String::from("No command provided"));
    }

    match args[0].as_str() {
        "--help" | "-h" | "help" => {
            print_help();
        }

        "split" => {
            if args.len() != 4 || args[2] != "-s" {
                return Err(String::from("Usage: splitter split <file> -s <size>"));
            }

            let size = match parse_size(&args[3]) {
                Ok(value) => value,
                Err(e) => {
                    return Err(e);
                }
            };

            split_file(&args[1], size)?;
        }

        "unsplit" => {
            if args.len() != 2 {
                return Err(String::from("Usage: splitter unsplit <file>"));
            }

            println!("Command: unsplit");
            println!("File: {}", args[1]);
            println!("File reconstruction is not implemented yet");
        }

        _ => {
            return Err(format!("Unknown command: {}", args[0]));
        }
    }

    Ok(())
}

fn split_file(path: &str, chunk_size: u64) -> Result<(), String> {
    // Open the original file
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) => return Err(format!("Cannot open file {path}: {e}")),
    };

    // Get the file size
    let file_size = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(e) => return Err(format!("Cannot read file size: {e}")),
    };

    let mut remaining = file_size;
    let mut part_number = 1;

    // Get only the original file name
    let file_name = match Path::new(path).file_name() {
        Some(name) => name.to_string_lossy(),
        None => return Err(format!("Invalid file path: {path}")),
    };

    while remaining > 0 || part_number == 1 {
        let part_name = format!("{file_name}.part{part_number:04}.split");
        let bytes_to_copy = remaining.min(chunk_size);

        let mut part_file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&part_name)
        {
            Ok(file) => file,
            Err(e) => return Err(format!("Cannot create part file {part_name}: {e}")),
        };

        // Copy only the bytes for this part
        let mut reader = (&mut file).take(bytes_to_copy);

        let copied = match io::copy(&mut reader, &mut part_file) {
            Ok(bytes) => bytes,
            Err(e) => return Err(format!("Cannot write {part_name}: {e}")),
        };

        // verify that we copied the expected number of bytes
        if copied != bytes_to_copy {
            return Err(format!("Incomplete read while creating {part_name}"));
        }

        println!("Created: {part_name} ({copied} bytes)");

        remaining -= copied;
        part_number += 1;
    }

    let total_parts = part_number - 1;

    let word = if total_parts == 1 { "part" } else { "parts" };

    println!("File splitting completed successfully. Created {total_parts} {word}.");

    Ok(())
}

fn main() -> Result<(), String> {
    run()
}
