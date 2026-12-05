//! Keep short snapshot/options reads visible without blocking the UI or extending slow work.
use std::future::Future;
use std::time::Duration;

pub(in crate::presentation) const MINIMUM_DISPLAY: Duration = Duration::from_millis(650);

pub(in crate::presentation) async fn present_activity<T>(
    work: impl Future<Output = T>,
    minimum_display: impl Future<Output = ()>,
) -> T {
    // The timer is started beside the work, not after it. Errors use the same presentation.
    let result = work.await;
    minimum_display.await;
    result
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::{MINIMUM_DISPLAY, present_activity};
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
            let minimum = executor.timer(MINIMUM_DISPLAY);
            let observed = Arc::new(Mutex::new(None));
            let completion = observed.clone();
            executor
                .spawn(async move {
                    let result = present_activity(Task::ready(outcome), minimum).await;
                    *completion.lock().unwrap() = Some(result);
                })
                .detach();
            executor.run_until_parked();
            assert!(observed.lock().unwrap().is_none());
            executor.advance_clock(MINIMUM_DISPLAY - Duration::from_millis(1));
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
        let minimum = executor.timer(MINIMUM_DISPLAY);
        let work_delay = executor.timer(Duration::from_secs(2));
        let work = executor.spawn(async move {
            work_delay.await;
            42
        });
        let observed = Arc::new(Mutex::new(None));
        let completion = observed.clone();
        executor
            .spawn(async move {
                let result = present_activity(work, minimum).await;
                *completion.lock().unwrap() = Some(result);
            })
            .detach();
        executor.run_until_parked();
        executor.advance_clock(MINIMUM_DISPLAY);
        executor.run_until_parked();
        assert!(observed.lock().unwrap().is_none(), "Work is still running");
        executor.advance_clock(Duration::from_secs(2) - MINIMUM_DISPLAY);
        executor.run_until_parked();
        assert_eq!(*observed.lock().unwrap(), Some(42));
    }
}

#[cfg(test)]
mod portable_tests {
    use super::*;
    use std::{
        cell::Cell,
        future::{poll_fn, ready},
        pin::pin,
        task::{Context, Poll, Waker},
    };
    #[test]
    fn fast_activity_success_and_error_wait_for_the_shared_deadline() {
        assert_eq!(MINIMUM_DISPLAY, Duration::from_millis(650));
        for outcome in [Ok(7), Err("options unavailable")] {
            let elapsed = Cell::new(false);
            let deadline = poll_fn(|_| {
                if elapsed.get() {
                    Poll::Ready(())
                } else {
                    Poll::Pending
                }
            });
            let mut shown = pin!(present_activity(ready(outcome), deadline));
            let mut cx = Context::from_waker(Waker::noop());
            assert!(shown.as_mut().poll(&mut cx).is_pending());
            elapsed.set(true);
            assert_eq!(shown.as_mut().poll(&mut cx), Poll::Ready(outcome));
        }
    }
    #[test]
    fn activity_finishes_immediately_when_slow_work_finishes_after_the_deadline() {
        let completed = Cell::new(false);
        let work = poll_fn(|_| {
            if completed.get() {
                Poll::Ready(42)
            } else {
                Poll::Pending
            }
        });
        let mut shown = pin!(present_activity(work, ready(())));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(shown.as_mut().poll(&mut cx).is_pending());
        completed.set(true);
        assert_eq!(shown.as_mut().poll(&mut cx), Poll::Ready(42));
    }
}
