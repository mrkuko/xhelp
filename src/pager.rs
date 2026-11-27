//! Shows output page by page when it is taller than the terminal.
//! Sections are never split across pages if they fit on one.
//! Keys: -> / d / space / n / Enter = next, <- / a / p / b = previous, q / Esc = quit

use crate::topic::Line;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{self, ClearType},
};
use std::io::{self, IsTerminal, Write};

fn height(l: &Line, cols: usize) -> usize {
    l.width.div_ceil(cols.max(1)).max(1)
}

fn paginate(secs: &[Vec<Line>], cols: usize, avail: usize) -> Vec<Vec<Line>> {
    let avail = avail.max(1);
    let mut pages = Vec::new();
    let mut cur: Vec<Line> = Vec::new();
    let mut cur_h = 0;
    for sec in secs {
        let n: usize = sec.iter().map(|l| height(l, cols)).sum();
        if cur_h > 0 && cur_h + n > avail {
            pages.push(std::mem::take(&mut cur));
            cur_h = 0;
        }
        for l in sec {
            if cur_h == 0 && l.is_blank() {
                continue; // no blank line at the top of a page
            }
            let h = height(l, cols);
            if cur_h > 0 && cur_h + h > avail {
                // section taller than a page: split it
                pages.push(std::mem::take(&mut cur));
                cur_h = 0;
                if l.is_blank() {
                    continue;
                }
            }
            cur.push(l.clone());
            cur_h += h;
        }
    }
    if !cur.is_empty() {
        pages.push(cur);
    }
    pages
}

fn print_all(secs: &[Vec<Line>]) {
    let mut out = io::stdout().lock();
    for l in secs.iter().flatten() {
        let _ = writeln!(out, "{}", l.text);
    }
}

pub fn show(secs: &[Vec<Line>], dim: &dyn Fn(&str) -> String) {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return print_all(secs);
    }
    let (cols, rows) = terminal::size().unwrap_or((80, 24));
    let pages = paginate(secs, cols as usize, rows as usize - 1);
    if pages.len() <= 1 {
        return print_all(secs);
    }
    if let Err(e) = run(secs, pages, dim) {
        eprintln!("xhelp: pager failed ({e}), printing instead");
        print_all(secs);
    }
}

/// Puts the terminal back even on error or panic.
struct Screen;
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(io::stdout(), cursor::Show, terminal::LeaveAlternateScreen);
    }
}

fn run(
    secs: &[Vec<Line>],
    mut pages: Vec<Vec<Line>>,
    dim: &dyn Fn(&str) -> String,
) -> io::Result<()> {
    let mut out = io::stdout();
    execute!(out, terminal::EnterAlternateScreen, cursor::Hide)?;
    let _screen = Screen;
    terminal::enable_raw_mode()?;
    let (mut cols, mut rows) = terminal::size()?;
    let mut i = 0usize;
    loop {
        queue!(out, terminal::Clear(ClearType::All))?;
        let mut r = 0u16;
        for l in &pages[i] {
            queue!(out, cursor::MoveTo(0, r), Print(&l.text))?;
            r += height(l, cols as usize) as u16;
        }
        let footer = format!(
            " page {}/{}   <-/a prev   ->/d next   q quit",
            i + 1,
            pages.len()
        );
        queue!(out, cursor::MoveTo(0, rows - 1), Print(dim(&footer)))?;
        out.flush()?;

        match event::read()? {
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                let last = pages.len() - 1;
                match k.code {
                    KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Right | KeyCode::Down | KeyCode::Enter | KeyCode::PageDown => {
                        i = (i + 1).min(last)
                    }
                    KeyCode::Left | KeyCode::Up | KeyCode::PageUp => i = i.saturating_sub(1),
                    KeyCode::Home => i = 0,
                    KeyCode::End => i = last,
                    KeyCode::Esc => break,
                    KeyCode::Char(c) => match c.to_ascii_lowercase() {
                        'd' | 'n' | ' ' => i = (i + 1).min(last),
                        'a' | 'p' | 'b' => i = i.saturating_sub(1),
                        'q' => break,
                        _ => {}
                    },
                    _ => {}
                }
            }
            Event::Resize(c, r) => {
                (cols, rows) = (c, r);
                pages = paginate(secs, cols as usize, rows as usize - 1);
                i = i.min(pages.len().saturating_sub(1));
            }
            _ => {}
        }
    }
    Ok(())
}
