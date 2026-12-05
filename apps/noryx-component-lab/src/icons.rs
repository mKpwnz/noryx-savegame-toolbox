//! Standalone offline Icons browser. Artwork and rendering live in noryx-ui.
use super::*;
use noryx_ui::icons::{self, CATEGORIES, Icon, IconName};
#[cfg(windows)]
pub(super) mod audit;
mod details;
const ROW_HEIGHT: f32 = 128.;

pub(super) struct AppearanceToggle;
pub(super) struct Browser {
    query: Entity<input::TextInput>,
    _query_watch: Subscription,
    applied_query: String,
    category: Option<&'static str>,
    category_metadata: Vec<(Option<&'static str>, usize, IconName)>,
    results: Vec<IconName>,
    selected: Option<IconName>,
    columns: usize,
    rendered_cards: usize,
    nav: ScrollState,
    grid: UniformListScrollHandle,
}
impl EventEmitter<AppearanceToggle> for Browser {}
impl Browser {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let query =
            cx.new(|cx| input::TextInput::new(cx, "").with_placeholder("Search all icons…"));
        let watch = cx.observe(&query, |this, _, cx| {
            if this.query.read(cx).value() != this.applied_query {
                this.refresh(cx);
            }
        });
        Self {
            query,
            _query_watch: watch,
            applied_query: String::new(),
            category: None,
            category_metadata: std::iter::once(None)
                .chain(CATEGORIES.iter().map(|category| Some(category.slug)))
                .chain([Some("uncategorized")])
                .map(|slug| {
                    let mut matches = icons::search("", slug);
                    let first = matches.next();
                    let count = usize::from(first.is_some()) + matches.count();
                    (
                        slug,
                        count,
                        if slug.is_none() {
                            IconName::GridView
                        } else {
                            first.unwrap_or(IconName::GridView)
                        },
                    )
                })
                .collect(),
            results: IconName::ALL.to_vec(),
            selected: Some(IconName::Home01),
            columns: 1,
            rendered_cards: 0,
            nav: ScrollState::new(),
            grid: UniformListScrollHandle::new(),
        }
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.applied_query = self.query.read(cx).value().to_owned();
        self.results = icons::search(&self.applied_query, self.category).collect();
        if self
            .selected
            .is_none_or(|selected| !self.results.contains(&selected))
        {
            self.selected = self.results.first().copied();
        }
        self.grid.scroll_to_item_strict(0, ScrollStrategy::Top);
        cx.notify();
    }
    fn category_row(
        &self,
        ui: Theme,
        slug: Option<&'static str>,
        title: &'static str,
        cx: &Context<Self>,
    ) -> noryx_ui::sidebar::SidebarItem {
        let (_, count, icon) = self
            .category_metadata
            .iter()
            .find(|row| row.0 == slug)
            .expect("Static category metadata");
        noryx_ui::sidebar::SidebarItem::new(
            SharedString::from(format!("icons-category-{}", slug.unwrap_or("all"))),
            title,
        )
        .icon(*icon)
        .selected(self.category == slug)
        .badge(ui.badge(count.to_string(), false))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.category = slug;
            this.refresh(cx);
        }))
    }
    fn sidebar(&self, ui: Theme, cx: &Context<Self>) -> noryx_ui::sidebar::Sidebar {
        let mut rows = div()
            .id("icons-category-list")
            .flex()
            .flex_col()
            .gap_1()
            .child(self.category_row(ui, None, "All Icons", cx));
        for category in CATEGORIES {
            rows = rows.child(self.category_row(ui, Some(category.slug), category.title, cx));
        }
        if icons::search("", Some("uncategorized")).next().is_some() {
            rows = rows.child(self.category_row(ui, Some("uncategorized"), "Uncategorized", cx));
        }
        noryx_ui::sidebar::Sidebar::new("icons-navigation", &self.nav)
            .header(ui.section_title("Categories", CATEGORIES.len(), None))
            .content(rows)
    }

    fn title(&self, ui: Theme, cx: &Context<Self>) -> Div {
        ui.island().px_5().py_4().child(
            div()
                .flex()
                .items_start()
                .gap_4()
                .child(
                    ui.heading(
                        "Icons",
                        "Browse the complete offline Stroke Rounded collection.",
                    )
                    .flex_1()
                    .min_w_0(),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(ui.label("Light", if ui.dark { MUTED } else { TEXT }, FONT_META))
                        .child(
                            ui.switch("icons-appearance-toggle", ui.dark, true)
                                .on_click(cx.listener(|_, _, _, cx| cx.emit(AppearanceToggle))),
                        )
                        .child(ui.label("Dark", if ui.dark { TEXT } else { MUTED }, FONT_META)),
                ),
        )
    }
    pub(super) fn open_details(
        &mut self,
        name: IconName,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected = Some(name);
        details::open(name, window, cx);
        cx.notify();
    }
    fn card(&self, name: IconName, ui: Theme, cx: &Context<Self>) -> Stateful<Div> {
        let selected = self.selected == Some(name);
        div()
            .id(SharedString::from(format!("icon-{}", name.info().slug)))
            .debug_selector(move || format!("icon-{}", name.info().slug))
            .flex_1()
            .min_w_0()
            .h(px(120.))
            .relative()
            .p_3()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .rounded(px(4.))
            .cursor_pointer()
            .bg(ui.rgb(if selected { HOVER } else { BG }))
            .hover(|style| style.bg(ui.rgb(HOVER)))
            .child(Icon::new(name).size(28.).color(ui.rgb(TEXT)))
            .child(
                ui.label(name.info().slug.replace('-', " "), TEXT, FONT_META)
                    .w_full()
                    .line_height(px(20.))
                    .line_clamp(3)
                    .text_center(),
            )
            .when(selected, |card| {
                card.child(
                    div()
                        .absolute()
                        .top_2()
                        .right_2()
                        .child(Icon::new(IconName::Tick02).size(12.).color(ui.rgb(TEXT))),
                )
            })
            .on_click(cx.listener(move |this, _, window, cx| this.open_details(name, window, cx)))
    }
    fn row(&self, index: usize, ui: Theme, cx: &Context<Self>) -> Div {
        let icons = row_slice(&self.results, index, self.columns);
        let mut row = div().h(px(ROW_HEIGHT)).pb_2().w_full().flex().gap_2();
        for &name in icons {
            row = row.child(self.card(name, ui, cx));
        }
        for _ in icons.len()..self.columns {
            row = row.child(div().flex_1().min_w_0());
        }
        row
    }
    fn grid(&self, ui: Theme, cx: &Context<Self>) -> Div {
        use noryx_ui::catalog::controls::scroll::{Scrollbar, ScrollbarShow};
        if self.results.is_empty() {
            return div().flex_1().child(
                ui.island()
                    .p_4()
                    .w_full()
                    .child(ui.heading("No icons found", "Try another name or choose All Icons.")),
            );
        }
        div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .relative()
            .overflow_hidden()
            .child(
                uniform_list(
                    "icons-virtual-grid",
                    self.results.len().div_ceil(self.columns),
                    cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                        this.rendered_cards = range.len() * this.columns;
                        range
                            .map(|index| this.row(index, ui, cx))
                            .collect::<Vec<_>>()
                    }),
                )
                .track_scroll(self.grid.clone())
                .h_full()
                .w_full()
                .pr(px(16.)),
            )
            .child(Scrollbar::vertical(&self.grid).scrollbar_show(ScrollbarShow::Always))
    }
}
impl Render for Browser {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::get(cx);
        self.columns = column_count(window.viewport_size().width / px(1.));
        div()
            .size_full()
            .min_w_0()
            .flex()
            .gap_2()
            .child(self.sidebar(ui, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.title(ui, cx))
                    .child(ui.island().p_2().child(self.query.clone()))
                    .child(self.grid(ui, cx))
                    .child(
                        ui.island()
                            .p_2()
                            .child(ui.meta(format!("{} icons", self.results.len()))),
                    ),
            )
    }
}
fn column_count(width: f32) -> usize {
    if !width.is_finite() {
        return 1;
    }
    (((width - SIDEBAR_WIDTH - 40.) / 168.).floor() as usize).clamp(1, 12)
}
fn row_slice(results: &[IconName], row: usize, columns: usize) -> &[IconName] {
    let columns = columns.clamp(1, 12);
    let start = row.saturating_mul(columns).min(results.len());
    &results[start..start.saturating_add(columns).min(results.len())]
}

#[cfg(test)]
mod tests {
    use super::{IconName, column_count, icons, row_slice};
    #[test]
    fn virtual_rows_cover_the_catalogue_at_every_supported_width() {
        let results: Vec<_> = icons::search("", None).collect();
        for columns in 1..=12 {
            let flattened: Vec<_> = (0..results.len().div_ceil(columns))
                .flat_map(|row| row_slice(&results, row, columns).iter().copied())
                .collect();
            assert_eq!(flattened, IconName::ALL);
            assert!(row_slice(&results, usize::MAX, columns).is_empty());
        }
        assert_eq!(column_count(f32::NAN), 1);
        assert_eq!(column_count(100.), 1);
        assert_eq!(column_count(10000.), 12);
        assert!(row_slice(&[], 0, 0).is_empty());
    }
    #[test]
    fn every_embedded_svg_can_be_rasterized_at_control_sizes() {
        for &name in IconName::ALL {
            let tree = resvg::usvg::Tree::from_data(name.svg(), &resvg::usvg::Options::default())
                .unwrap_or_else(|error| panic!("{}: {error}", name.info().slug));
            for size in [24, 32, 40] {
                let mut pixels = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
                resvg::render(
                    &tree,
                    resvg::tiny_skia::Transform::from_scale(size as f32 / 24., size as f32 / 24.),
                    &mut pixels.as_mut(),
                );
                assert!(
                    pixels.pixels().iter().any(|pixel| pixel.alpha() > 0),
                    "{}",
                    name.info().slug
                );
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod regression;
