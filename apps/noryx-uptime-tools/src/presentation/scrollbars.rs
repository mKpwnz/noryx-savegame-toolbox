use super::*;
pub(super) use noryx_ui::scroll::{Area, ScrollState};
impl Manager {
    pub(super) fn scroller(&self, area: Area, content: Stateful<Div>, _: &Context<Self>) -> Div {
        self.scrolls[area as usize].view(self.ui.0, area, content)
    }
    pub(super) fn scroll_to_start(&self, area: Area) {
        self.scrolls[area as usize].scroll_to_start();
    }
    #[cfg(windows)]
    pub(super) fn scroll_to_end(&self, area: Area) {
        self.scrolls[area as usize].scroll_to_end();
    }
}
