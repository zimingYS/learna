use std::sync::Arc;

use learna_api::app::{AppState, build_app};
use learna_api::config::AppConfig;
use learna_api::infra::{db, telemetry};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    telemetry::init();

    if let Err(error) = run().await {
        tracing::error!(%error, "learna-api exited with an error");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = AppConfig::from_env()?;
    let pool = db::connect(&config.database_url).await?;
    let listener = tokio::net::TcpListener::bind(config.api_bind).await?;

    tracing::info!(address = %config.api_bind, "learna-api listening");
    let scheduler_pool = pool.clone();
    let scheduler_ai = config.ai.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(300));
        loop {
            interval.tick().await;
            if let Err(error) = learna_api::modules::automation::service::tick(
                &scheduler_pool,
                &scheduler_ai,
                chrono::Utc::now(),
            )
            .await
            {
                tracing::warn!(%error, "automation scheduler tick failed");
            }
        }
    });
    let app = build_app(AppState::new(pool, Arc::new(config)));
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "failed to listen for Ctrl+C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "failed to listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
