use super::input::Input;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
};
use std::io;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const ASCII_SPLASH: &str = r#".            ,
           .:/
.      ,,///;,   ,;/
  .   o:::::::;;///
     >::::::::;;\\\
       ''\\\\\'" ';\
          ';\"#;

pub(super) fn show_splash(term: &mut DefaultTerminal) -> io::Result<()> {
    let style = Style::new().italic().bold();
    print(term, "Welcome to...", style)?;
    print(term, ASCII_SPLASH, Style::new())?;
    print(term, "          Fishstick!", style)
}

fn wrap(text: &str, width: u16) -> Vec<String> {
    let width = usize::from(width.max(1));
    let mut lines = Vec::new();
    for line in text.split('\n') {
        let mut row = String::new();
        let mut used = 0;
        for ch in line.chars().filter(|ch| !ch.is_control()) {
            let size = ch.width().unwrap_or(0);
            if used + size > width && !row.is_empty() {
                lines.push(std::mem::take(&mut row));
                used = 0;
            }
            row.push(ch);
            used += size;
        }
        lines.push(row);
    }
    lines
}

pub(super) fn print(term: &mut DefaultTerminal, text: &str, style: Style) -> io::Result<()> {
    let width = term.size()?.width;
    let lines = wrap(text, width);
    for chunk in lines.chunks(256) {
        term.insert_before(chunk.len() as u16, |buf| {
            for (index, line) in chunk.iter().enumerate() {
                buf.set_string(0, index as u16, line, style);
            }
        })?;
    }
    Ok(())
}

pub(super) fn show_history(
    term: &mut DefaultTerminal,
    messages: Vec<(bool, String)>,
) -> io::Result<()> {
    for (user, text) in messages {
        if user {
            print(term, &format!("› {text}"), Style::new().bold())?;
        } else {
            print(term, &text, Style::new())?;
        }
        print(term, "", Style::new())?;
    }
    Ok(())
}

pub(super) fn draw(
    frame: &mut Frame<'_>,
    response: &str,
    status: &str,
    input: &Input,
    session: &str,
) {
    let areas = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(frame.area());
    let lines = wrap(response, areas[0].width);
    let start = lines.len().saturating_sub(areas[0].height as usize);
    let text: Vec<Line<'_>> = lines[start..]
        .iter()
        .map(|s| Line::raw(s.as_str()))
        .collect();
    frame.render_widget(Paragraph::new(text), areas[0]);
    frame.render_widget(
        Line::styled(status, Style::new().fg(Color::DarkGray)),
        areas[1],
    );
    let available = usize::from(areas[2].width.saturating_sub(3));
    let mut start = input.cursor;
    let mut used = 0;
    for (index, ch) in input.text[..input.cursor].char_indices().rev() {
        let width = ch.width().unwrap_or(0);
        if used + width > available {
            break;
        }
        start = index;
        used += width;
    }
    let visible = format!("› {}", &input.text[start..]);
    frame.render_widget(
        Paragraph::new(visible).block(Block::new().borders(Borders::TOP | Borders::BOTTOM)),
        areas[2],
    );
    frame.render_widget(
        Line::styled(
            format!("{session} · Enter send · Esc cancel · Ctrl-C exit"),
            Style::new().dark_gray(),
        ),
        areas[3],
    );
    if areas[2].width > 2 {
        frame.set_cursor_position((
            areas[2].x + 2 + input.text[start..input.cursor].width() as u16,
            areas[2].y + 1,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_terminal_cells_and_strips_controls() {
        assert_eq!(wrap("a界b\nc\u{1b}", 3), vec!["a界", "b", "c"]);
        assert_eq!(wrap("", 0), vec![""]);
    }
}
