//! Nonblocking admission to bounded worker channels.

#[derive(Debug, PartialEq, Eq)]
pub enum EnqueueError {
    Full,
    Disconnected,
}

/// Reject immediately under pressure, without retaining the rejected payload.
pub fn try_enqueue<T>(tx: &flume::Sender<T>, value: T) -> Result<(), EnqueueError> {
    tx.try_send(value).map_err(|err| match err {
        flume::TrySendError::Full(_) => EnqueueError::Full,
        flume::TrySendError::Disconnected(_) => EnqueueError::Disconnected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressure_preserves_pending_work_and_clears_after_drain() {
        let (tx, rx) = flume::bounded(1);
        assert_eq!(try_enqueue(&tx, 1), Ok(()));
        assert_eq!(try_enqueue(&tx, 2), Err(EnqueueError::Full));
        assert_eq!(rx.try_recv(), Ok(1));
        assert_eq!(try_enqueue(&tx, 3), Ok(()));
        assert_eq!(rx.try_recv(), Ok(3));
        assert!(rx.is_empty());
    }

    #[test]
    fn a_stopped_worker_is_not_backpressure() {
        let (tx, rx) = flume::bounded(1);
        drop(rx);
        assert_eq!(try_enqueue(&tx, 1), Err(EnqueueError::Disconnected));
    }
}
