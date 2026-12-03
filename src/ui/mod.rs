use ratatui::{
    DefaultTerminal, TerminalOptions, Viewport, backend::CrosstermBackend, style::Style, text::Line,
};
use rig::Agent;
use std::{
    io::{self, stdout},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

const ASCII_SPLASH: &str = r#".            ,
           .:/
.      ,,///;,   ,;/
  .   o:::::::;;///
     >::::::::;;\\\
       ''\\\\\'" ';\
          ';\"#;

pub fn run(session: String, agent: Agent) -> color_eyre::Result<()> {
    let mut term = DefaultTerminal::with_options(
        CrosstermBackend::new(stdout()),
        TerminalOptions {
            viewport: Viewport::Inline(15),
        },
    )?;

    term.insert_before(9, |buf| {
        buf.set_string(0, 0, "Welcome to...", Style::default().italic().bold());
        for (i, l) in ASCII_SPLASH.lines().enumerate() {
            buf.set_line(0, i as u16 + 1, &Line::raw(l), 20);
        }
        buf.set_string(
            0,
            8,
            format!("{}Fishstick!", " ".repeat(10)),
            Style::default().italic().bold(),
        );
    })?;

    let running = Arc::new(AtomicBool::new(true));
    let r = Arc::clone(&running);

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })?;

    while running.load(Ordering::SeqCst) {
        term.try_draw(|frame| {
            frame.render_widget("Hello, world!", frame.area());

            io::Result::Ok(())
        })?;
    }

    println!("\nResume with \"fishstick -s {}\"\nBye!", session);

    Ok(())
}
