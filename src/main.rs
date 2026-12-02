use std::env;
use std::process;

const USAGE: &str = "Usage: catmd [OPTIONS] [FILE]\n\nOptions:\n  -h, --help      Print help\n      --no-color  Disable ANSI colors";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return;
    }
    if let Err(e) = run(&args) {
        eprintln!("catmd: {e}");
        process::exit(1);
    }
}

fn run(_args: &[String]) -> Result<(), String> {
    Ok(())
}
