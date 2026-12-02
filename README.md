# catmd

High-performance console Markdown reader written in Rust with non-blocking async I/O (`tokio`).

## Features

- **Streaming non-blocking I/O:** Reads files or `stdin` incrementally with buffered output.
- **Markdown rendering:** Headings (`#`–`######`), **bold**, *italic*, `` `inline code` ``, links, fenced/indented code blocks, nested ordered/unordered lists, blockquotes, horizontal rules, and aligned tables.
- **Terminal-aware:** Auto-detects interactive TTYs, respects `--no-color` and `NO_COLOR`, and wraps prose to `COLUMNS` (default `80`).

## Build & Usage

```sh
cargo build --release
./target/release/catmd README.md
cat README.md | ./target/release/catmd -
./target/release/catmd --no-color README.md
```

### Options

- `-h`, `--help` — Print usage information
- `--no-color` — Disable ANSI color output

## Before & After

| Before (`cat EXAMPLES.md`) | After (`catmd EXAMPLES.md`) |
| --- | --- |
| ![Before](docs/before.jpg) | ![After](docs/after.jpg) |

## Install & Uninstall (OS-level)

```sh
cargo build --release
sudo cp target/release/catmd /usr/local/bin/catmd
```

To uninstall:

```sh
sudo rm /usr/local/bin/catmd
```

## Testing

```sh
cargo test
```
