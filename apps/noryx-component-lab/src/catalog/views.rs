use super::*;
use c::{Disableable, IconName, Sizable, WindowExt};
use c::{
    accordion::Accordion,
    alert::Alert,
    avatar::Avatar,
    breadcrumb::{Breadcrumb, BreadcrumbItem},
    button::Button,
    calendar::Calendar,
    checkbox::Checkbox,
    collapsible::Collapsible,
    date_picker::DatePicker,
    description_list::DescriptionList,
    divider::Divider,
    input::{Input, NumberInput},
    kbd::Kbd,
    list::ListItem,
    menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem},
    notification::Notification,
    popover::Popover,
    progress::Progress,
    radio::{Radio, RadioGroup},
    select::Select,
    skeleton::Skeleton,
    slider::Slider,
    tab::{Tab, TabBar},
    tag::Tag,
    tree::tree,
};
impl Catalog {
    pub(super) fn page(&self, ui: Theme, cx: &Context<Self>) -> Div {
        match self.kind {
            Kind::Checkboxes => self.checkboxes(ui, cx),
            Kind::Radio => self.radios(ui, cx),
            Kind::Slider | Kind::RangeSlider => self.sliders(ui, cx),
            Kind::NumberInput => self.preview_numberinput(ui),
            Kind::TextArea => panel(
                ui,
                "Multiline · editable and disabled",
                column()
                    .child(Input::new(&self.notes).with_size(self.control_size()).h(px(
                        match self.size {
                            noryx_ui::ControlSize::XSmall => 92.,
                            noryx_ui::ControlSize::Small => 108.,
                            noryx_ui::ControlSize::Default => 124.,
                            noryx_ui::ControlSize::Large => 140.,
                            noryx_ui::ControlSize::XLarge => 156.,
                        },
                    )))
                    .child(
                        Input::new(&self.disabled_inputs[1])
                            .with_size(self.control_size())
                            .disabled(true)
                            .h(px(match self.size {
                                noryx_ui::ControlSize::XSmall => 72.,
                                noryx_ui::ControlSize::Small => 84.,
                                noryx_ui::ControlSize::Default => 100.,
                                noryx_ui::ControlSize::Large => 116.,
                                noryx_ui::ControlSize::XLarge => 132.,
                            })),
                    ),
            ),
            Kind::Password => panel(
                ui,
                "Masked · reveal · disabled",
                column()
                    .child(
                        Input::new(&self.password)
                            .with_size(self.control_size())
                            .mask_toggle()
                            .w(px(320.)),
                    )
                    .child(
                        Input::new(&self.disabled_inputs[2])
                            .with_size(self.control_size())
                            .disabled(true)
                            .w(px(320.)),
                    ),
            ),
            Kind::Combobox => self.preview_combobox(ui),
            Kind::Calendar => panel(
                ui,
                "Choose a date",
                Calendar::new(&self.calendar)
                    .with_size(self.control_size())
                    .w(px(match self.size {
                        noryx_ui::ControlSize::Small => 240.,
                        noryx_ui::ControlSize::Large => 320.,
                        _ => 288.,
                    }))
                    .max_w_full(),
            ),
            Kind::DatePicker => panel(
                ui,
                "Optional date",
                DatePicker::new(&self.date)
                    .with_size(self.control_size())
                    .cleanable(true),
            ),
            Kind::DateRange => panel(
                ui,
                "Start and end date",
                DatePicker::new(&self.dates)
                    .with_size(self.control_size())
                    .number_of_months(2)
                    .cleanable(true),
            ),
            Kind::ColorPicker => self.preview_colorpicker(ui, cx),
            Kind::Tabs => self.tabs(ui, cx),
            Kind::Accordion => self.accordion(ui, cx),
            Kind::Collapsible => self.collapsible(ui, cx),
            Kind::Breadcrumbs => self.breadcrumbs(ui, cx),
            Kind::Avatars => avatars(ui),
            Kind::Alerts => self.alerts(ui, cx),
            Kind::ProgressBar => self.progress(ui, cx),
            Kind::Skeletons => skeletons(ui),
            Kind::Tooltips => self.preview_tooltips(ui),
            Kind::Popover => self.preview_popover(ui),
            Kind::Dialog | Kind::Sheet | Kind::Notifications => self.overlays(ui, cx),
            Kind::ContextMenu | Kind::DropdownMenu => self.menus(ui, cx),
            Kind::Table => self.preview_table(ui),
            Kind::Tree => self.preview_tree(ui),
            Kind::Descriptions => descriptions(ui),
            Kind::Keyboard => self.preview_keyboard(ui),
            Kind::Tags => self.preview_tags(ui, cx),
            Kind::Dividers => self.preview_dividers(ui),
        }
    }
    fn preview_numberinput(&self, ui: Theme) -> Div {
        panel(
            ui,
            "Numeric value · 0–1000",
            column()
                .child(
                    NumberInput::new(&self.number)
                        .with_size(self.control_size())
                        .w(px(260.)),
                )
                .child(
                    NumberInput::new(&self.disabled_inputs[0])
                        .with_size(self.control_size())
                        .disabled(true)
                        .w(px(260.)),
                )
                .child(ui.meta("Use the step buttons, Up/Down keys or type a value.")),
        )
    }
    fn preview_combobox(&self, ui: Theme) -> Div {
        panel(
            ui,
            "Searchable · clearable · disabled",
            column()
                .child(
                    Select::new(&self.combo)
                        .with_size(self.control_size())
                        .placeholder("Choose a map")
                        .cleanable(true)
                        .w(px(320.)),
                )
                .child(
                    Select::new(&self.disabled_combo)
                        .with_size(self.control_size())
                        .placeholder("Disabled")
                        .disabled(true)
                        .w(px(320.)),
                ),
        )
    }
    fn preview_colorpicker(&self, ui: Theme, cx: &Context<Self>) -> Div {
        panel(
            ui,
            "Pick a color",
            column()
                .child(noryx_ui::catalog::color_editor::ColorPicker::new(
                    &self.color,
                    self.size,
                ))
                .child(ui.label(
                    format!("Selected: {:?}", self.color.read(cx).value()),
                    MUTED,
                    FONT_META,
                )),
        )
    }
    fn preview_tooltips(&self, ui: Theme) -> Div {
        panel(
            ui,
            "Hover these triggers · 120 ms delay",
            row()
                .child(
                    Button::new("help")
                        .label("Show help")
                        .debug_selector(|| "catalog-help-tooltip".into())
                        .tooltip("This control uses the shared NORYX theme."),
                )
                .child(
                    Button::new("disabled-help")
                        .label("Unavailable")
                        .disabled(true)
                        .tooltip("Disabled action"),
                ),
        )
    }
    fn preview_popover(&self, ui: Theme) -> Div {
        panel(
            ui,
            "Anchored flyout",
            Popover::new("demo-popover")
                .trigger(Button::new("open-popover").label("Open details"))
                .content(|_, _, _| {
                    column()
                        .p_0()
                        .w(px(280.))
                        .child("Preview details")
                        .child("Click outside this panel to dismiss it.")
                }),
        )
    }
    fn preview_table(&self, ui: Theme) -> Div {
        panel(
            ui,
            "120 rows · column menus for sorting, text, numeric and value filters",
            column()
                .child(div().h(px(330.)).child(self.table.clone()))
                .child(ui.meta("Empty state"))
                .child(div().h(px(140.)).child(self.empty_table.clone())),
        )
    }
    fn preview_tree(&self, ui: Theme) -> Div {
        panel(
            ui,
            "Expand folders · select items · arrow-key navigation",
            div()
                .h(px(320.))
                .child(tree(&self.tree, |index, entry, selected, _, _| {
                    ListItem::new(index)
                        .h(px(30.))
                        .py_0()
                        .selected(selected)
                        .pl(px(20. * entry.depth() as f32))
                        .child(
                            row()
                                .gap_2()
                                .child(c::Icon::new(if entry.is_folder() {
                                    if entry.is_expanded() {
                                        IconName::ChevronDown
                                    } else {
                                        IconName::ChevronRight
                                    }
                                } else {
                                    IconName::File
                                }))
                                .child(entry.item().label.clone()),
                        )
                })),
        )
    }
    fn preview_keyboard(&self, ui: Theme) -> Div {
        panel(
            ui,
            "Keyboard shortcuts",
            row()
                .child(Kbd::new(
                    Keystroke::parse("ctrl-k").expect("Valid shortcut"),
                ))
                .child(Kbd::new(
                    Keystroke::parse("ctrl-shift-s").expect("Valid shortcut"),
                ))
                .child(Kbd::new(
                    Keystroke::parse("escape").expect("Valid shortcut"),
                )),
        )
    }
    fn preview_dividers(&self, ui: Theme) -> Div {
        panel(
            ui,
            "Labeled, solid and dashed",
            column()
                .child("Content above")
                .child(Divider::horizontal().label("Section"))
                .child("Content below")
                .child(Divider::horizontal_dashed())
                .child(
                    div()
                        .h(px(40.))
                        .flex()
                        .gap_4()
                        .child("Left")
                        .child(Divider::vertical())
                        .child("Right"),
                ),
        )
    }
    fn checkboxes(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let live = div().debug_selector(|| "catalog-live-check".into()).child(
            Checkbox::new("live-check")
                .with_size(self.control_size())
                .label("Enable this option")
                .checked(self.checked)
                .on_click(cx.listener(|this, checked, _, cx| {
                    this.checked = *checked;
                    cx.notify();
                })),
        );
        panel(
            ui,
            "Independent selection",
            column()
                .child(live)
                .child(
                    Checkbox::new("checked")
                        .with_size(self.control_size())
                        .label("Checked")
                        .checked(true),
                )
                .child(
                    Checkbox::new("disabled")
                        .with_size(self.control_size())
                        .label("Disabled")
                        .disabled(true),
                )
                .child(
                    Checkbox::new("disabled-checked")
                        .with_size(self.control_size())
                        .label("Checked, disabled")
                        .checked(true)
                        .disabled(true),
                )
                .child(ui.meta(format!("Live value: {}", self.checked))),
        )
    }
    fn radios(&self, ui: Theme, cx: &Context<Self>) -> Div {
        panel(
            ui,
            "Exclusive selection",
            column()
                .child(
                    RadioGroup::horizontal("radio-live")
                        .selected_index(Some(self.radio))
                        .children([
                            Radio::new("r0")
                                .label("Automatic")
                                .with_size(self.control_size()),
                            Radio::new("r1")
                                .label("Manual")
                                .with_size(self.control_size()),
                            Radio::new("r2")
                                .label("Unavailable")
                                .disabled(true)
                                .with_size(self.control_size()),
                        ])
                        .on_click(cx.listener(|this, index, _, cx| {
                            this.radio = *index;
                            cx.notify();
                        })),
                )
                .child(
                    RadioGroup::vertical("radio-disabled")
                        .selected_index(Some(0))
                        .disabled(true)
                        .children([
                            Radio::new("rd0")
                                .label("Selected, disabled")
                                .with_size(self.control_size()),
                            Radio::new("rd1")
                                .label("Disabled")
                                .with_size(self.control_size()),
                        ]),
                )
                .child(ui.meta(format!("Selected option: {}", self.radio + 1))),
        )
    }
    fn sliders(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let state = if self.kind == Kind::RangeSlider {
            &self.range
        } else {
            &self.slider
        };
        panel(
            ui,
            "Interactive and disabled",
            column()
                .child(
                    div()
                        .w(px(420.))
                        .debug_selector(|| "catalog-sized-slider".into())
                        .child(Slider::new(state).with_size(self.control_size())),
                )
                .child(ui.meta(format!("Current value: {:?}", state.read(cx).value())))
                .child(
                    div()
                        .w(px(420.))
                        .debug_selector(|| "catalog-disabled-slider".into())
                        .child(
                            Slider::new(
                                &self.disabled_sliders[usize::from(self.kind == Kind::RangeSlider)],
                            )
                            .with_size(self.control_size())
                            .disabled(true),
                        ),
                ),
        )
    }
    fn tabs(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let tabs = || {
            [
                Tab::new().with_size(self.control_size()).label("Overview"),
                Tab::new().with_size(self.control_size()).label("Details"),
                Tab::new()
                    .with_size(self.control_size())
                    .label("Unavailable")
                    .disabled(true),
            ]
        };
        panel(
            ui,
            "Underline and segmented variants",
            column()
                .child(
                    TabBar::new("tabs-underline")
                        .with_size(self.control_size())
                        .underline()
                        .selected_index(self.tab)
                        .children(tabs())
                        .on_click(cx.listener(|this, index, _, cx| {
                            this.tab = *index;
                            cx.notify();
                        })),
                )
                .child(
                    TabBar::new("tabs-segmented")
                        .with_size(self.control_size())
                        .segmented()
                        .selected_index(self.tab)
                        .children(tabs())
                        .on_click(cx.listener(|this, index, _, cx| {
                            this.tab = *index;
                            cx.notify();
                        })),
                )
                .child(ui.label(
                    if self.tab == 0 {
                        "Overview content"
                    } else {
                        "Detail content"
                    },
                    TEXT,
                    FONT_BODY,
                )),
        )
    }
    fn accordion(&self, ui: Theme, cx: &Context<Self>) -> Div {
        panel(
            ui,
            "Multiple sections can be open",
            Accordion::new("accordion")
                .multiple(true)
                .on_toggle_click({
                    let entity = cx.entity();
                    move |indices, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.accordion_open = indices.to_vec();
                            cx.notify();
                        })
                    }
                })
                .item(|item| {
                    item.title("What is shared?")
                        .open(self.accordion_open.contains(&0))
                        .child("Controls, assets, colors, typography and native shell behavior.")
                })
                .item(|item| {
                    item.title(
                        div()
                            .debug_selector(|| "accordion-second".into())
                            .child("Where is this used?"),
                    )
                    .open(self.accordion_open.contains(&1))
                    .child("Component Lab consumes the same noryx-ui package as Tools.")
                })
                .item(|item| {
                    item.title(
                        div()
                            .debug_selector(|| "accordion-disabled".into())
                            .child("Unavailable section"),
                    )
                    .disabled(true)
                    .child("Disabled content")
                }),
        )
    }
    fn collapsible(&self, ui: Theme, cx: &Context<Self>) -> Div {
        panel(
            ui,
            "Controlled disclosure",
            Collapsible::new()
                .open(self.expanded)
                .child(
                    ui.button(
                        "disclosure",
                        if self.expanded {
                            "Hide details"
                        } else {
                            "Show details"
                        },
                        false,
                        true,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.expanded = !this.expanded;
                        cx.notify();
                    })),
                )
                .content(
                    ui.meta("The expanded content preserves its state until explicitly closed."),
                ),
        )
    }
    fn breadcrumbs(&self, ui: Theme, cx: &Context<Self>) -> Div {
        panel(
            ui,
            "Clickable hierarchy",
            column()
                .child(
                    Breadcrumb::new()
                        .child(BreadcrumbItem::new("Library").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.feedback = "Library selected".into();
                                cx.notify();
                            },
                        )))
                        .child(BreadcrumbItem::new("Savegames").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.feedback = "Savegames selected".into();
                                cx.notify();
                            },
                        )))
                        .child(BreadcrumbItem::new("Snapshot").disabled(true)),
                )
                .child(ui.meta(self.feedback.clone())),
        )
    }
    fn alerts(&self, ui: Theme, cx: &Context<Self>) -> Div {
        panel(
            ui,
            "Semantic states and dismissal",
            column()
                .child(Alert::info("alert-info", "Additional information.").title("Information"))
                .child(Alert::success("alert-success", "The operation completed."))
                .child(Alert::warning(
                    "alert-warning",
                    "Review this before continuing.",
                ))
                .child(Alert::error("alert-error", "The example operation failed."))
                .child(
                    Alert::info("alert-close", "Dismiss this message.")
                        .visible(!self.dismissed)
                        .on_close(cx.listener(|this, _, _, cx| {
                            this.dismissed = true;
                            cx.notify();
                        })),
                )
                .child(
                    ui.button("restore-alert", "Restore message", false, self.dismissed)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dismissed = false;
                            cx.notify();
                        })),
                ),
        )
    }
    fn progress(&self, ui: Theme, cx: &Context<Self>) -> Div {
        panel(
            ui,
            "Determinate progress",
            column()
                .child(Progress::new().value(0.))
                .child(Progress::new().value(self.progress))
                .child(Progress::new().value(100.))
                .child(ui.meta(format!("{}% complete", self.progress as u32)))
                .child(
                    ui.button("advance", "Advance 10%", true, true)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.progress = if this.progress >= 100. {
                                0.
                            } else {
                                (this.progress + 10.).min(100.)
                            };
                            cx.notify();
                        })),
                ),
        )
    }
    fn overlays(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let kind = self.kind;
        let button = ui
            .button(
                "open-overlay",
                match kind {
                    Kind::Dialog => "Open dialog",
                    Kind::Sheet => "Open sheet",
                    _ => "Show notification",
                },
                true,
                true,
            )
            .debug_selector(|| "catalog-open-overlay".into())
            .on_click(cx.listener(move |this, _, window, cx| {
                open_example(kind, cx.entity(), window, cx);
                this.feedback = "Example opened".into();
                cx.notify();
            }));
        panel(
            ui,
            "Open the live example",
            column()
                .child(button)
                .when(kind == Kind::Notifications, |view| {
                    view.child(notification_buttons())
                })
                .child(ui.meta(self.feedback.clone())),
        )
    }
    fn menu(
        &self,
        cx: &Context<Self>,
    ) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
        let entity = cx.entity();
        move |menu, _, _| {
            let entity = entity.clone();
            menu.item(
                PopupMenuItem::new("Example action").on_click(move |_, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.feedback = "Menu action selected".into();
                        cx.notify();
                    });
                }),
            )
            .separator()
            .item(PopupMenuItem::new("Checked entry").checked(true))
            .item(PopupMenuItem::new("Unavailable").disabled(true))
        }
    }
    fn menus(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let content = if self.kind == Kind::ContextMenu {
            div()
                .w_full()
                .p_8()
                .rounded(px(4.))
                .bg(ui.rgb(SURFACE))
                .child("Right-click here")
                .context_menu(self.menu(cx))
                .into_any_element()
        } else {
            Button::new("dropdown-trigger")
                .debug_selector(|| "catalog-dropdown-trigger".into())
                .label("Open menu")
                .dropdown_caret(true)
                .dropdown_menu(self.menu(cx))
                .into_any_element()
        };
        panel(
            ui,
            "Menu actions",
            column()
                .child(content)
                .child(ui.meta(self.feedback.clone())),
        )
    }
}
fn avatars(ui: Theme) -> Div {
    panel(
        ui,
        "Fallbacks · no network access",
        row()
            .child(Avatar::new().name("Noryx Systems").with_size(px(32.)))
            .child(Avatar::new().name("Uptime Tools").with_size(px(44.)))
            .child(Avatar::new().placeholder(IconName::User).with_size(px(56.))),
    )
}
fn skeletons(ui: Theme) -> Div {
    panel(
        ui,
        "Loading placeholders",
        column()
            .child(Skeleton::new().w(px(300.)).h(px(24.)))
            .child(Skeleton::new().secondary().w(px(420.)).h(px(16.)))
            .child(
                row().child(Skeleton::new().size(px(44.))).child(
                    column()
                        .child(Skeleton::new().w(px(220.)).h(px(16.)))
                        .child(Skeleton::new().w(px(140.)).h(px(16.))),
                ),
            ),
    )
}
fn descriptions(ui: Theme) -> Div {
    panel(
        ui,
        "Structured information",
        column()
            .child(
                DescriptionList::horizontal()
                    .columns(2)
                    .bordered(true)
                    .item("Application", "Uptime Tools", 1)
                    .item("Version", env!("CARGO_PKG_VERSION"), 1)
                    .item("Status", "Synthetic preview", 2),
            )
            .child(DescriptionList::vertical().item(
                "Description",
                "Readable supporting information without editable-input styling.",
                1,
            )),
    )
}
impl Catalog {
    fn preview_tags(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let mut chips = row();
        for (index, label) in ["Hardware", "Scenarios", "Favorites"]
            .into_iter()
            .enumerate()
        {
            chips = chips.child(
                ui.tag(
                    SharedString::from(format!("tag-{index}")),
                    label,
                    self.selected_tags[index],
                    self.size,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected_tags[index] = !this.selected_tags[index];
                    cx.notify();
                })),
            );
        }
        panel(
            ui,
            "Tags describe categories; badges show a status or count",
            column()
                .child(ui.label(
                    "Click tags to select or clear a category.",
                    MUTED,
                    FONT_BODY,
                ))
                .child(chips)
                .child(
                    row()
                        .child(Tag::success().child("Success"))
                        .child(Tag::warning().child("Warning"))
                        .child(Tag::danger().child("Error")),
                )
                .child(ui.badge("3 ITEMS", false)),
        )
    }
}

pub(super) fn open_example(kind: Kind, entity: Entity<Catalog>, window: &mut Window, cx: &mut App) {
    match kind {
        Kind::Dialog => noryx_ui::catalog::dialog::open(window, cx, move |dialog, _, _| {
            let entity = entity.clone();
            dialog
                .title("Confirm example action")
                .confirm()
                .child("This preview does not modify any files.")
                .on_ok(move |_, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.feedback = "Confirmed".into();
                        cx.notify();
                    });
                    true
                })
        }),
        Kind::Sheet => noryx_ui::catalog::sheet::open(window, cx, |sheet, _, cx| {
            sheet.title("Details").child(Theme::get(cx).label(
                "Supporting information in a dismissible side sheet.",
                TEXT,
                FONT_BODY,
            ))
        }),
        _ => window.push_notification(
            Notification::success("Example completed.").title("NORYX Component Lab"),
            cx,
        ),
    }
}
fn notification_buttons() -> Div {
    row()
        .child(
            Button::new("note-info")
                .label("Info")
                .on_click(|_, window, cx| {
                    window.push_notification(Notification::info("Information message"), cx);
                }),
        )
        .child(
            Button::new("note-warning")
                .label("Warning")
                .on_click(|_, window, cx| {
                    window.push_notification(Notification::warning("Warning message"), cx);
                }),
        )
        .child(
            Button::new("note-error")
                .label("Error")
                .on_click(|_, window, cx| {
                    window.push_notification(Notification::error("Error message"), cx);
                }),
        )
}
