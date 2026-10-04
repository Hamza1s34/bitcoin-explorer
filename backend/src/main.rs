use qbitcoin_api::{
    AppState, api, cache, config::Config, db, explorer::Explorer, providers::Providers,
};
use std::{process::ExitCode, time::Duration};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // Only static error categories are logged; URLs may contain passwords.
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), &'static str> {
    let config = Config::from_env()?;
    let providers = Providers::new(config.tatum_rpc_api_key.as_deref())?;
    let connections = async {
        let (db, cache) = tokio::join!(
            db::connect(&config.database_url),
            cache::connect(&config.redis_url)
        );
        let db =
            db.map_err(|_| "PostgreSQL connection failed; check local service and configuration")?;
        let cache =
            cache.map_err(|_| "Redis connection failed; check local service and configuration")?;
        let explorer = std::sync::Arc::new(Explorer::new(providers, cache.clone()));
        Ok::<_, &'static str>(AppState {
            db,
            cache,
            explorer,
        })
    };
    let state = tokio::time::timeout(Duration::from_secs(10), connections)
        .await
        .map_err(|_| "Dependency connection timed out")??;
    let listener = tokio::net::TcpListener::bind(config.bind_addr)
        .await
        .map_err(|_| "API listener could not bind; check BIND_ADDR and port availability")?;
    println!("QBitcoin API listening on {}", config.bind_addr);
    let pool = state.db.clone();
    axum::serve(
        listener,
        api::router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await
    .map_err(|_| "API server stopped with an error")?;
    pool.close().await;
    Ok(())
}

async fn shutdown() {
    let interrupt = async {
        if tokio::signal::ctrl_c().await.is_err() {
            eprintln!("Could not register interrupt signal handler");
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => {
                eprintln!("Could not register termination signal handler");
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = interrupt => {}, _ = terminate => {} }
}
