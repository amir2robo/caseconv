use std::env;
use std::process;

use caseconv::convert;

fn main() {
    // Collect CLI arguments: binary name, target mode, and input text
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <snake|kebab|camel|pascal> <text>", args[0]);
        process::exit(1);
    }

    let mode = &args[1];
    // Join remaining arguments so multi-word inputs work without quotes
    let input = args[2..].join(" ");

    match convert(mode, &input) {
        Ok(output) => println!("{output}"),
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    }
}
