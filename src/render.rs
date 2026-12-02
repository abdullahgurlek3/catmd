use crate::config::Config;
use crate::inline::render_inline;

#[derive(Default)]
pub struct Renderer {
    in_code: bool,
}

impl Renderer {
    pub fn render_line(&mut self, line: &str, cfg: &Config, out: &mut String) {
        let s = line.trim_end_matches(&['\r', '\n'][..]);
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
        } else {
            render_inline(s, cfg.color, out);
        }
        if cfg.color { out.push_str("\x1b[0m"); }
        out.push('\n');
    }
}

fn push_rule(out: &mut String, width: usize, color: bool) {
    if color { out.push_str("\x1b[2m"); }
    for _ in 0..width { out.push('─'); }
}

fn parse_heading(s: &str) -> Option<(usize, &str)> {
    let n = s.bytes().take_while(|&b| b == b'#').count();
    (1..=6).contains(&n).then(|| s[n..].strip_prefix(' ')).flatten().map(|t| (n, t))
}
