use rig::{memory::load_async, message::Message, sqlite::SqliteSessionStore};

pub(super) async fn history(
    store: &SqliteSessionStore,
    session: &str,
) -> color_eyre::Result<Vec<(bool, String)>> {
    let conversation = load_async(store, session).await?;
    Ok(conversation
        .messages()
        .iter()
        .filter_map(|message| {
            let text = match message.as_ref() {
                Message::User { .. } => message.rag_text(),
                Message::Assistant(_) => message.final_answer(),
                _ => None,
            }?;
            Some((matches!(message.as_ref(), Message::User { .. }), text))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_rusqlite::Connection;

    #[tokio::test]
    async fn restores_session_messages() {
        let store = SqliteSessionStore::open(Connection::open_in_memory().await.unwrap())
            .await
            .unwrap();
        assert!(history(&store, "unknown").await.unwrap().is_empty());
        let mut conversation = load_async(&store, "saved").await.unwrap();
        conversation.extend([Message::user("Question"), Message::assistant("Answer")]);
        rig::memory::save_async(&store, "saved", &mut conversation)
            .await
            .unwrap();
        assert_eq!(
            history(&store, "saved").await.unwrap(),
            vec![
                (true, String::from("Question")),
                (false, String::from("Answer"))
            ]
        );
    }
}
