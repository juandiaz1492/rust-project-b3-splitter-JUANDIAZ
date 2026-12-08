use std::env;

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

            match parse_size(&args[3]) {
                Ok(size) => {
                    println!("Parsed chunk size: {} bytes", size);
                }
                Err(e) => {
                    return Err(e);
                }
            }

            println!("Command: split");
            println!("File: {}", args[1]);
            println!("Chunk size: {}", args[3]);
            println!("File splitting is not implemented yet");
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

fn main() -> Result<(), String> {
    run()
}
