//! Application data binding for the shared typed table and record dialog.
use super::*;
use crate::save::analysis::{Area, Record};
mod parts;
use noryx_ui::catalog::{
    data_table::{DataTable, RowAction},
    table_model as model,
};
pub(super) use parts::is_device;

const TYPES: &[&str] = &[
    "Server",
    "Switch",
    "Gateway",
    "EDD",
    "Rack",
    "Component",
    "Customer",
    "Workload",
    "Cable",
    "Link group",
    "Security appliance",
    "Patch panel",
    "Module",
    "Delivery",
    "Unknown",
];
pub(super) fn table_index(area: Area) -> Option<usize> {
    match area {
        Area::Hardware => Some(0),
        Area::Network => Some(1),
        Area::Customers => Some(2),
        _ => None,
    }
}
pub(super) fn tables(window: &mut Window, cx: &mut Context<Manager>) -> [Entity<DataTable>; 3] {
    std::array::from_fn(|index| {
        let columns = [
            ("name", "Name", model::Kind::Text),
            (
                "type",
                "Type",
                model::Kind::Choices(TYPES.iter().map(|name| (*name).into()).collect()),
            ),
            ("status", "Status", model::Kind::Text),
            ("summary", "Details", model::Kind::Text),
        ];
        let model = model::Model::new(
            columns
                .into_iter()
                .map(|(id, label, kind)| model::Column {
                    id: id.into(),
                    label: label.into(),
                    kind,
                })
                .collect(),
            Vec::new(),
        )
        .expect("Static inventory schema");
        let table = cx.new(|cx| {
            DataTable::new_with_columns(
                model,
                &[210., 120., 130., 420.],
                |_, value| value.display(),
                window,
                cx,
            )
            .row_actions(cx)
            .fill_column(3, cx)
        });
        cx.subscribe_in(&table, window, move |this, _, action: &RowAction, _, cx| {
            if this.is_busy() {
                return;
            }
            if let Some(id) = this.editor.beta.table_records[index].get(action.source_row)
                && let Some(record) = this
                    .editor
                    .beta
                    .analysis
                    .records
                    .iter()
                    .position(|record| &record.id == id)
            {
                this.editor.beta.detail = Some(record);
                this.editor.beta.part_detail = None;
                this.scroll_to_start(scrollbars::Area::RecordFields);
                this.scroll_to_start(scrollbars::Area::RecordProperties);
                cx.notify();
            }
        })
        .detach();
        table
    })
}
fn record_value(record: &Record, label: &str) -> Option<String> {
    record
        .facts
        .iter()
        .find(|(key, _)| key == label)
        .map(|(_, value)| value.clone())
}
fn display_fact(label: &str, value: &str) -> (String, String) {
    if matches!(label, "Egress (Gb/s)" | "Ingress (Gb/s)")
        && let Ok(value) = value.parse::<f64>()
        && value.is_finite()
    {
        let bps = value * 1_000_000_000.;
        let (divisor, unit) = [
            (1e12, "Tb/s"),
            (1e9, "Gb/s"),
            (1e6, "Mb/s"),
            (1e3, "kb/s"),
            (1., "b/s"),
        ]
        .into_iter()
        .find(|(scale, _)| bps.abs() >= *scale)
        .unwrap_or((1., "b/s"));
        return (
            label.trim_end_matches(" (Gb/s)").into(),
            format!("{:.2} {unit}", bps / divisor),
        );
    }
    (label.into(), value.into())
}
fn row(record: &Record) -> Vec<model::Value> {
    let status = ["status", "lifecycle", "health"]
        .iter()
        .find_map(|label| record_value(record, label))
        .or_else(|| {
            record
                .numbers
                .get("Condition (%)")
                .map(|value| format!("Condition {value}%"))
        })
        .or_else(|| {
            record.booleans.get("powered").map(|value| {
                if *value {
                    "Powered on".into()
                } else {
                    "Powered off".into()
                }
            })
        })
        .unwrap_or_else(|| "Not recorded".into());
    let summary = record
        .facts
        .iter()
        .filter(|(key, _)| !matches!(key.as_str(), "ID" | "Type" | "status" | "Linked entity"))
        .take(4)
        .map(|(key, value)| {
            let (key, value) = display_fact(key, value);
            format!("{key}: {value}")
        })
        .collect::<Vec<_>>()
        .join(" · ");
    vec![
        model::Value::Text(record.title.clone()),
        model::Value::Choice(
            record_value(record, "Type")
                .filter(|kind| TYPES.contains(&kind.as_str()))
                .unwrap_or_else(|| "Unknown".into()),
        ),
        model::Value::Text(status),
        model::Value::Text(summary),
    ]
}
impl beta_ui::State {
    pub(super) fn populate_tables(&mut self, cx: &mut Context<Manager>) {
        self.detail = None;
        self.part_detail = None;
        self.table_query.clear();
        for (index, area) in [Area::Hardware, Area::Network, Area::Customers]
            .into_iter()
            .enumerate()
        {
            let records: Vec<_> = self
                .analysis
                .records
                .iter()
                .filter(|record| {
                    if area == Area::Hardware {
                        is_device(record)
                    } else {
                        record.area == area
                    }
                })
                .take(10000)
                .collect();
            self.table_records[index] = records.iter().map(|record| record.id.clone()).collect();
            self.tables[index]
                .update(cx, |table, cx| {
                    table.replace_rows(records.into_iter().map(row).collect(), cx)?;
                    table.reset_view(cx);
                    Ok::<_, anyhow::Error>(())
                })
                .expect("Decoded bounded inventory table");
        }
    }
}
impl Manager {
    pub(super) fn sync_inventory_query(&mut self, cx: &mut Context<Self>) {
        let query = self.editor.beta.query.read(cx).value().to_string();
        if query == self.editor.beta.table_query {
            return;
        }
        self.editor.beta.table_query = query.clone();
        for table in &self.editor.beta.tables {
            table.update(cx, |table, cx| table.search(&query, cx));
        }
    }
    pub(super) fn inventory_table(&self, area: Area, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let index = table_index(area).expect("Inventory route");
        let linked: BTreeSet<_> = self
            .editor
            .beta
            .analysis
            .records
            .iter()
            .flat_map(|record| record.fields.iter().map(String::as_str))
            .collect();
        div().flex_1().min_h_0().flex().flex_col().gap_2()
            .children(self.editor.beta.fields.iter().enumerate().filter(|(_,field)|field.definition.area==area && !linked.contains(field.definition.id.as_str())).map(|(index,_)|self.beta_field(index,cx).mb_0()))
            .child(ui.island().p_2().child(self.editor.beta.query.clone()))
            .child(ui.island().p_4().flex_1().min_h_0().child(self.editor.beta.tables[index].clone()))
            .when(area == Area::Hardware, |body| body.child(self.unassigned_parts(cx)))
            .child(ui.meta("Saved snapshot data · Up to 10,000 decoded rows · Sort/filter by column · Details / edit or double-click a row"))
    }
    pub(super) fn record_dialog(
        &self,
        index: usize,
        viewport: Size<Pixels>,
        cx: &Context<Self>,
    ) -> Div {
        let ui = self.ui;
        let Some(parent) = self.editor.beta.analysis.records.get(index) else {
            return div();
        };
        let record = self
            .editor
            .beta
            .part_detail
            .and_then(|part| self.editor.beta.analysis.records.get(part))
            .filter(|part| parts::belongs_to(part, parent))
            .unwrap_or(parent);
        let mut fields = div()
            .id("record-fields")
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2()
            .debug_selector(|| "record-dialog-content".into())
            .child(
                ui.island()
                    .p_4()
                    .child(
                        ui.label(self.record_display_name(record, parent), TEXT, FONT_BODY)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .when(record.id != parent.id, |body| {
                        body.child(
                            ui.button_variant(
                                "back-to-device",
                                "Device settings",
                                noryx_ui::ButtonVariant::Secondary,
                                noryx_ui::ControlSize::XSmall,
                                true,
                            )
                            .mt_2()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.editor.beta.part_detail = None;
                                this.scroll_to_start(scrollbars::Area::RecordFields);
                                this.scroll_to_start(scrollbars::Area::RecordProperties);
                                cx.notify();
                            })),
                        )
                    }),
            );
        for id in &record.fields {
            if let Some(index) = self
                .editor
                .beta
                .fields
                .iter()
                .position(|field| &field.definition.id == id)
            {
                fields = fields.child(self.beta_field(index, cx).mb_0());
            }
        }
        if record.fields.is_empty() {
            fields =
                fields.child(ui.island().p_4().child(
                    ui.meta("No supported editable fields. Unknown values remain read only."),
                ));
        }
        let mut details = div()
            .id("record-properties")
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                ui.label("Saved properties", TEXT, FONT_BODY)
                    .font_weight(FontWeight::SEMIBOLD),
            );
        for (position, (label, value)) in record.facts.iter().enumerate() {
            let (label, value) = display_fact(label, value);
            details = details.child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .child(ui.meta(label).w(relative(0.42)).flex_none())
                    .child(
                        if let Some(&checked) = record.booleans.get(&record.facts[position].0) {
                            ui.switch(("record-fact", position), checked, false)
                                .into_any_element()
                        } else {
                            ui.label(value, TEXT, FONT_META)
                                .flex_1()
                                .min_w_0()
                                .into_any_element()
                        },
                    ),
            );
        }
        div().track_focus(&self.editor.beta.detail_focus)
            .h(px((viewport.height / px(1.)-180.).clamp(160.,680.)))
            .flex().flex_col().gap_2()
            .child(ui.meta("Edit individual fields, then use the central Review / Save bar to create a new snapshot."))
            .when(is_device(parent),|body| body.child(ui.island().p_4().child(self.device_parts(index,cx))))
            .child(div().flex().flex_1().min_h_0().gap_2()
                .child(div().flex().flex_1().min_w_0().child(self.scroller(scrollbars::Area::RecordFields,fields,cx)))
                .child(ui.island().p_4().flex().flex_1().min_w_0().child(self.scroller(scrollbars::Area::RecordProperties,details,cx))))
    }
}

#[cfg(all(test, target_os = "linux"))]
mod regression {
    use crate::save::analysis::Area;
    use crate::{
        presentation::{Manager, beta_ui, editor_ui, theme},
        save,
    };
    use gpui::{AppContext, IntoElement, px};
    use gpui::{Modifiers, TestAppContext, WindowAppearance, point, size};
    #[gpui::test]
    fn actual_row_action_opens_shared_dialog_and_confirmed_record_edit_joins_global_review(
        cx: &mut TestAppContext,
    ) {
        let executor = cx.executor();
        executor.allow_parking();
        let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
        let target = slot.clone();
        let (root, cx) = cx.add_window_view(|window, cx| {
            let manager = cx.new(|cx| {
                Manager::with_preferences(
                    window,
                    cx,
                    WindowAppearance::Dark,
                    theme::Preferences::default(),
                )
            });
            *target.borrow_mut() = Some(manager.clone());
            noryx_ui::catalog::Root::new(manager, window, cx)
        });
        let manager = slot.borrow_mut().take().unwrap();
        manager.update(cx, |this, cx| {
            this.selected_save = Some("synthetic.save".into());
            this.loaded = Some(save::decode(save::analysis::tests::fixture()).unwrap());
            this.sync_editor(cx);
            this.editor.section = editor_ui::Section::Beta(Area::Hardware);
        });
        for _ in 0..6 {
            cx.draw(point(px(0.), px(0.)), size(px(1600.), px(900.)), |_, _| {
                root.clone().into_any_element()
            });
            executor.run_until_parked();
        }
        let action = cx
            .debug_bounds("table-row-action-0")
            .expect("Actual shared table action");
        assert_eq!(action.size.height, px(24.));
        assert!(manager.read_with(cx, |this, _| {
            !this.editor.beta.table_records[0]
                .iter()
                .any(|id| id.starts_with("components:"))
        }));
        cx.simulate_click(action.center(), Modifiers::default());
        for _ in 0..6 {
            cx.draw(point(px(0.), px(0.)), size(px(1600.), px(900.)), |_, _| {
                root.clone().into_any_element()
            });
            executor.run_until_parked();
        }
        let (record, index, original) = manager.read_with(cx, |this, _| {
            let record = this.editor.beta.detail.expect("Selected record");
            let id = &this.editor.beta.analysis.records[record].fields[0];
            let index = this
                .editor
                .beta
                .fields
                .iter()
                .position(|field| &field.definition.id == id)
                .unwrap();
            (record, index, this.loaded.as_ref().unwrap().raw.clone())
        });
        assert!(cx.debug_bounds("record-dialog-content").is_some());
        assert!(!manager.read_with(cx, |this, _| this.editor.beta.fields[index].editing));
        cx.update(|window, cx| {
            manager.update(cx, |this, cx| {
                this.beta_action(index, beta_ui::Action::Edit, window, cx)
            })
        });
        manager.update(cx, |this, cx| {
            let input = this.editor.beta.fields[index]
                .input
                .as_ref()
                .expect("Editable record name");
            input.update(cx, |input, cx| {
                input.set_value("Renamed synthetic server", cx)
            });
        });
        cx.update(|window, cx| {
            manager.update(cx, |this, cx| {
                this.beta_action(index, beta_ui::Action::Save, window, cx)
            })
        });
        manager.read_with(cx, |this, _| {
            assert_eq!(this.editor.beta.detail, Some(record));
            assert_eq!(this.editor.beta.edits().len(), 1);
            assert_eq!(this.loaded.as_ref().unwrap().raw, original);
            assert!(this.plan.is_none());
        });
        for _ in 0..2 {
            cx.draw(point(px(0.), px(0.)), size(px(1600.), px(900.)), |_, _| {
                root.clone().into_any_element()
            });
            executor.run_until_parked();
        }
        let part = manager.read_with(cx, |this, _| {
            this.editor
                .beta
                .analysis
                .records
                .iter()
                .position(|record| record.id == "components:1")
                .unwrap()
        });
        let badge = cx
            .debug_bounds(format!("device-part-{part}").leak())
            .expect("Owned PSU badge");
        cx.simulate_click(badge.center(), Modifiers::default());
        executor.run_until_parked();
        assert_eq!(
            manager.read_with(cx, |this, _| this.editor.beta.part_detail),
            Some(part)
        );
        let condition = manager.read_with(cx, |this, _| {
            this.editor
                .beta
                .fields
                .iter()
                .position(|field| field.definition.id == "components:1:health_pct")
                .unwrap()
        });
        cx.update(|window, cx| {
            manager.update(cx, |this, cx| {
                this.beta_action(condition, beta_ui::Action::Edit, window, cx)
            })
        });
        cx.update(|window, cx| {
            manager.update(cx, |this, cx| {
                this.editor.beta.fields[condition]
                    .number
                    .as_ref()
                    .unwrap()
                    .update(cx, |input, cx| input.set_value("55", window, cx))
            })
        });
        cx.update(|window, cx| {
            manager.update(cx, |this, cx| {
                this.beta_action(condition, beta_ui::Action::Save, window, cx)
            })
        });
        manager.read_with(cx, |this, _| {
            assert_eq!(this.editor.beta.detail, Some(record));
            assert_eq!(this.editor.beta.edits().len(), 2);
            assert_eq!(this.loaded.as_ref().unwrap().raw, original);
        });
        for _ in 0..2 {
            cx.draw(point(px(0.), px(0.)), size(px(1600.), px(900.)), |_, _| {
                root.clone().into_any_element()
            });
            executor.run_until_parked();
        }
        cx.simulate_keystrokes("escape");
        executor.run_until_parked();
        assert!(manager.read_with(cx, |this, _| this.editor.beta.detail.is_none()));
    }
}

#[cfg(test)]
mod display_tests {
    use super::display_fact;
    #[test]
    fn traffic_units_are_display_only_with_two_decimals() {
        assert_eq!(
            display_fact("Egress (Gb/s)", "0.000510308983246436"),
            ("Egress".into(), "510.31 kb/s".into())
        );
        assert_eq!(
            display_fact("Ingress (Gb/s)", "0.03"),
            ("Ingress".into(), "30.00 Mb/s".into())
        );
        assert_eq!(
            display_fact("Egress (Gb/s)", "1.123456"),
            ("Egress".into(), "1.12 Gb/s".into())
        );
        assert_eq!(
            display_fact("Egress (Gb/s)", "NaN"),
            ("Egress (Gb/s)".into(), "NaN".into())
        );
        assert_eq!(display_fact("ID", "1234"), ("ID".into(), "1234".into()));
    }
}
