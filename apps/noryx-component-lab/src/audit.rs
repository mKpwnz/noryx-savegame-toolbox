//! Explicit own-window audit of synthetic component states; no desktop or global input access.
use super::*;
use noryx_ui::text::TextAudit;
pub(super) fn schedule(handle: WindowHandle<Lab>, folder: std::path::PathBuf, cx: &mut App) {
    TextAudit::enable(cx);
    cx.spawn(async move |cx| {
        let result: anyhow::Result<()> = async {
            handle.update(cx, |_, window, _| {
                noryx_ui::capture::show_without_activation(window)?;
                window.refresh();
                Ok::<_, anyhow::Error>(())
            })??;
            for (index, section) in Section::ALL
                .into_iter()
                .chain([Section::Settings])
                .enumerate()
            {
                handle.update(cx, |this, _, cx| {
                    TextAudit::clear(cx);
                    this.section = section;
                    this.open = None;
                    this.scroll.scroll_to_start();
                    cx.notify();
                })?;
                Timer::after(std::time::Duration::from_millis(450)).await;
                let (records, hwnd) = handle.update(cx, |_, window, cx| {
                    Ok::<_, anyhow::Error>((
                        TextAudit::take(cx),
                        noryx_ui::capture::own_window(window)?,
                    ))
                })??;
                anyhow::ensure!(
                    records.iter().any(|record| record.text == section.data().0
                        && record.font_size >= FONT_HEADING),
                    "Component page heading was not rendered"
                );
                let output = folder.join(format!("{index:02}"));
                std::fs::create_dir(&output)?;
                std::fs::write(
                    output.join("text-layout.json"),
                    serde_json::to_vec_pretty(&records)?,
                )?;
                let top_output = output.clone();
                cx.background_spawn(async move { noryx_ui::capture::capture(hwnd, &top_output) })
                    .await?;
                let overflowing = handle.update(cx, |this, _, cx| {
                    let overflowing = this.scroll.has_vertical_overflow();
                    if overflowing {
                        this.scroll.scroll_to_end();
                        cx.notify();
                    }
                    overflowing
                })?;
                if overflowing {
                    Timer::after(std::time::Duration::from_millis(300)).await;
                    let bottom = output.join("bottom");
                    std::fs::create_dir(&bottom)?;
                    cx.background_spawn(async move { noryx_ui::capture::capture(hwnd, &bottom) })
                        .await?;
                }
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
