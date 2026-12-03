use color_eyre::eyre::ensure;
use ratatui::{
    DefaultTerminal, TerminalOptions, Viewport,
    backend::CrosstermBackend,
    crossterm::{
        cursor::Show,
        event::{DisableBracketedPaste, EnableBracketedPaste},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode},
    },
};
use std::io::{self, IsTerminal, stdout};

pub(super) struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), DisableBracketedPaste, Show);
    }
}

pub(super) fn check() -> color_eyre::Result<()> {
    ensure!(
        io::stdin().is_terminal() && stdout().is_terminal(),
        "Interactive mode requires a terminal; use the prompt subcommand instead"
    );
    Ok(())
}

pub(super) fn init() -> io::Result<(DefaultTerminal, TerminalGuard)> {
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        drop(TerminalGuard);
        previous_hook(info);
    }));
    enable_raw_mode()?;
    let guard = TerminalGuard;
    execute!(stdout(), EnableBracketedPaste)?;
    let term = DefaultTerminal::with_options(
        CrosstermBackend::new(stdout()),
        TerminalOptions {
            viewport: Viewport::Inline(10),
        },
    )?;
    Ok((term, guard))
}
