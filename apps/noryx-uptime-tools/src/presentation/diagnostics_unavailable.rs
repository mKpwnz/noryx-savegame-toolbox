//! Windows process-memory diagnostics are not exposed on Linux.
use super::*;
pub(super) struct State;
impl State {
    pub(super) fn new(_: &mut Context<Manager>) -> Self {
        Self
    }
}
impl Manager {
    pub(super) fn watch_diagnostics_inputs(&mut self, _: &mut Context<Self>) {}
    pub(super) fn diagnostics_timer(&mut self, _: &mut Context<Self>) {}
    pub(super) fn diagnostics_page(&self, _: &Context<Self>) -> Div {
        let _ = &self.diagnostics;
        self.ui.heading(
            "Diagnostics",
            "Process-memory diagnostics are available on Windows only.",
        )
    }
}
