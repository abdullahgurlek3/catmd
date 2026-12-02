pub fn render_inline(s: &str, color: bool, out: &mut String) {
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(end) = rest.strip_prefix('`').and_then(|r| r.find('`')) {
            push_styled(out, &rest[1..1 + end], color, "\x1b[33m", "`");
            i += end + 2;
        } else if let Some(end) = rest.strip_prefix("**").and_then(|r| r.find("**")) {
            push_styled(out, &rest[2..2 + end], color, "\x1b[1m", "");
            i += end + 4;
        } else if let Some(end) = rest.strip_prefix('*').and_then(|r| r.find('*')) {
            push_styled(out, &rest[1..1 + end], color, "\x1b[3m", "");
            i += end + 2;
        } else if let Some((t, u, len)) = parse_link(rest) {
            push_styled(out, t, color, "\x1b[36;4m", "");
            out.push_str(" (");
            out.push_str(u);
            out.push(')');
            i += len;
        } else {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
}

fn push_styled(out: &mut String, text: &str, color: bool, ansi: &str, fallback_wrap: &str) {
    if color {
        out.push_str(ansi);
        out.push_str(text);
        out.push_str("\x1b[0m");
    } else {
        out.push_str(fallback_wrap);
        out.push_str(text);
        out.push_str(fallback_wrap);
    }
}

fn parse_link(s: &str) -> Option<(&str, &str, usize)> {
    let r = s.strip_prefix('[')?;
    let mid = r.find("](")?;
    let end = r[mid + 2..].find(')')?;
    Some((&r[..mid], &r[mid + 2..mid + 2 + end], mid + end + 4))
}
