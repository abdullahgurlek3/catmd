use crate::config::Config;
use crate::inline::render_inline;
use crate::table::{is_table_row, render_table};

#[derive(Default)]
pub struct Renderer {
    in_code: bool,
    table: Vec<String>,
    line_buf: String,
}

impl Renderer {
    pub fn flush(&mut self, cfg: &Config, out: &mut String) {
        if !self.table.is_empty() {
            render_table(&self.table, cfg.color, out);
            self.table.clear();
        }
    }

    pub fn render_line(&mut self, line: &str, cfg: &Config, out: &mut String) {
        let s = line.trim_end_matches(&['\r', '\n'][..]);
        if !self.in_code && is_table_row(s) {
            self.table.push(s.to_string());
            return;
        }
        self.flush(cfg, out);
        if s.trim_start().starts_with("```") {
            self.in_code = !self.in_code;
            push_rule(out, cfg.width.min(40), cfg.color);
        } else if self.in_code {
            out.push_str(if cfg.color { "\x1b[90m  " } else { "    " });
            out.push_str(s);
        } else if let Some((lvl, text)) = parse_heading(s) {
            if cfg.color { out.push_str(match lvl { 1 => "\x1b[1;36m", 2 => "\x1b[1;34m", _ => "\x1b[1;32m" }); }
            render_inline(text, cfg.color, out);
        } else if matches!(s.trim(), "---" | "***" | "___") {
            push_rule(out, cfg.width, cfg.color);
        } else if let Some(q) = s.strip_prefix("> ") {
            out.push_str(if cfg.color { "\x1b[36m│ \x1b[3m" } else { "| " });
            render_inline(q, cfg.color, out);
        } else if let Some((indent, marker, text)) = parse_list(s) {
            for _ in 0..indent { out.push(' '); }
            if cfg.color { out.push_str("\x1b[33m"); }
            out.push_str(marker);
            if cfg.color { out.push_str("\x1b[0m"); }
            render_inline(text, cfg.color, out);
        } else if (s.starts_with("    ") || s.starts_with('\t')) && !s.trim().is_empty() {
            if cfg.color { out.push_str("\x1b[90m"); }
            out.push_str(s);
        } else {
            self.line_buf.clear();
            render_inline(s, cfg.color, &mut self.line_buf);
            push_wrapped(&self.line_buf, cfg.width, out);
        }
        if cfg.color { out.push_str("\x1b[0m"); }
        out.push('\n');
    }
}

fn push_wrapped(text: &str, width: usize, out: &mut String) {
    let mut col = 0;
    for (i, word) in text.split(' ').enumerate() {
        let w = visible_len(word);
        if col > 0 && col + 1 + w > width {
            out.push('\n');
            col = 0;
        } else if i > 0 {
            out.push(' ');
            col += 1;
        }
        out.push_str(word);
        col += w;
    }
}

fn visible_len(s: &str) -> usize {
    let (mut n, mut esc) = (0, false);
    for ch in s.chars() {
        if esc { esc = ch != 'm'; } else if ch == '\x1b' { esc = true; } else { n += 1; }
    }
    n
}

fn push_rule(out: &mut String, width: usize, color: bool) {
    if color { out.push_str("\x1b[2m"); }
    for _ in 0..width { out.push('─'); }
}

fn parse_heading(s: &str) -> Option<(usize, &str)> {
    let n = s.bytes().take_while(|&b| b == b'#').count();
    (1..=6).contains(&n).then(|| s[n..].strip_prefix(' ')).flatten().map(|t| (n, t))
}

fn parse_list(s: &str) -> Option<(usize, &str, &str)> {
    let indent = s.bytes().take_while(|&b| b == b' ').count();
    let rest = &s[indent..];
    if rest.starts_with("- ") || rest.starts_with("* ") || rest.starts_with("+ ") {
        return Some((indent, "• ", &rest[2..]));
    }
    let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    (digits > 0 && rest[digits..].starts_with(". "))
        .then(|| (indent, &rest[..digits + 2], &rest[digits + 2..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_all(input: &str, color: bool) -> String {
        let cfg = Config { color, width: 20 };
        let (mut r, mut out) = (Renderer::default(), String::new());
        for line in input.lines() { r.render_line(line, &cfg, &mut out); }
        r.flush(&cfg, &mut out);
        out
    }

    #[test]
    fn inline_and_blocks_plain() {
        let md = "# Title\n**b** *i* `c` [x](u)\n> quote\n- item\n  - sub\n1. one\n---";
        let out = render_all(md, false);
        assert!(out.contains("Title\nb i `c` x (u)\n| quote\n• item\n  • sub\n1. one\n────────────────────\n"));
    }

    #[test]
    fn ansi_colors_when_enabled() {
        let out = render_all("# Hi\n**bold**", true);
        assert!(out.contains("\x1b[1;36mHi\x1b[0m"));
        assert!(out.contains("\x1b[1mbold\x1b[0m"));
    }

    #[test]
    fn fenced_code_and_tables() {
        let md = "```\n# not heading\n```\n| A | B |\n| - | - |\n| 1 | 22 |";
        let out = render_all(md, false);
        assert!(out.contains("    # not heading\n"));
        assert!(out.contains("A | B \n--+---\n1 | 22\n"));
    }

    #[test]
    fn wraps_prose_at_width() {
        let out = render_all("alpha beta gamma delta epsilon", false);
        assert_eq!(out, "alpha beta gamma\ndelta epsilon\n");
    }
}
