use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::process;

fn main() {
    if let Err(e) = run() {
        eprintln!("sponge: {}", e);
        process::exit(1);
    }
}

fn run() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    
    // Step 1: Read standard input entirely into memory.
    let mut buffer = Vec::new();
    io::stdin().read_to_end(&mut buffer)?;

    // Step 2: Write the buffered data to the target file (or stdout if none provided).
    if args.len() > 1 {
        let filename = &args[1];
        // File::create will create the file or truncate it if it already exists
        let mut file = File::create(filename)?;
        file.write_all(&buffer)?;
    } else {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&buffer)?;
    }

    Ok(())
}