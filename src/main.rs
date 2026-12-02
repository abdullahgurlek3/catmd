mod config;
mod inline;

use config::Config;
use std::{env, io, process};
use tokio::fs::File;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter};

const USAGE: &str = "Usage: catmd [OPTIONS] [FILE]\n\nOptions:\n  -h, --help      Print help\n      --no-color  Disable ANSI colors";

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return;
    }
    if let Err(e) = run(&args).await {
        eprintln!("catmd: {e}");
        process::exit(1);
    }
}

async fn run(args: &[String]) -> io::Result<()> {
    let cfg = Config::from_args(args);
    let path = args.iter().find(|a| !a.starts_with('-') || a.as_str() == "-");
    match path.map(String::as_str) {
        None | Some("-") => stream(BufReader::new(tokio::io::stdin()), &cfg).await,
        Some(p) => stream(BufReader::new(File::open(p).await?), &cfg).await,
    }
}

async fn stream<R: AsyncBufRead + Unpin>(mut reader: R, _cfg: &Config) -> io::Result<()> {
    let mut out = BufWriter::new(tokio::io::stdout());
    let mut line = String::new();
    while reader.read_line(&mut line).await? > 0 {
        out.write_all(line.as_bytes()).await?;
        line.clear();
    }
    out.flush().await
}
