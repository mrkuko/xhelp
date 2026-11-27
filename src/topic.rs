//! The .xh topic file format and how a topic is drawn.
//!
//! ```text
//! @ short description shown in the topic list
//! # SECTION TITLE
//! command :: description
//! > a note line
//! // a comment, not shown
//! ```
//! A line without " :: " is a row with no description.
//! Start a line with \ to show it literally (e.g. \# not a title).

pub enum Item {
    Title(String),
    Row(String, String),
    Note(String),
}

pub struct Topic {
    pub desc: String,
    pub items: Vec<Item>,
}

pub fn parse(src: &str) -> Topic {
    let mut desc = String::new();
    let mut items = Vec::new();
    for raw in src.lines() {
        let t = raw.trim();
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        if let Some(r) = t.strip_prefix('@') {
            if desc.is_empty() {
                desc = r.trim().to_string();
            }
        } else if let Some(r) = t.strip_prefix('#') {
            items.push(Item::Title(r.trim().to_string()));
        } else if let Some(r) = t.strip_prefix('>') {
            items.push(Item::Note(r.trim().to_string()));
        } else {
            let t = t.strip_prefix('\\').unwrap_or(t);
            let t = t.strip_suffix(" ::").unwrap_or(t);
            let (cmd, d) = t.split_once(" :: ").unwrap_or((t, ""));
            items.push(Item::Row(
                cmd.trim_end().to_string(),
                d.trim_start().to_string(),
            ));
        }
    }
    Topic { desc, items }
}

pub const TEMPLATE: &str = r#"// xhelp topic file. Fill it in, then save it with:  xhelp add <this file>
//
// Every line is one of the kinds below. Blank lines are ignored.
// Lines starting with // (like these) are comments and are never shown.
//
//   @ text            topic description for the topic list (first one counts)
//   # TEXT            section title, drawn as: == TEXT ==
//                     (the pager keeps a section on one page if it fits)
//   cmd :: text       row: command in green, description dimmed
//   cmd               row with no description (no :: needed)
//   > text            note: dimmed, indented, no columns
//   \ + any line      escape: shows the line literally, so a row can
//                     start with # @ > or //
//
// Rows are aligned in a column, so the part before " :: " is best kept
// under 46 characters. Only the FIRST " :: " splits, so the description
// itself may contain :: again.

@ {name}: short description

# ROWS: command :: description
some-command --flag      :: what it does
other-command <arg>      :: what that does
Ctrl+Alt+T               :: shortcuts and plain words work too
git add <f> | git add -A :: pipes, <>, [] and quotes are shown as they are
docker run :: only the first " :: " splits, so this :: stays in the description

# ROW WITHOUT DESCRIPTION
just-a-command
https://example.com/a/very/long/link/that/needs/no/description

# NOTES
> a note: for hints, warnings and things that do not fit a row
> notes are dimmed and indented, one note per line

# ESCAPING (start the line with a backslash)
\# this line starts with # but is a row, not a title
\> this starts with > but is a row, not a note
\@ this starts with @ but is a row, not a description
\// this starts with // but is a row, not a comment

# LONG LINES
> lines longer than the terminal wrap; the pager counts the wrapped rows so a section still fits a page

# SECTIONS ARE PAGE UNITS
> a section that fits on screen is never cut in half; one that is taller than the screen splits
"#;

/// One output line, plus its width on screen (without color codes).
#[derive(Clone)]
pub struct Line {
    pub text: String,
    pub width: usize,
}

impl Line {
    fn new(plain: &str, text: String) -> Line {
        Line {
            width: plain.chars().count(),
            text,
        }
    }
    pub fn blank() -> Line {
        Line {
            text: String::new(),
            width: 0,
        }
    }
    pub fn is_blank(&self) -> bool {
        self.width == 0
    }
}

pub struct Paint {
    pub color: bool,
}

impl Paint {
    pub fn p(&self, s: &str, code: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }
    pub fn title(&self, t: &str) -> Line {
        let plain = format!("== {t} ==");
        Line::new(&plain, self.p(&plain, "1;36"))
    }
    pub fn row(&self, cmd: &str, desc: &str, w: usize) -> Line {
        let pad = " ".repeat(w.saturating_sub(cmd.chars().count()));
        let plain = format!("  {cmd}{pad} {desc}");
        let text = format!("  {}{pad} {}", self.p(cmd, "32"), self.p(desc, "2"));
        Line::new(plain.trim_end(), text)
    }
    pub fn note(&self, n: &str) -> Line {
        let plain = format!("  {n}");
        Line::new(&plain, format!("  {}", self.p(n, "2")))
    }
}

pub const CMD_WIDTH: usize = 46;

/// Sections of lines. Each section after a title starts with a blank line,
/// which the pager drops when the section begins a page.
pub fn render(topic: &Topic, paint: &Paint) -> Vec<Vec<Line>> {
    let mut secs: Vec<Vec<Line>> = Vec::new();
    let mut cur: Vec<Line> = Vec::new();
    for item in &topic.items {
        match item {
            Item::Title(t) => {
                if !cur.is_empty() {
                    secs.push(std::mem::take(&mut cur));
                }
                cur.push(Line::blank());
                cur.push(paint.title(t));
            }
            Item::Row(c, d) => cur.push(paint.row(c, d, CMD_WIDTH)),
            Item::Note(n) => cur.push(paint.note(n)),
        }
    }
    cur.push(Line::blank());
    secs.push(cur);
    secs
}
