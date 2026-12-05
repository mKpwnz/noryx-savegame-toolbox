//! Opt-in app-owned Icons audit; no desktop input, activation or capture access.
use super::super::{FONT_HEADING, Lab, Section};
use gpui::{AnyWindowHandle, App, AppContext, ScrollStrategy, Timer, WindowHandle};
use noryx_ui::{catalog::controls::WindowExt, text::TextAudit};

pub(crate) fn schedule(
    handle: WindowHandle<noryx_ui::catalog::Root>,
    folder: std::path::PathBuf,
    cx: &mut App,
) {
    TextAudit::enable(cx);
    cx.spawn(async move |cx| {
        let result: anyhow::Result<()> = async {
            handle.update(cx, |_, window, _| {
                noryx_ui::capture::show_without_activation(window)
            })??;
            for (index, (mode, category, query, action)) in [
                (2, None, "", 0),
                (1, None, "", 0),
                (2, Some("arrows"), "", 1),
                (1, Some("home"), "home", 0),
                (2, None, "no-such-icon-xyz", 0),
                (1, Some("uncategorized"), "", 0),
                (2, None, "", 2),
                (1, None, "", 2),
            ]
            .into_iter()
            .enumerate()
            {
                AnyWindowHandle::from(handle).update(cx, |root, window, cx| {
                    let lab = root
                        .downcast::<noryx_ui::catalog::Root>()
                        .expect("Root")
                        .read(cx)
                        .view()
                        .clone()
                        .downcast::<Lab>()
                        .expect("Lab");
                    window.close_all_dialogs(cx);
                    let browser = lab.update(cx, |lab, cx| {
                        lab.appearance = mode;
                        lab.show_section(Section::Icons, cx);
                        lab.icons.clone()
                    });
                    browser.update(cx, |browser, cx| {
                        browser.category = category;
                        browser
                            .query
                            .update(cx, |input, cx| input.set_value(query, cx));
                        browser.refresh(cx);
                        if action == 1 {
                            let row = browser
                                .results
                                .len()
                                .div_ceil(browser.columns)
                                .saturating_sub(1);
                            browser
                                .grid
                                .scroll_to_item_strict(row, ScrollStrategy::Bottom);
                        }
                        if action == 2 {
                            browser.open_details(super::IconName::Home01, window, cx);
                        }
                        cx.notify();
                    });
                    TextAudit::clear(cx);
                })?;
                Timer::after(std::time::Duration::from_millis(800)).await;
                let (records, hwnd, rendered) = handle.update(cx, |root, window, cx| {
                    let lab = root.view().clone().downcast::<Lab>().expect("Lab");
                    let rendered = lab.read(cx).icons.read(cx).rendered_cards;
                    Ok::<_, anyhow::Error>((
                        TextAudit::take(cx),
                        noryx_ui::capture::own_window(window)?,
                        rendered,
                    ))
                })??;
                anyhow::ensure!(
                    records
                        .iter()
                        .any(|r| r.text == "Icons" && r.font_size >= FONT_HEADING),
                    "Icons heading missing"
                );
                anyhow::ensure!(rendered < 256, "The virtual grid rendered too many cards");
                if action == 2 {
                    anyhow::ensure!(
                        records.iter().any(|r| r.text.contains("Icon::new")),
                        "Icon details modal missing"
                    );
                }
                let output = folder.join(format!(
                    "icons-{index}-{}",
                    if mode == 2 { "dark" } else { "light" }
                ));
                std::fs::create_dir(&output)?;
                std::fs::write(
                    output.join("text-layout.json"),
                    serde_json::to_vec_pretty(&records)?,
                )?;
                std::fs::write(output.join("rendered-cards.txt"), rendered.to_string())?;
                cx.background_spawn(async move { noryx_ui::capture::capture(hwnd, &output) })
                    .await?;
            }
            Ok(())
        }
        .await;
        let message = result
            .map(|_| "ok".to_owned())
            .unwrap_or_else(|error| format!("{error:#}"));
        let _ = std::fs::write(folder.join("result.txt"), message);
        let _ = cx.update(|cx| cx.quit());
    })
    .detach();
}
