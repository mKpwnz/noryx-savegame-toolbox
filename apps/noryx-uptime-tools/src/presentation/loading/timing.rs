//! Keep a short snapshot read visible without blocking the UI or extending a slow read.
use gpui::Task;
use std::time::Duration;

pub(in crate::presentation) const SNAPSHOT_MINIMUM_DISPLAY: Duration = Duration::from_millis(650);

pub(in crate::presentation) async fn present_snapshot<T>(
    work: Task<T>,
    minimum_display: Task<()>,
) -> T {
    // The timer is started beside the work, not after it. Errors use the same presentation.
    let result = work.await;
    minimum_display.await;
    result
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::{SNAPSHOT_MINIMUM_DISPLAY, present_snapshot};
    use gpui::{Task, TestAppContext};
    use std::{
        sync::{Arc, Mutex},
        time::Duration,
    };

    #[gpui::test]
    fn fast_success_and_failure_remain_visible_for_the_minimum(cx: &mut TestAppContext) {
        let executor = cx.executor();
        executor.allow_parking();
        for outcome in [Ok(7), Err("read failed")] {
            let minimum = executor.timer(SNAPSHOT_MINIMUM_DISPLAY);
            let observed = Arc::new(Mutex::new(None));
            let completion = observed.clone();
            executor
                .spawn(async move {
                    let result = present_snapshot(Task::ready(outcome), minimum).await;
                    *completion.lock().unwrap() = Some(result);
                })
                .detach();
            executor.run_until_parked();
            assert!(observed.lock().unwrap().is_none());
            executor.advance_clock(SNAPSHOT_MINIMUM_DISPLAY - Duration::from_millis(1));
            executor.run_until_parked();
            assert!(
                observed.lock().unwrap().is_none(),
                "Dialog closed before its deadline"
            );
            executor.advance_clock(Duration::from_millis(1));
            executor.run_until_parked();
            assert_eq!(*observed.lock().unwrap(), Some(outcome));
        }
    }

    #[gpui::test]
    fn slow_work_has_no_additional_presentation_delay(cx: &mut TestAppContext) {
        let executor = cx.executor();
        executor.allow_parking();
        let minimum = executor.timer(SNAPSHOT_MINIMUM_DISPLAY);
        let work_delay = executor.timer(Duration::from_secs(2));
        let work = executor.spawn(async move {
            work_delay.await;
            42
        });
        let observed = Arc::new(Mutex::new(None));
        let completion = observed.clone();
        executor
            .spawn(async move {
                let result = present_snapshot(work, minimum).await;
                *completion.lock().unwrap() = Some(result);
            })
            .detach();
        executor.run_until_parked();
        executor.advance_clock(SNAPSHOT_MINIMUM_DISPLAY);
        executor.run_until_parked();
        assert!(observed.lock().unwrap().is_none(), "Work is still running");
        executor.advance_clock(Duration::from_secs(2) - SNAPSHOT_MINIMUM_DISPLAY);
        executor.run_until_parked();
        assert_eq!(*observed.lock().unwrap(), Some(42));
    }
}
