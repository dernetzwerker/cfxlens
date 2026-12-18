//! Cleaning of server-controlled text before it is displayed or copied.

/// Upper bound for a single displayed value.
pub const MAX_FIELD_LEN: usize = 4096;

/// Removes FiveM colour codes (`^0` to `^9`, `^*`, `^_`, `^~`, `^r`, `^=`).
pub fn strip_color_codes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '^' && chars.peek().is_some_and(|n| n.is_ascii_digit() || matches!(n, '*' | '_' | '~' | 'r' | '=')) {
            chars.next();
            continue;
        }
        out.push(c);
    }
    out
}

/// Control, bidi and zero-width characters that can be used to spoof text.
pub fn is_dangerous_char(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{200B}'..='\u{200F}'
            | '\u{061C}'
            | '\u{2060}'
            | '\u{FEFF}'
            | '\u{00AD}'
    ) || (c.is_control() && c != ' ')
}

/// Single-line safe text: no colour codes, control/bidi chars or runs of whitespace.
pub fn clean_line(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_FIELD_LEN));
    let mut last_space = true;
    for c in strip_color_codes(input).chars() {
        if c.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else if !is_dangerous_char(c) {
            out.push(c);
            last_space = false;
            if out.len() >= MAX_FIELD_LEN {
                out.push('…');
                break;
            }
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// Escapes invisible characters as `\uXXXX`; keeps JSON valid since they only occur inside strings.
pub fn escape_invisible(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        if is_dangerous_char(c) && !matches!(c, '\n' | '\t' | '\r') {
            let mut buf = [0u16; 2];
            for unit in c.encode_utf16(&mut buf) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// CSV cell that is safe against spreadsheet formula injection.
pub fn csv_field(input: &str) -> String {
    let mut v = clean_line(input);
    if v.starts_with(['=', '+', '-', '@']) {
        v.insert(0, '\'');
    }
    format!("\"{}\"", v.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_text() {
        assert_eq!(clean_line("^1Red^7 Server\n\tRP"), "Red Server RP");
        assert_eq!(clean_line("a\u{202E}gnp.exe"), "agnp.exe");
        assert_eq!(clean_line("x\u{200B}y\u{0007}z"), "xyz");
        assert_eq!(clean_line("  spaced   out  "), "spaced out");
        assert_eq!(clean_line("a^xb"), "a^xb");
        assert!(clean_line(&"a".repeat(MAX_FIELD_LEN * 2)).chars().count() <= MAX_FIELD_LEN + 1);
    }

    #[test]
    fn escapes_json() {
        let j = escape_invisible("{\"a\":\"x\u{202E}y\"}\n");
        assert_eq!(j, "{\"a\":\"x\\u202ey\"}\n");
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["a"], "x\u{202E}y");
    }

    #[test]
    fn csv_injection() {
        assert_eq!(csv_field("=HYPERLINK(\"x\")"), "\"'=HYPERLINK(\"\"x\"\")\"");
        assert_eq!(csv_field("normal"), "\"normal\"");
    }
}
