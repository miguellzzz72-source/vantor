//! Drain every listener before the caller tears down shared workers and storage.
use anyhow::Result;
use futures::channel::oneshot;
use futures::future::{BoxFuture, FutureExt, Shared};
use futures::stream::{FuturesUnordered, StreamExt};
use std::future::Future;

pub(crate) type Shutdown = Shared<BoxFuture<'static, ()>>;

pub(crate) async fn supervise(
    signal: impl Future<Output = Result<()>>,
    listeners: impl FnOnce(Shutdown) -> FuturesUnordered<BoxFuture<'static, Result<()>>>,
) -> Result<()> {
    let (stop, stopped) = oneshot::channel::<()>();
    let mut running = listeners(stopped.map(|_| ()).boxed().shared());
    let mut result = tokio::select! {
        signal = signal => signal,
        listener = running.next() => listener.unwrap_or(Ok(())),
    };

    let _ = stop.send(());
    while let Some(exit) = running.next().await {
        result = result.and(exit);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::{pending, ready};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[tokio::test]
    async fn listener_failure_stops_and_drains_its_peer() {
        let drained = Arc::new(AtomicBool::new(false));
        let peer = drained.clone();
        let result = supervise(pending(), |stop| {
            [
                async { anyhow::bail!("port in use") }.boxed(),
                async move {
                    stop.await;
                    tokio::task::yield_now().await;
                    peer.store(true, Ordering::SeqCst);
                    Ok(())
                }
                .boxed(),
            ]
            .into_iter()
            .collect()
        })
        .await;
        assert_eq!(result.unwrap_err().to_string(), "port in use");
        assert!(drained.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn shutdown_reports_errors_from_draining_listeners() {
        let result = supervise(ready(Ok(())), |stop| {
            [async move {
                stop.await;
                anyhow::bail!("drain failed")
            }
            .boxed()]
            .into_iter()
            .collect()
        })
        .await;
        assert_eq!(result.unwrap_err().to_string(), "drain failed");
    }
}
