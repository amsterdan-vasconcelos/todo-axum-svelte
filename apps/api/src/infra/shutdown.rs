use std::{future::Future, io};

#[cfg(unix)]
pub(crate) fn signal() -> io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;

    Ok(async move {
        let signal = tokio::select! {
            _ = interrupt.recv() => "SIGINT",
            _ = terminate.recv() => "SIGTERM",
        };

        tracing::info!(
            signal,
            "encerramento solicitado; aguardando requisições em andamento"
        );
    })
}

#[cfg(windows)]
pub(crate) fn signal() -> io::Result<impl Future<Output = ()>> {
    let mut interrupt = tokio::signal::windows::ctrl_c()?;

    Ok(async move {
        interrupt.recv().await;
        tracing::info!(
            signal = "Ctrl+C",
            "encerramento solicitado; aguardando requisições em andamento"
        );
    })
}
