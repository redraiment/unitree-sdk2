//! Periodic asynchronous work, replacing the upstream timerfd thread.

use std::{future::Future, time::Duration};
use tokio::{sync::oneshot, task::JoinHandle, time::MissedTickBehavior};

/// A recurrent task that starts immediately, skips missed ticks, and owns its
/// cancellation signal. Dropping the handle cancels the task.
pub struct RecurrentTask {
    stop: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<()>>,
}

impl RecurrentTask {
    pub fn spawn<F, Fut>(period: Duration, mut callback: F) -> Self
    where
        F: FnMut() -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let (stop, mut stopped) = oneshot::channel();
        let task = tokio::spawn(async move {
            if period.is_zero() {
                loop {
                    match stopped.try_recv() {
                        Ok(()) | Err(oneshot::error::TryRecvError::Closed) => break,
                        Err(oneshot::error::TryRecvError::Empty) => {}
                    }
                    callback().await;
                    // A synchronous-ready callback must not starve cancellation
                    // or other tasks on a single-thread runtime.
                    tokio::task::yield_now().await;
                }
            } else {
                let mut ticks = tokio::time::interval(period);
                ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
                loop {
                    tokio::select! {
                        biased;
                        _ = &mut stopped => break,
                        _ = ticks.tick() => callback().await,
                    }
                }
            }
        });
        Self {
            stop: Some(stop),
            task: Some(task),
        }
    }

    /// Finish the current callback and wait for termination.
    pub async fn stop(mut self) -> Result<(), tokio::task::JoinError> {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = self.task.take() {
            task.await?;
        }
        Ok(())
    }
}

impl Drop for RecurrentTask {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    #[tokio::test]
    async fn starts_immediately_and_stops_without_waiting_for_period() {
        let calls = Arc::new(AtomicUsize::new(0));
        let (ready, mut wait) = tokio::sync::mpsc::channel(1);
        let task = RecurrentTask::spawn(Duration::from_secs(60), {
            let calls = calls.clone();
            move || {
                calls.fetch_add(1, Ordering::Relaxed);
                let ready = ready.clone();
                async move {
                    let _ = ready.send(()).await;
                }
            }
        });
        wait.recv().await.unwrap();
        tokio::time::timeout(Duration::from_secs(1), task.stop())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }
    #[tokio::test]
    async fn zero_period_yields_to_runtime() {
        let calls = Arc::new(AtomicUsize::new(0));
        let task = RecurrentTask::spawn(Duration::ZERO, {
            let calls = calls.clone();
            move || {
                calls.fetch_add(1, Ordering::Relaxed);
                async {}
            }
        });
        tokio::task::yield_now().await;
        task.stop().await.unwrap();
        assert!(calls.load(Ordering::Relaxed) > 0);
    }
}
