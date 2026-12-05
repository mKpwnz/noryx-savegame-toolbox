//! Functional BETA pages use only the decoded selected snapshot and shared controls.
use super::*;
use crate::save::analysis::{Analysis, Area, FieldDef, FieldKind};
use rmpv::Value;
pub(super) struct FieldState {
    pub definition: FieldDef,
    pub accepted: Value,
    pub draft: String,
    pub editing: bool,
    pub input: Option<Entity<input::TextInput>>,
    pub choice: Option<Entity<select::ChoiceState>>,
    pub number: Option<Entity<noryx_ui::catalog::controls::input::InputState>>,
    error: Option<String>,
}
pub(super) struct State {
    pub analysis: Analysis,
    pub fields: Vec<FieldState>,
    pub query: Entity<input::TextInput>,
    expanded: BTreeSet<String>,
    pub(super) detail: Option<usize>,
    pub(super) part_detail: Option<usize>,
    pub(super) detail_focus: FocusHandle,
    pub(super) tables: [Entity<noryx_ui::catalog::data_table::DataTable>; 3],
    pub(super) table_records: [Vec<String>; 3],
    pub(super) table_query: String,
}
impl State {
    pub fn new(window: &mut Window, cx: &mut Context<Manager>) -> Self {
        let query = cx.new(|cx| {
            input::TextInput::new(cx, "")
                .with_placeholder("Search name, ID, type or saved properties…")
        });
        cx.observe(&query, |_, _, cx| cx.notify()).detach();
        Self {
            analysis: Analysis::default(),
            fields: Vec::new(),
            query,
            expanded: BTreeSet::new(),
            detail: None,
            part_detail: None,
            detail_focus: cx.focus_handle(),
            tables: super::inventory_ui::tables(window, cx),
            table_records: std::array::from_fn(|_| Vec::new()),
            table_query: String::new(),
        }
    }
    pub fn reset(&mut self, analysis: Analysis, cx: &mut Context<Manager>) {
        self.fields = analysis
            .fields
            .iter()
            .map(|definition| FieldState {
                accepted: definition.original.clone(),
                draft: definition.input(&definition.original),
                definition: definition.clone(),
                editing: false,
                input: None,
                choice: None,
                number: None,
                error: None,
            })
            .collect();
        self.analysis = analysis;
        self.populate_tables(cx);
        self.expanded.clear();
        self.query.update(cx, |input, cx| input.set_value("", cx));
    }
    pub fn changed(&self) -> bool {
        self.fields
            .iter()
            .any(|field| field.accepted != field.definition.original)
    }
    pub fn pending(&self) -> bool {
        self.fields.iter().any(|field| field.editing)
    }
    pub fn edits(&self) -> Vec<save::editing::Edit> {
        self.fields
            .iter()
            .filter(|field| field.accepted != field.definition.original)
            .map(|field| save::editing::Edit {
                id: field.definition.id.clone(),
                value: field.accepted.clone(),
            })
            .collect()
    }
    pub fn labels(&self) -> Vec<String> {
        self.fields
            .iter()
            .filter(|field| field.accepted != field.definition.original)
            .map(|field| {
                format!(
                    "{} [{}]: {} → {}",
                    field.definition.label,
                    field.definition.id,
                    field.definition.input(&field.definition.original),
                    field.definition.input(&field.accepted)
                )
            })
            .collect()
    }
}
#[derive(Clone, Copy)]
pub(super) enum Action {
    Edit,
    Reset,
    Save,
    Restore,
    Toggle,
}
impl Manager {
    pub(super) fn beta_action(
        &mut self,
        index: usize,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_busy() {
            return;
        }
        let after_edit_focus = if self.editor.beta.detail.is_some() {
            self.editor.beta.detail_focus.clone()
        } else {
            self.focus.clone()
        };
        let Some(field) = self.editor.beta.fields.get_mut(index) else {
            return;
        };
        if !matches!(action, Action::Edit | Action::Restore) && !field.editing {
            return;
        }
        self.plan = None;
        field.error = None;
        match action {
            Action::Edit => {
                field.editing = true;
                field.draft = field.definition.input(&field.accepted);
                let rule = match field.definition.kind {
                    FieldKind::Integer(min, max) => {
                        Some(numeric::Rule::Integer(min as i128, max as i128))
                    }
                    FieldKind::Decimal(min, max) => Some(numeric::Rule::Decimal(min, max, 0.1)),
                    _ => None,
                };
                if let Some(rule) = rule {
                    let input = numeric::new(&field.draft, rule, window, cx);
                    input.focus_handle(cx).focus(window);
                    field.number = Some(input);
                } else if matches!(field.definition.kind, FieldKind::Text) {
                    let value = field.draft.clone();
                    let input = cx.new(|cx| input::TextInput::new(cx, &value));
                    cx.observe(&input, |_, _, cx| cx.notify()).detach();
                    input.focus_handle(cx).focus(window);
                    field.input = Some(input);
                }
            }
            Action::Reset => {
                field.editing = false;
                field.input = None;
                field.number = None;
                after_edit_focus.focus(window);
            }
            Action::Restore => {
                field.accepted = field.definition.original.clone();
                field.editing = false;
                field.input = None;
                field.number = None;
                after_edit_focus.focus(window);
            }
            Action::Toggle => {
                field.draft = if field.draft == "true" {
                    "false"
                } else {
                    "true"
                }
                .into();
            }
            Action::Save => {
                let value = field
                    .number
                    .as_ref()
                    .map(|number| number.read(cx).value().to_string())
                    .or_else(|| {
                        field
                            .input
                            .as_ref()
                            .map(|input| input.read(cx).value().to_owned())
                    })
                    .unwrap_or_else(|| field.draft.clone());
                match field.definition.parse(&value) {
                    Ok(value) => {
                        if matches!(field.definition.kind, FieldKind::Unlock(_))
                            && field.definition.original.as_bool() == Some(true)
                            && value.as_bool() == Some(false)
                        {
                            field.error=Some("An existing service unlock cannot be removed while saved workload dependencies are unverified.".into());
                        } else {
                            field.accepted = value;
                            field.editing = false;
                            field.input = None;
                            field.number = None;
                            after_edit_focus.focus(window);
                        }
                    }
                    Err(error) => field.error = Some(error.to_string()),
                }
            }
        }
        if matches!(action, Action::Edit) {
            self.create_field_select(index, window, cx);
        }
        if !self.editor.beta.fields[index].editing {
            self.editor.beta.fields[index].choice = None;
        }
        cx.notify();
    }
    pub(super) fn beta_field(&self, index: usize, cx: &Context<Self>) -> Div {
        self.ui
            .island()
            .p_4()
            .mb_2()
            .child(self.beta_field_content(index, cx))
    }
    pub(super) fn beta_field_content(&self, index: usize, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let field = &self.editor.beta.fields[index];
        let mut row = div().flex().items_center().gap_2().mt_2();
        let contents = if matches!(
            field.definition.kind,
            FieldKind::Bool | FieldKind::Unlock(_)
        ) {
            div()
                .flex_1()
                .h(px(noryx_ui::CONTROL_HEIGHT))
                .flex()
                .items_center()
                .child(
                    ui.switch(
                        SharedString::from(format!("beta-toggle-{index}")),
                        if field.editing {
                            field.draft == "true"
                        } else {
                            field.accepted.as_bool().unwrap_or(false)
                        },
                        field.editing && !self.is_busy(),
                    )
                    .debug_selector(move || format!("beta-switch-{index}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.beta_action(index, Action::Toggle, window, cx)
                    })),
                )
                .into_any_element()
        } else if field.editing {
            match &field.definition.kind {
                FieldKind::Integer(_, _) | FieldKind::Decimal(_, _) => div()
                    .flex_1()
                    .min_w_0()
                    .children(
                        field
                            .number
                            .as_ref()
                            .map(|input| numeric::view(input, !self.is_busy())),
                    )
                    .into_any_element(),
                FieldKind::Choice(_) => div()
                    .flex_1()
                    .child(self.select_button(select::Target::Beta(index), cx))
                    .into_any_element(),
                _ => div()
                    .flex_1()
                    .min_w_0()
                    .children(field.input.clone())
                    .into_any_element(),
            }
        } else {
            ui.input_frame(
                div()
                    .id(SharedString::from(format!("beta-locked-{index}")))
                    .flex_1()
                    .min_w_0(),
                false,
                false,
            )
            .child(ui.input_contents(ui.label(
                crate::save::analysis::text(&field.accepted),
                TEXT,
                FONT_META,
            )))
            .into_any_element()
        };
        row = row.child(contents);
        let actions = if field.editing {
            vec![
                (Action::Reset, "Reset", false),
                (Action::Save, "Save", true),
            ]
        } else if field.accepted != field.definition.original {
            vec![
                (Action::Restore, "Restore original value", false),
                (Action::Edit, "Edit", false),
            ]
        } else {
            vec![(Action::Edit, "Edit", false)]
        };
        for (action, label, primary) in actions {
            row = row.child(
                ui.button(
                    SharedString::from(format!("beta-{label}-{index}")),
                    label,
                    primary,
                    !self.is_busy(),
                )
                .debug_selector(move || format!("beta-action-{label}-{index}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.beta_action(index, action, window, cx)
                })),
            );
        }
        div()
            .child(
                ui.label(field.definition.label.clone(), TEXT, FONT_BODY)
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(row)
            .when_some(field.error.as_ref(), |this, error| {
                this.child(ui.label(error.clone(), 0xF59290, FONT_META).mt_2())
            })
    }
    pub(super) fn beta_content(&self, area: Area, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let state = &self.editor.beta;
        let service = match self.editor.section {
            editor_ui::Section::Service(service) => Some(service),
            _ => None,
        };
        let (title, description) = match area {
            Area::Overview => (
                "Snapshot overview",
                "Inventory and findings from the selected snapshot; not live monitoring.",
            ),
            Area::Services => (
                "Services",
                "Edit service settings, unlocks and replica targets. Targets do not create capacity.",
            ),
            Area::Hardware => (
                "Hardware & components",
                "Inspect saved devices and parts. Condition, wear and saved status are separate values.",
            ),
            Area::Network => ("Network", "Saved links, devices and network configuration."),
            Area::Customers => (
                "Customers & workloads",
                "Saved customer and workload records with supported editable policies and names.",
            ),
            Area::Diagnostics => (
                "Snapshot diagnostics",
                "Evidence from the saved data. Unknown or absent data is never assumed healthy.",
            ),
        };
        let title = service.map_or(title, |service| service.label());
        if super::inventory_ui::table_index(area).is_some() {
            return div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_2()
                .child(ui.island().p_4().child(ui.heading(title, description)))
                .child(self.inventory_table(area, cx));
        }

        let mut body = div().w_full();
        if area == Area::Overview {
            let mut metrics = div().flex().flex_wrap().gap_2().mb_2();
            for (kind, count) in &state.analysis.counts {
                metrics = metrics.child(
                    ui.island()
                        .w(px(200.))
                        .p_4()
                        .child(ui.meta(kind.clone()))
                        .child(
                            ui.label(count.to_string(), TEXT, 24.)
                                .font_weight(FontWeight::SEMIBOLD)
                                .mt_2(),
                        ),
                );
            }
            body = body.child(metrics);
            if let Some(saved) = &self.loaded
                && let Ok(cash) = save::cash(saved)
            {
                body = body.child(ui.island().p_4().mb_2().child(ui.label(
                    format!("Saved balance: ${}", crate::editor::display_amount(cash)),
                    TEXT,
                    FONT_BODY,
                )));
            }
        }
        if area == Area::Diagnostics {
            use save::analysis::diagnostics::Status;
            let checks = &state.analysis.checks;
            let mut summary = div().flex().flex_wrap().gap_2();
            for (status, label, variant) in [
                (Status::Passed, "Passed", noryx_ui::BadgeVariant::Success),
                (
                    Status::Warning,
                    "Attention",
                    noryx_ui::BadgeVariant::Warning,
                ),
                (
                    Status::Unavailable,
                    "Not checked / unavailable",
                    noryx_ui::BadgeVariant::Neutral,
                ),
            ] {
                summary = summary.child(
                    ui.badge(
                        format!(
                            "{label}: {}",
                            checks.iter().filter(|check| check.status == status).count()
                        ),
                        false,
                    )
                    .variant(variant),
                );
            }
            body=body.child(ui.island().p_4().mb_2().child(summary).child(ui.meta("Offline evidence from the original selected snapshot. Staged edits are not a new simulation. A zero without recorded measurements is unavailable, not healthy.").mt_2()));
            for check in checks {
                let (label, variant) = match check.status {
                    Status::Passed => ("PASSED", noryx_ui::BadgeVariant::Success),
                    Status::Warning => ("ATTENTION", noryx_ui::BadgeVariant::Warning),
                    Status::Unavailable => ("UNAVAILABLE", noryx_ui::BadgeVariant::Neutral),
                };
                for check in checks.iter().filter(|check| !check.records.is_empty()) {
                    let mut affected = ui.island().p_4().mb_2().child(
                        ui.label(
                            format!("{} · affected records", check.title),
                            TEXT,
                            FONT_BODY,
                        )
                        .font_weight(FontWeight::SEMIBOLD),
                    );
                    for id in &check.records {
                        if let Some((index, record)) = state
                            .analysis
                            .records
                            .iter()
                            .enumerate()
                            .find(|(_, record)| &record.id == id)
                        {
                            affected = affected.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .mt_2()
                                    .child(
                                        ui.meta(format!("{} ({})", record.title, record.id))
                                            .flex_1()
                                            .min_w_0(),
                                    )
                                    .child(
                                        ui.button(
                                            SharedString::from(format!(
                                                "diagnostic-{}-{id}",
                                                check.title
                                            )),
                                            "Details",
                                            false,
                                            true,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.editor.beta.detail = Some(index);
                                                this.editor.beta.part_detail = None;
                                                this.scroll_to_start(
                                                    scrollbars::Area::RecordFields,
                                                );
                                                this.scroll_to_start(
                                                    scrollbars::Area::RecordProperties,
                                                );
                                                cx.notify();
                                            }),
                                        ),
                                    ),
                            );
                        }
                    }
                    body = body.child(affected);
                }
                body = body.child(
                    ui.island()
                        .p_4()
                        .mb_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    ui.label(check.title.clone(), TEXT, FONT_BODY)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .flex_1(),
                                )
                                .child(ui.badge(label, false).variant(variant)),
                        )
                        .child(
                            ui.meta(format!(
                                "{} measurements / references inspected",
                                check.inspected
                            ))
                            .mt_1(),
                        )
                        .child(ui.meta(check.detail.clone()).mt_2()),
                );
            }
            body=body.child(ui.island().p_4().mb_2().child(ui.label("Saved findings and source evidence",TEXT,FONT_SECTION)).child(ui.meta("Detailed record-specific condition/power/reference/layout findings follow. Missing sections are explicitly listed; saved mod notices do not imply a dependency failure.").mt_2()));
        }
        if matches!(area, Area::Overview | Area::Diagnostics) {
            if state.analysis.findings.is_empty() {
                body=body.child(ui.island().p_4().child(ui.meta("The implemented checks found no findings. This does not certify complete health.")));
            }
            for finding in state.analysis.findings.iter().take(200) {
                body = body.child(
                    ui.island()
                        .p_4()
                        .mb_2()
                        .child(
                            ui.label(
                                finding.title.clone(),
                                if finding.warning { 0xF1C75B } else { TEXT },
                                FONT_BODY,
                            )
                            .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(ui.meta(finding.detail.clone()).mt_2()),
                );
            }
        } else if let Some(service) = service {
            let record = state
                .analysis
                .records
                .iter()
                .find(|record| record.id == service.record_id());
            let unlock = state
                .fields
                .iter()
                .any(|field| field.definition.id == format!("unlock:{}", service.tag()));
            if !unlock && let Some(record) = record {
                let enabled = record
                    .facts
                    .iter()
                    .find(|(key, _)| key == "Enabled in snapshot")
                    .map(|(_, value)| value.as_str());
                body = body.child(
                    ui.row(
                        "Service access",
                        match enabled {
                            Some("Yes") => "Enabled by this snapshot's scenario or settings.",
                            _ => "No supported unlock field is available in this snapshot.",
                        },
                        ui.switch("scenario-service-access", enabled == Some("Yes"), false),
                    )
                    .rounded(px(8.)),
                );
            }
            // Access/unlock and replica targets are ordinary independently locked settings.
            for id in [
                format!("unlock:{}", service.tag()),
                format!("replicas:{}", service.tag()),
            ] {
                if let Some(index) = state
                    .fields
                    .iter()
                    .position(|field| field.definition.id == id)
                {
                    body = body.child(self.beta_field(index, cx));
                }
            }
            for (index, field) in state.fields.iter().enumerate().filter(|(_, field)| {
                field.definition.area == Area::Services
                    && service.contains_field(&field.definition.id)
                    && !field.definition.id.starts_with("unlock:")
                    && !field.definition.id.starts_with("replicas:")
            }) {
                let _ = field;
                body = body.child(self.beta_field(index, cx));
            }
        }
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                ui.island()
                    .p_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(ui.label(title, TEXT, 22.).font_weight(FontWeight::SEMIBOLD))
                            .child(ui.badge("BETA", false)),
                    )
                    .child(ui.meta(description).mt_2()),
            )
            .when(
                matches!(area, Area::Hardware | Area::Network | Area::Customers),
                |this| {
                    this.child(
                        ui.island()
                            .p_2()
                            .child(ui.meta("Search name, ID, model or linked owner").mb_1())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(div().flex_1().min_w_0().child(state.query.clone()))
                                    .when(!state.query.read(cx).value().is_empty(), |row| {
                                        row.child(
                                            ui.button("clear-beta-search", "Clear", false, true)
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.editor
                                                        .beta
                                                        .query
                                                        .update(cx, |input, cx| {
                                                            input.set_value("", cx)
                                                        })
                                                })),
                                        )
                                    }),
                            ),
                    )
                },
            )
            .child(self.scroller(
                scrollbars::Area::Settings,
                div().id("beta-page-body").overflow_y_scroll().child(body),
                cx,
            ))
    }
}

#[cfg(windows)]
impl Manager {
    pub(super) fn release_beta_stage(
        &mut self,
        stage: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_editor(cx);
        let area = match stage {
            "20-beta-overview" => Area::Overview,
            "24-beta-hardware" => Area::Hardware,
            "25-beta-network" => Area::Network,
            "26-beta-customers" => Area::Customers,
            "27-beta-diagnostics" => Area::Diagnostics,
            _ => Area::Services,
        };
        self.editor.section = if area == Area::Services {
            editor_ui::Section::Service(editor_ui::Service::Databases)
        } else {
            editor_ui::Section::Beta(area)
        };
        self.additions.clear();
        self.removals.clear();
        self.plan = None;
        self.editor
            .beta
            .query
            .update(cx, |input, cx| input.set_value("", cx));
        if let Some(index) = self
            .editor
            .beta
            .fields
            .iter()
            .position(|field| field.definition.id == "service:db:auto_failover_enabled")
        {
            if stage == "22-beta-editing" {
                self.beta_action(index, Action::Edit, window, cx);
                self.beta_action(index, Action::Toggle, window, cx);
            }
            if stage == "23-beta-confirmed" {
                self.beta_action(index, Action::Save, window, cx);
            }
        }
        if matches!(area, Area::Hardware | Area::Network | Area::Customers)
            && let Some(record) = self
                .editor
                .beta
                .analysis
                .records
                .iter()
                .find(|record| record.area == area)
        {
            self.editor.beta.expanded.insert(record.id.clone());
        }
        self.scroll_to_start(scrollbars::Area::Settings);
    }
}

#[cfg(windows)]
impl Manager {
    pub(super) fn release_service_stage(
        &mut self,
        stage: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let service = match stage {
            "40-service-cdn" => editor_ui::Service::Cdn,
            "41-service-databases" => editor_ui::Service::Databases,
            "42-service-functions" => editor_ui::Service::Functions,
            "43-service-kubernetes" => editor_ui::Service::Kubernetes,
            "44-service-load-balancers" => editor_ui::Service::LoadBalancers,
            "45-service-object-storage" => editor_ui::Service::ObjectStorage,
            _ => editor_ui::Service::VirtualMachines,
        };
        self.sync_editor(cx);
        self.editor_navigate(editor_ui::Section::Service(service), window, cx);
        self.scroll_to_start(scrollbars::Area::SettingsNav);
        assert!(
            self.editor
                .beta
                .fields
                .iter()
                .any(|field| service.contains_field(&field.definition.id)),
            "Synthetic populated fixture must expose this service"
        );
    }
}
