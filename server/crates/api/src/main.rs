use std::error::Error;
use std::net::SocketAddr;

use api::{ApiRouter, ApplicationState, ServerConfiguration};
use axum::Router;
use sqlx::PgPool;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

const DEFAULT_LOG_FILTER: &str = "info,tower_http=debug";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();
    let log_filter: EnvFilter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG_FILTER));
    tracing_subscriber::fmt().with_env_filter(log_filter).init();

    let configuration: ServerConfiguration = ServerConfiguration::from_environment()?;
    let listen_address: SocketAddr = configuration.listen_address;

    let database: PgPool = PgPool::connect(&configuration.database_url).await?;
    sqlx::migrate!("../../migrations").run(&database).await?;

    let state: ApplicationState = ApplicationState::create(configuration, database)?;
    let router: Router = ApiRouter::create(state);

    let listener: TcpListener = TcpListener::bind(listen_address).await?;
    tracing::info!(%listen_address, "BattleSim api is listening");
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        tokio::signal::ctrl_c().await.ok();
    })
    .await?;
    Ok(())
}
