use super::{
    command::{Command, command},
    input::Input,
    render::{draw, print, show_history, show_splash},
    session::history,
    terminal::init,
};
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    style::Style,
};
use rig::{
    Agent,
    agent::{MultiTurnStreamItem, StreamingResult},
    sqlite::SqliteSessionStore,
    streaming::{Item, StreamEvent},
};
use std::{path::PathBuf, time::Duration};
use tokio::time;
use tokio_rusqlite::Connection;
use tokio_stream::StreamExt;
use uuid::Uuid;

pub async fn run(mut session: String, agent: Agent, db: PathBuf) -> color_eyre::Result<()> {
    super::terminal::check()?;
    let store = SqliteSessionStore::open(Connection::open(db).await?).await?;
    let messages = history(&store, &session).await?;
    let (mut term, guard) = init()?;
    show_splash(&mut term)?;
    print(
        &mut term,
        "/new · /load <id> · /exit",
        Style::new().dark_gray(),
    )?;
    show_history(&mut term, messages)?;
    let mut input = Input::default();
    let mut stream: Option<StreamingResult> = None;
    let mut response = String::new();
    let mut status = String::from("Ready");
    let mut tick = time::interval(Duration::from_millis(33));

    loop {
        term.draw(|frame| draw(frame, &response, &status, &input, &session))?;

        tokio::select! {
            item = async { stream.as_mut().unwrap().next().await }, if stream.is_some() => {
                match item {
                    Some(Ok(MultiTurnStreamItem::StreamAssistantItem(Item::Event(StreamEvent::Text { text, .. })))) => response.push_str(&text),
                    Some(Ok(MultiTurnStreamItem::ToolExecutionStarted { tool_call })) => status = format!("Running {}…", tool_call.function.name),
                    Some(Ok(_)) => {}
                    ending => {
                        stream = None;
                        if !response.is_empty() {
                            print(&mut term, &response, Style::new())?;
                            print(&mut term, "", Style::new())?;
                            response.clear();
                        }
                        status = match ending {
                            Some(Err(error)) => {
                                tracing::error!(%error, "Agent error");
                                print(&mut term, &format!("Agent error: {error}"), Style::new().red())?;
                                String::from("Failed · try again")
                            }
                            _ => String::from("Ready"),
                        };
                    }
                }
            }
            _ = tick.tick() => {
                if !event::poll(Duration::ZERO)? { continue; }
                match event::read()? {
                    Event::Paste(text) => input.insert(&text),
                    Event::Key(key) if key.kind != KeyEventKind::Release => {
                        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                            break;
                        }
                        if key.code == KeyCode::Char('d') && key.modifiers.contains(KeyModifiers::CONTROL) && input.text.is_empty() {
                            break;
                        }
                        match key.code {
                            KeyCode::Esc if stream.is_some() => {
                                stream = None;
                                print(&mut term, &response, Style::new())?;
                                response.clear();
                                status = String::from("Cancelled");
                            }
                            KeyCode::Enter => {
                                match command(&input.text) {
                                    Command::Exit => break,
                                    _ if stream.is_some() => {
                                        status = String::from("Agent is busy · Esc to cancel");
                                        continue;
                                    }
                                    Command::New => {
                                        session = Uuid::now_v7().to_string();
                                        print(&mut term, &format!("New session: {session}"), Style::new().cyan())?;
                                        status = String::from("Ready");
                                    }
                                    Command::Load(id) => {
                                        match history(&store, id).await {
                                            Ok(messages) if !messages.is_empty() => {
                                                session = id.to_owned();
                                                print(&mut term, &format!("Loaded session: {session}"), Style::new().cyan())?;
                                                show_history(&mut term, messages)?;
                                                status = String::from("Ready");
                                            }
                                            Ok(_) => status = format!("Session not found or empty: {id}"),
                                            Err(error) => status = format!("Unable to load session: {error}"),
                                        }
                                    }
                                    Command::Invalid => status = String::from("Commands: /new · /load <id> · /exit"),
                                    Command::Message("") => {}
                                    Command::Message(message) => {
                                        print(&mut term, &format!("› {message}"), Style::new().bold())?;
                                        stream = Some(agent.prompt(message.to_owned()).conversation(session.clone()).stream());
                                        status = String::from("Thinking…");
                                    }
                                }
                                input = Input::default();
                            }
                            _ => input.key(key),
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    drop(stream);
    if !response.is_empty() {
        print(&mut term, &response, Style::new())?;
    }
    term.clear()?;
    let row = term.get_frame().area().y;
    term.set_cursor_position((0, row))?;
    term.show_cursor()?;
    drop(guard);
    println!("\nResume with \"fishstick -s {session}\"\nBye!");
    Ok(())
}
