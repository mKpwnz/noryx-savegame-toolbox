use super::{Manager, layout::LibraryPage, theme::Preferences};
use gpui::{AppContext, TestAppContext, WindowAppearance};
use std::path::PathBuf;
#[gpui::test]
fn back_clears_active_savegame_snapshot_and_pending_mod_changes(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        Manager::with_preferences(window, cx, WindowAppearance::Dark, Preferences::default())
    });
    view.update(cx, |this, cx| {
        this.selected_run = Some("synthetic-run".into());
        this.selected_save = Some(PathBuf::from("synthetic-test.save"));
        this.library_page = LibraryPage::Snapshots;
        this.additions.insert("example.hardware".into());
        this.removals.insert("example.unused".into());
        this.leave_savegame(cx);
        assert!(this.selected_run.is_none() && this.selected_save.is_none());
        assert!(this.loaded.is_none() && this.plan.is_none());
        assert!(this.additions.is_empty() && this.removals.is_empty() && this.installed.is_empty());
        assert_eq!(this.library_page, LibraryPage::Savegames);
    });
}

#[gpui::test]
fn actual_savegame_and_snapshot_lists_preserve_metadata_width_with_overflow(
    cx: &mut TestAppContext,
) {
    use crate::discovery::SaveEntry;
    use gpui::{IntoElement, point, px, size};
    cx.update(noryx_ui::text::TextAudit::enable);
    for (count, snapshots, known_status) in [
        (1, false, true),
        (16, false, true),
        (1, true, true),
        (16, true, true),
        (16, true, false),
    ] {
        let (view, cx) = cx.add_window_view(|window, cx| {
            Manager::with_preferences(window, cx, WindowAppearance::Dark, Preferences::default())
        });
        view.update(cx, |this, _| {
            this.page = super::Page::ModManager;
            this.discovery.saves = (0..count)
                .map(|index| SaveEntry {
                    path: format!("synthetic-{index}.save").into(),
                    label: "Synthetic snapshot".into(),
                    modified_secs: 0,
                    name: "NORYX Game Hosting - Final Test - Long Snapshot Name".into(),
                    thread_id: if snapshots {
                        "synthetic-run".into()
                    } else {
                        format!("synthetic-run-{index}")
                    },
                    thread_name: "NORYX Game Hosting - Final Test".into(),
                    scenario: "NORYX Game Hosting - From Co-op to Campus (Beta)".into(),
                    site: "Data Center".into(),
                    cash: Some(if known_status {
                        127823.
                    } else {
                        1_000_000_000.
                    }),
                    day: Some(15),
                    modded: known_status.then_some(true),
                    customer_count: Some(12),
                })
                .collect();
            if snapshots {
                this.selected_run = Some("synthetic-run".into());
                this.library_page = LibraryPage::Snapshots;
            }
        });
        // Multiple frames include the first-layout scrollbar gutter update.
        for _ in 0..3 {
            cx.draw(point(px(0.), px(0.)), size(px(1440.), px(900.)), |_, _| {
                view.clone().into_any_element()
            });
        }
        if count > 1 {
            for round in 0..2 {
                if round == 1 {
                    cx.update(|window, cx| {
                        view.update(cx, |this, cx| {
                            this.navigate(super::Page::Settings, window, cx);
                            this.navigate(super::Page::ModManager, window, cx);
                            this.previous_page = None;
                            this.page_started = None;
                        })
                    });
                }
                for _ in 0..3 {
                    cx.draw(point(px(0.), px(0.)), size(px(1440.), px(900.)), |_, _| {
                        view.clone().into_any_element()
                    });
                }
                let before = cx.debug_bounds("noryx-entry-card").unwrap().top();
                cx.simulate_mouse_move(point(px(140.), px(460.)), None, gpui::Modifiers::default());
                cx.simulate_event(gpui::ScrollWheelEvent {
                    position: point(px(140.), px(460.)),
                    delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-90.))),
                    ..Default::default()
                });
                for _ in 0..3 {
                    cx.draw(point(px(0.), px(0.)), size(px(1440.), px(900.)), |_, _| {
                        view.clone().into_any_element()
                    });
                }
                let after = cx.debug_bounds("noryx-entry-card").unwrap().top();
                assert!(
                    after < before,
                    "Library must scroll after navigation: snapshots={snapshots}, round={round}, before={before:?}, after={after:?}"
                );
            }
        }
        let text_records = cx.update(|_, cx| noryx_ui::text::TextAudit::take(cx));
        let metadata_text = text_records
            .iter()
            .find(|record| record.text.starts_with("Data Center"))
            .expect("Actual metadata glyph layout");
        assert!(
            metadata_text.width >= 64.
                && metadata_text.height < 120.
                && metadata_text.wrapped.lines().count() <= 4,
            "Actual text collapsed despite wrapper width: {} x {} / {}",
            metadata_text.width,
            metadata_text.height,
            metadata_text.wrapped
        );
        let title = cx
            .debug_bounds("noryx-entry-title")
            .expect("Last title layout");
        let subtitle = cx
            .debug_bounds("noryx-entry-subtitle")
            .expect("Last metadata layout");
        let card = cx
            .debug_bounds("noryx-entry-card")
            .expect("Compact card bounds");
        let cash = cx
            .debug_bounds("noryx-entry-balance")
            .expect("Money layout");
        assert!(
            // Snapshots include the additional date/customer line. A long title and
            // unknown-status badge may wrap, but every fact must remain readable.
            card.size.height <= px(if snapshots { 184. } else { 160. }),
            "Compact list entry too tall: {card:?}"
        );
        assert!(
            cash.right() <= subtitle.right() + px(1.),
            "Balance overflows title area"
        );
        let badge = cx
            .debug_bounds("noryx-entry-badge")
            .expect("Status badge layout");
        assert!(
            badge.right() <= subtitle.right() + px(1.),
            "Status badge overflow: {badge:?} / {subtitle:?}"
        );
        assert!(
            subtitle.size.width >= px(240.),
            "Narrow metadata count={count} snapshots={snapshots}: {subtitle:?}"
        );
        assert!(
            title.size.width >= px(if snapshots { 180. } else { 268. })
                && title.size.height < px(160.),
            "Unreadable title count={count} snapshots={snapshots}: {title:?}"
        );
        if snapshots {
            let metadata = cx
                .debug_bounds("noryx-entry-metadata")
                .expect("Date/customer row");
            assert!(metadata.top() >= title.bottom() && metadata.bottom() <= subtitle.top());
            assert!(
                text_records
                    .iter()
                    .any(|record| record.text.contains("12 customers"))
            );
        }
        assert!(
            subtitle.top() >= title.bottom() && subtitle.size.height < px(100.),
            "Overlapping or vertical metadata count={count} snapshots={snapshots}: {subtitle:?}"
        );
    }
}

#[gpui::test]
fn snapshot_read_waits_on_failure_and_cannot_finish_a_newer_activity(cx: &mut TestAppContext) {
    use super::loading::{MINIMUM_DISPLAY, Operation};
    let executor = cx.executor();
    executor.allow_parking();
    for superseded in [false, true] {
        let (view, cx) = cx.add_window_view(|window, cx| {
            Manager::with_preferences(window, cx, WindowAppearance::Dark, Preferences::default())
        });
        view.update(cx, |this, cx| {
            let nonexistent = std::env::temp_dir().join(format!("{}.save", uuid::Uuid::new_v4()));
            this.select(nonexistent, cx);
            assert!(matches!(this.operation, Some(Operation::Read)));
            assert!(this.selected_save.is_none() && this.loaded.is_none());
        });
        executor.run_until_parked();
        view.update(cx, |this, cx| {
            assert!(matches!(this.operation, Some(Operation::Read)));
            assert!(!this.error, "Failure must not briefly flash the dialog");
            if superseded {
                drop(this.begin_activity(Operation::Discover, cx));
                this.status = "Newer activity".into();
            }
        });
        executor.advance_clock(MINIMUM_DISPLAY);
        executor.run_until_parked();
        view.update(cx, |this, _| {
            this.page = super::Page::ModManager;
            assert!(this.loaded.is_none() && this.selected_save.is_none());
            if superseded {
                assert!(matches!(this.operation, Some(Operation::Discover)));
                assert_eq!(this.status, "Newer activity");
                assert!(!this.error);
            } else {
                assert!(this.operation.is_none());
                assert!(
                    this.error,
                    "Failed reads must close and show the actual error"
                );
            }
        });
    }
}

#[gpui::test]
fn portable_folder_dialog_renders_navigates_and_cancels_without_portal(cx: &mut TestAppContext) {
    use gpui::{IntoElement, point, px, size};
    cx.update(|cx| {
        cx.bind_keys([gpui::KeyBinding::new(
            "escape",
            super::CancelFolder,
            Some("FolderPicker"),
        )])
    });
    let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(root.join("child directory")).unwrap();
    let executor = cx.executor();
    executor.allow_parking();
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let target = slot.clone();
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| {
            Manager::with_preferences(window, cx, WindowAppearance::Dark, Preferences::default())
        });
        *target.borrow_mut() = Some(view.clone());
        noryx_ui::catalog::Root::new(view, window, cx)
    });
    let view = slot.borrow_mut().take().unwrap();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.discovery.mods = vec![root.clone()];
            this.open_folder_picker(false, window, cx);
            assert!(this.is_busy());
        });
    });
    executor.run_until_parked();
    view.update(cx, |this, _| {
        this.page = super::Page::ModManager;
        let picker = this.folder_picker.as_ref().unwrap();
        assert!(!picker.busy && picker.error.is_none());
        assert_eq!(picker.folders.len(), 1);
    });
    cx.draw(point(px(0.), px(0.)), size(px(1440.), px(900.)), |_, _| {
        view.clone().into_any_element()
    });
    assert!(cx.debug_bounds("noryx-folder-dialog").is_some());
    cx.simulate_keystrokes("escape");
    view.update(cx, |this, _| {
        this.page = super::Page::ModManager;
        assert!(this.folder_picker.is_none());
        assert!(!this.is_busy());
        assert_eq!(this.discovery.mods, vec![root.clone()]);
    });
    std::fs::remove_dir_all(root).unwrap();
}

#[gpui::test]
fn legacy_read_offers_conversion_without_entering_editor_and_back_clears_it(
    cx: &mut TestAppContext,
) {
    use super::loading::MINIMUM_DISPLAY;
    use gpui::{IntoElement, point, px, size};
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-fixtures")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let file = root.join("old.save");
    std::fs::write(&file, b"CSIM:\xc0").unwrap();
    let executor = cx.executor();
    executor.allow_parking();
    let (view, cx) = cx.add_window_view(|window, cx| {
        Manager::with_preferences(window, cx, WindowAppearance::Dark, Preferences::default())
    });
    view.update(cx, |this, cx| {
        this.discovery.game = Some(root.clone());
        this.select(file.clone(), cx);
    });
    executor.run_until_parked();
    executor.advance_clock(MINIMUM_DISPLAY);
    executor.run_until_parked();
    view.update(cx, |this, _| {
        assert!(this.error && this.operation.is_none());
        assert!(
            this.loaded.is_none() && this.selected_save.is_none() && this.pending_save.is_none()
        );
        assert_eq!(this.legacy_source, Some(file.clone()));
    });
    cx.draw(point(px(0.), px(0.)), size(px(1600.), px(900.)), |_, _| {
        view.clone().into_any_element()
    });
    view.update(cx, |this, cx| {
        this.leave_savegame(cx);
        assert!(this.legacy_source.is_none() && !this.error);
    });
    std::fs::remove_dir_all(root).unwrap();
}

#[gpui::test]
fn successful_read_selects_only_after_completion_and_defaults_to_general(cx: &mut TestAppContext) {
    use super::{editor_ui, loading::MINIMUM_DISPLAY};
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-fixtures")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let file = root.join("synthetic.save");
    std::fs::write(&file, crate::editor::tests::fixture(b"CSIMD")).unwrap();
    let executor = cx.executor();
    executor.allow_parking();
    let (view, cx) = cx.add_window_view(|window, cx| {
        Manager::with_preferences(window, cx, WindowAppearance::Dark, Preferences::default())
    });
    view.update(cx, |this, cx| {
        this.preferences.avatars = false;
        this.editor.section = editor_ui::Section::Mods;
        this.select(file.clone(), cx);
        assert!(this.selected_save.is_none() && this.loaded.is_none());
        assert_eq!(this.pending_save, Some(file.clone()));
    });
    executor.run_until_parked();
    assert!(view.read_with(cx, |this, _| this.selected_save.is_none()));
    executor.advance_clock(MINIMUM_DISPLAY);
    executor.run_until_parked();
    view.update(cx, |this, cx| {
        assert!(!this.error, "{}", this.status);
        assert!(this.operation.is_none() && this.pending_save.is_none());
        assert_eq!(this.selected_save, Some(file.clone()));
        assert!(this.loaded.is_some() && this.editor.section == editor_ui::Section::General);
        this.sync_editor(cx);
    });
    std::fs::remove_dir_all(root).unwrap();
}
