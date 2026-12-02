use rig::{
    agent::{
        AgentHook, CompletionCallAction, CompletionCallEvent, DispatchAction, DispatchEvent,
        HookContext, OutcomeAction, OutcomeEvent, RequestPatch,
    },
    message::ToolChoice,
};

pub struct ReportHook;

#[derive(Clone)]
struct ReportGenerated;

impl AgentHook for ReportHook {
    async fn on_outcome(&self, ctx: &HookContext, event: OutcomeEvent<'_>) -> OutcomeAction {
        if event.tool_name() == Some("report")
            && event.tool_result().is_some_and(|result| !result.is_error())
        {
            ctx.scratchpad().insert(ReportGenerated);
        }
        OutcomeAction::proceed()
    }

    async fn on_dispatch(&self, ctx: &HookContext, event: DispatchEvent<'_>) -> DispatchAction {
        if event.tool_name().is_some() && ctx.scratchpad().get::<ReportGenerated>().is_some() {
            return DispatchAction::skip(
                "The report has been generated. Make no further tool calls; relay its saved path to the user.",
            );
        }
        DispatchAction::proceed()
    }

    async fn on_completion_call(
        &self,
        ctx: &HookContext,
        _event: CompletionCallEvent<'_>,
    ) -> CompletionCallAction {
        if ctx.scratchpad().get::<ReportGenerated>().is_some() {
            return CompletionCallAction::patch(
                RequestPatch::new()
                    .active_tools(Vec::<String>::new())
                    .tool_choice(ToolChoice::None),
            );
        }
        CompletionCallAction::continue_run()
    }
}
