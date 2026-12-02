use crate::inline::render_inline;

pub fn is_table_row(s: &str) -> bool { let t = s.trim(); t.starts_with('|') && t.ends_with('|') && t.len() >= 2 }

pub fn render_table(rows: &[String], color: bool, out: &mut String) {
    let parsed: Vec<Vec<&str>> = rows.iter().map(|r| {
        let t = r.trim();
        t[1..t.len() - 1].split('|').map(str::trim).collect()
    }).collect();
    let cols = parsed.iter().map(Vec::len).max().unwrap_or(0);
    let mut widths = vec![0usize; cols];
    let sep = parsed.get(1).is_some_and(|r| r.iter().all(|c| !c.is_empty() && c.bytes().all(|b| matches!(b, b'-' | b':' | b' '))));
    for (ri, row) in parsed.iter().enumerate() {
        if !(ri == 1 && sep) { for (ci, c) in row.iter().enumerate() { widths[ci] = widths[ci].max(c.chars().count()); } }
    }
    for (ri, row) in parsed.iter().enumerate() {
        if ri == 1 && sep {
            if color { out.push_str("\x1b[2m"); }
            for (ci, w) in widths.iter().enumerate() { if ci > 0 { out.push_str("-+-"); } for _ in 0..*w { out.push('-'); } }
        } else {
            for (ci, w) in widths.iter().enumerate() {
                if ci > 0 { out.push_str(" | "); }
                let cell = row.get(ci).copied().unwrap_or("");
                if ri == 0 && color { out.push_str("\x1b[1m"); }
                render_inline(cell, color, out);
                for _ in cell.chars().count()..*w { out.push(' '); }
            }
        }
        if color { out.push_str("\x1b[0m"); }
        out.push('\n');
    }
}
