pub struct ShutdownSignal;

impl ShutdownSignal {
    #[cfg(unix)]
    pub async fn receive() {
        use tokio::signal::unix::{Signal, SignalKind, signal};

        let mut termination: Signal = match signal(SignalKind::terminate()) {
            Ok(termination) => termination,
            Err(error) => {
                tracing::error!(%error, "The server cannot listen for termination");
                return ShutdownSignal::receive_interruption().await;
            }
        };
        tokio::select! {
            _ = termination.recv() => {}
            () = ShutdownSignal::receive_interruption() => {}
        }
    }

    #[cfg(not(unix))]
    pub async fn receive() {
        ShutdownSignal::receive_interruption().await;
    }

    async fn receive_interruption() {
        tokio::signal::ctrl_c().await.ok();
    }
}
