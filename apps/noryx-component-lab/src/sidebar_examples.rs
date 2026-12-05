use super::*;
use noryx_ui::{
    icons::IconName,
    sidebar::{Sidebar, SidebarGroup, SidebarItem},
};
impl Lab {
    pub(super) fn sidebars(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let labels = [
            "Overview",
            "Projects",
            "Files",
            "Activity",
            "Appearance",
            "Unavailable",
        ];
        let icons = [
            IconName::DashboardSquare01,
            IconName::Folder01,
            IconName::File01,
            IconName::Activity01,
            IconName::Settings01,
            IconName::Lock,
        ];
        let item = |area: usize, index: usize| {
            SidebarItem::new(
                SharedString::from(format!("sidebar-demo-{area}-{index}")),
                labels[index],
            )
            .icon(icons[index])
            .selected(self.demo_sidebars[area] == index)
            .disabled(index == 5)
            .when(index == 1 || index == 2, |item| {
                item.badge(ui.badge(if index == 1 { "12" } else { "4" }, false))
            })
            .when(index == 1, |item| {
                item.badge(
                    ui.badge("BETA", false)
                        .variant(noryx_ui::BadgeVariant::Primary),
                )
            })
            .when(index == 4, |item| {
                item.badges([
                    ui.badge("NEW", true),
                    ui.badge("2", false).variant(noryx_ui::BadgeVariant::Violet),
                ])
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.demo_sidebars[area] = index;
                cx.notify();
            }))
        };
        let mut flat = Sidebar::new("sidebar-flat-demo", &self.sidebar_scrolls[0])
            .header(ui.section_title("Flat sidebar", labels.len(), None))
            .footer(ui.island().p_2().child(ui.navigation_label(
                labels[self.demo_sidebars[0]],
                MUTED,
                FONT_META,
            )));
        for index in 0..labels.len() {
            flat = flat.item(item(0, index));
        }
        let grouped = Sidebar::new("sidebar-grouped-demo", &self.sidebar_scrolls[1])
            .header(ui.section_title("Grouped sidebar", labels.len(), None))
            .group(
                SidebarGroup::new("general", "General")
                    .item(item(1, 0))
                    .item(item(1, 3)),
            )
            .group(
                SidebarGroup::new("content", "Content")
                    .item(item(1, 1))
                    .item(item(1, 2)),
            )
            .group(
                SidebarGroup::new("preferences", "Preferences")
                    .item(item(1, 4))
                    .item(item(1, 5)),
            )
            .footer(ui.island().p_2().child(ui.navigation_label(
                labels[self.demo_sidebars[1]],
                MUTED,
                FONT_META,
            )));
        div().flex().flex_col().gap_2()
            .child(ui.island().p_4().child(ui.meta("Flat and grouped navigation use Sidebar, SidebarGroup and SidebarItem. Selection remains independent; Unavailable ignores hover and clicks.")))
            .child(div().flex().flex_wrap().gap_3()
                .child(div().h(px(420.)).child(flat))
                .child(div().h(px(420.)).child(grouped)))
    }
}
