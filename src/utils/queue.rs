//! Bounded FIFO with the upstream SDK's optional oldest-message eviction.

use std::{
    collections::VecDeque,
    sync::{Arc, Weak},
    time::Duration,
};
use tokio::sync::{Mutex, Notify};

/// A bounded asynchronous queue. A zero capacity selects the C++ default
/// (`INT_MAX`); storage is allocated only as messages arrive.
#[derive(Debug)]
pub struct BoundedQueue<T> {
    capacity: usize,
    queue: Mutex<QueueState<T>>,
    available: Notify,
}

#[derive(Debug)]
struct QueueState<T> {
    values: VecDeque<T>,
    waiters: VecDeque<Weak<Notify>>,
}

impl<T> BoundedQueue<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: if capacity == 0 {
                i32::MAX as usize
            } else {
                capacity
            },
            queue: Mutex::new(QueueState {
                values: VecDeque::new(),
                waiters: VecDeque::new(),
            }),
            available: Notify::new(),
        }
    }

    /// Returns `true` only when insertion succeeds without evicting an item.
    /// If full and `replace` is false, the new item is discarded.
    pub async fn put(&self, value: T, replace: bool, front: bool) -> bool {
        let mut queue = self.queue.lock().await;
        let unmodified = queue.values.len() < self.capacity;
        if !unmodified {
            if !replace {
                return false;
            }
            queue.values.pop_front();
        }
        if front {
            queue.values.push_front(value);
        } else {
            queue.values.push_back(value);
        }
        drop(queue);
        self.available.notify_one();
        unmodified
    }

    /// Wait for an item, returning `None` on timeout or interruption.
    /// Unlike upstream's condition variable, spurious wakeups do not lose data.
    pub async fn get(&self, timeout: Option<Duration>) -> Option<T> {
        let get = async {
            let interrupt = Arc::new(Notify::new());
            let interrupted = interrupt.notified();
            tokio::pin!(interrupted);
            interrupted.as_mut().enable();
            let mut registered = false;
            loop {
                let notified = self.available.notified();
                tokio::pin!(notified);
                // Register before examining the queue to avoid lost wakeups
                // when several consumers race for the same item.
                notified.as_mut().enable();
                let mut queue = self.queue.lock().await;
                if let Some(value) = queue.values.pop_front() {
                    return Some(value);
                }
                if !registered {
                    queue.waiters.retain(|waiter| waiter.strong_count() != 0);
                    queue.waiters.push_back(Arc::downgrade(&interrupt));
                    registered = true;
                }
                drop(queue);
                tokio::select! {
                    biased;
                    _ = &mut notified => {},
                    _ = &mut interrupted => return self.queue.lock().await.values.pop_front(),
                }
            }
        };
        match timeout {
            Some(duration) => tokio::time::timeout(duration, get).await.ok().flatten(),
            None => get.await,
        }
    }

    pub async fn len(&self) -> usize {
        self.queue.lock().await.values.len()
    }
    pub async fn is_empty(&self) -> bool {
        self.queue.lock().await.values.is_empty()
    }
    pub async fn clear(&self) {
        self.queue.lock().await.values.clear();
    }

    /// Wake one waiter, or every current waiter when `all` is true.
    pub async fn interrupt(&self, all: bool) {
        let mut queue = self.queue.lock().await;
        while let Some(waiter) = queue.waiters.pop_front() {
            if let Some(waiter) = waiter.upgrade() {
                waiter.notify_one();
                if !all {
                    break;
                }
            }
        }
    }
}

impl<T> Default for BoundedQueue<T> {
    fn default() -> Self {
        Self::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[tokio::test]
    async fn rejects_or_replaces_oldest_and_supports_front_insertion() {
        let queue = BoundedQueue::new(2);
        assert!(queue.put(1, false, false).await);
        assert!(queue.put(2, false, false).await);
        assert!(!queue.put(3, false, false).await);
        assert!(!queue.put(4, true, false).await);
        assert_eq!(queue.get(None).await, Some(2));
        assert!(queue.put(5, false, true).await);
        assert_eq!(queue.get(None).await, Some(5));
        assert_eq!(queue.get(None).await, Some(4));
        assert!(queue.is_empty().await);
    }

    #[tokio::test]
    async fn waits_for_producer_and_handles_timeout() {
        let queue = Arc::new(BoundedQueue::new(0));
        let consumer = tokio::spawn({
            let queue = queue.clone();
            async move { queue.get(None).await }
        });
        tokio::task::yield_now().await;
        queue.put(7, false, false).await;
        assert_eq!(consumer.await.unwrap(), Some(7));
        assert_eq!(queue.get(Some(Duration::from_millis(1))).await, None);
        queue.put(8, false, false).await;
        queue.clear().await;
        assert_eq!(queue.len().await, 0);
    }

    #[tokio::test]
    async fn interrupts_waiters_without_consuming_future_messages() {
        let queue = Arc::new(BoundedQueue::<u8>::new(1));
        let wait = tokio::spawn({
            let queue = queue.clone();
            async move { queue.get(None).await }
        });
        tokio::task::yield_now().await;
        queue.interrupt(true).await;
        assert_eq!(wait.await.unwrap(), None);
        queue.put(9, false, false).await;
        assert_eq!(queue.get(None).await, Some(9));
    }

    #[tokio::test]
    async fn interrupt_has_no_effect_on_later_waiters() {
        let queue = Arc::new(BoundedQueue::<u8>::new(1));
        queue.interrupt(false).await;
        let wait = tokio::spawn({
            let queue = queue.clone();
            async move { queue.get(None).await }
        });
        tokio::task::yield_now().await;
        assert!(!wait.is_finished());
        queue.put(3, false, false).await;
        assert_eq!(wait.await.unwrap(), Some(3));
    }

    #[tokio::test]
    async fn multiple_waiters_do_not_lose_wakeups() {
        let queue = Arc::new(BoundedQueue::new(32));
        let mut waits = Vec::new();
        for _ in 0..32 {
            let queue = queue.clone();
            waits.push(tokio::spawn(async move { queue.get(None).await }));
        }
        tokio::task::yield_now().await;
        for value in 0..32 {
            assert!(queue.put(value, false, false).await);
        }
        let received = tokio::time::timeout(Duration::from_secs(1), async {
            let mut received = Vec::new();
            for wait in waits {
                received.push(wait.await.unwrap().unwrap());
            }
            received.sort_unstable();
            received
        })
        .await
        .unwrap();
        assert_eq!(received, (0..32).collect::<Vec<_>>());
    }

    #[tokio::test]
    async fn interrupt_one_then_all_respects_cpp_flag() {
        let queue = Arc::new(BoundedQueue::<u8>::new(1));
        let mut waits = Vec::new();
        for _ in 0..3 {
            let queue = queue.clone();
            waits.push(tokio::spawn(async move { queue.get(None).await }));
        }
        tokio::task::yield_now().await;
        queue.interrupt(false).await;
        tokio::task::yield_now().await;
        assert_eq!(waits.iter().filter(|wait| wait.is_finished()).count(), 1);
        queue.interrupt(true).await;
        for wait in waits {
            assert_eq!(wait.await.unwrap(), None);
        }
    }
}
