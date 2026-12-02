# Project Specifications

## Console Markdown Reader (`catmd`)

### 1. CLI Interface & Input
- Accept a Markdown file path as a positional argument (e.g., `catmd README.md`).
- Support reading from standard input (`stdin`) when no file path is provided or when `-` is passed.
- Exit with a non-zero status code and a clear error message to `stderr` if the file does not exist or cannot be read.
- Support `--help` / `-h` to display usage information.

### 2. Markdown Rendering
- Render headings (`#` through `######`) with distinct visual hierarchy.
- Render inline formatting: **bold**, *italic*, `inline code`, and links (displaying link text and URL).
- Render fenced and indented code blocks with clear visual separation.
- Render ordered and unordered lists, including nested items.
- Render blockquotes (`>`) and horizontal rules (`---`).
- Render Markdown tables with aligned columns.

### 3. Terminal Output
- Use ANSI escape codes for colors and text styling when outputting to an interactive TTY.
- Automatically disable ANSI styling (plain readable output) when stdout is piped or redirected, or when `--no-color` / `NO_COLOR` is set.
- Respect terminal width for wrapping prose and formatting rules/tables.

## Language, Performance & I/O Architecture

### 1. Language & Tooling
- Implement the project in **Rust** (latest stable edition).
- Avoid `unsafe` code unless strictly necessary and documented.

### 2. Non-Blocking I/O
- Use **non-blocking, asynchronous I/O** for reading input (files and `stdin`) and writing formatted output to `stdout`/`stderr`.
- Stream and process input incrementally rather than blocking on full-file buffering when possible, so output begins with minimal latency.
- Handle backpressure and partial reads/writes cleanly without busy-waiting.

### 3. High Performance
- Minimize heap allocations and unnecessary string copying (prefer borrowing/slices and reusable buffers).
- Use buffered/batched writes to `stdout` to minimize syscall overhead.
- Target fast startup time and high throughput on large Markdown files.

## Merge Request (MR) Guidelines

### 1. Maximum MR Size (50 Lines)
- Every Merge Request MUST contain **at most 50 lines** of changes.
- Keep each MR focused on a single logical change, fix, or small feature increment.
- If a task requires more than 50 lines, split it into multiple small, sequential MRs.

### 2. Mandatory Review
- **Ask for a review on every MR** before merging.
- Do not merge any MR without an explicit review and approval.
