//! i3bar protocol header, status blocks, and click lines.

use std::io::{self, Write};

use serde::Deserialize;
use serde::Serialize;

/// One i3bar status block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Block {
    /// Text shown in the bar, `mm:ss` plus a phase label.
    pub full_text: String,
    /// Block name sent back on click events.
    pub name: String,
    /// `#rrggbb` foreground color.
    pub color: String,
    /// Asks i3bar to highlight the block.
    pub urgent: bool,
}

/// A click event read from i3bar's stdin.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ClickEvent {
    /// Block name from i3bar. Absent when i3bar omits it.
    pub name: Option<String>,
    /// i3bar button number. `1` is left click and `3` is right click.
    pub button: u8,
}

#[derive(Serialize)]
struct Header {
    version: u8,
    click_events: bool,
}

/// Write the i3bar protocol header. The caller prints the opening `[` next.
pub fn write_header(out: &mut impl Write) -> io::Result<()> {
    serde_json::to_writer(
        &mut *out,
        &Header {
            version: 1,
            click_events: true,
        },
    )?;
    writeln!(out)?;
    Ok(())
}

/// Write one status array. Every array after the first is prefixed with a comma.
pub fn write_status(out: &mut impl Write, block: &Block, leading_comma: bool) -> io::Result<()> {
    if leading_comma {
        write!(out, ",")?;
    }
    serde_json::to_writer(&mut *out, std::slice::from_ref(block))?;
    writeln!(out)?;
    Ok(())
}

/// Parse one stdin line from i3bar.
///
/// i3bar writes an opening `[`, then JSON objects separated by commas.
/// Lines that are only that framing are ignored.
pub fn parse_click_line(line: &str) -> Option<ClickEvent> {
    let line = line.trim();
    let line = line.trim_start_matches(|c: char| c == '[' || c == ',' || c.is_whitespace());
    let line = line.trim();
    if line.is_empty() || line == "]" {
        return None;
    }
    serde_json::from_str(line).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_click_with_leading_comma() {
        let click = parse_click_line(
            r#",{"name":"pomodoro","button":1,"x":1,"y":2,"relative_x":0,"relative_y":0}"#,
        )
        .expect("click");
        assert_eq!(click.button, 1);
        assert_eq!(click.name.as_deref(), Some("pomodoro"));
    }

    #[test]
    fn skips_protocol_framing() {
        assert!(parse_click_line("[").is_none());
        assert!(parse_click_line(",").is_none());
        assert!(parse_click_line("").is_none());
    }
}
