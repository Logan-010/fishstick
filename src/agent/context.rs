use rig::{
    agent::{
        AgentHook, CompletionCallAction, CompletionCallEvent, HookContext, OutcomeAction,
        OutcomeEvent, RequestPatch,
    },
    message::Message,
};

pub struct ContextHook {
    history_budget: usize,
}

impl ContextHook {
    pub fn new(context_window: usize, preamble_bytes: usize) -> Self {
        Self {
            history_budget: context_window.saturating_sub(preamble_bytes + 12_000 + 2048),
        }
    }
}

fn message_size(message: &Message) -> usize {
    serde_json::to_vec(message).map_or(usize::MAX, |value| value.len().saturating_add(128))
}

impl AgentHook for ContextHook {
    async fn on_outcome(&self, _ctx: &HookContext, event: OutcomeEvent<'_>) -> OutcomeAction {
        if let Some(result) = event.tool_result() {
            let output = result.output().render();
            if output.len() > 6000 {
                let mut end = 6000;
                while !output.is_char_boundary(end) {
                    end -= 1;
                }
                return OutcomeAction::rewrite_tool_result(
                    &event,
                    format!(
                        "{}\n[Tool output truncated to fit context; omitted content has not been reviewed.]",
                        &output[..end]
                    ),
                );
            }
        }
        OutcomeAction::proceed()
    }

    async fn on_completion_call(
        &self,
        _ctx: &HookContext,
        event: CompletionCallEvent<'_>,
    ) -> CompletionCallAction {
        let prompt_size = message_size(event.prompt);
        let sizes: Vec<_> = event
            .history
            .iter()
            .map(|message| message_size(message))
            .collect();
        let total = sizes
            .iter()
            .fold(prompt_size, |sum, size| sum.saturating_add(*size));
        if total <= self.history_budget {
            return CompletionCallAction::continue_run();
        }

        if let Some(first) = event.history.first() {
            let mut used = prompt_size.saturating_add(sizes[0]);
            let mut start = event.history.len();
            for index in (1..event.history.len()).rev() {
                used = used.saturating_add(sizes[index]);
                if used > self.history_budget {
                    break;
                }
                if matches!(event.history[index].as_ref(), Message::Assistant(_)) {
                    start = index;
                }
            }
            if start < event.history.len() {
                let history =
                    std::iter::once(first.clone()).chain(event.history[start..].iter().cloned());
                return CompletionCallAction::patch(RequestPatch::new().history(history));
            }
        }

        CompletionCallAction::stop(
            "The current question and latest tool exchange exceed the context budget. Shorten the question or increase context_window to match your model's capacity.",
        )
    }
}
