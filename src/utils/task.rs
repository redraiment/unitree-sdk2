//! 周期性异步任务，替代上游基于 timerfd 的线程。

use std::{future::Future, time::Duration};
use tokio::{sync::oneshot, task::JoinHandle, time::MissedTickBehavior};

/// 立即启动、跳过错过的时刻并持有自身取消信号的周期任务。
/// 丢弃句柄会取消任务。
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
                    // 立即就绪的回调不得让单线程运行时中的取消操作或其他任务饥饿。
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

    /// 完成当前回调，并等待任务终止。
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
