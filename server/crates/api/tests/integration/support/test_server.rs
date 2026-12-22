use std::env;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use api::{ApiRouter, ApplicationState, ServerConfiguration};
use axum::http::HeaderValue;
use chrono::Utc;
use reqwest::{Client, Method, RequestBuilder, Response};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;

use crate::support::TestUser;

static USERNAME_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct TestServer {
    pub address: SocketAddr,
    pub database: PgPool,
    client: Client,
}

impl TestServer {
    pub const ALLOWED_ORIGIN: &'static str = "http://localhost:5173";
    pub const PASSWORD: &'static str = "correct horse battery";

    pub async fn start() -> TestServer {
        dotenvy::dotenv().ok();
        let database_url: String = env::var("TEST_DATABASE_URL")
            .expect("TEST_DATABASE_URL is needed: start the database with scripts/Database.ps1");
        let database: PgPool = PgPool::connect(&database_url).await.unwrap();
        sqlx::migrate!("../../migrations")
            .run(&database)
            .await
            .unwrap();

        let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address: SocketAddr = listener.local_addr().unwrap();
        let configuration: ServerConfiguration = ServerConfiguration {
            database_url,
            listen_address: address,
            allowed_origins: vec![HeaderValue::from_static(TestServer::ALLOWED_ORIGIN)],
            content_folder: TestServer::content_folder(),
            client_address_header: None,
        };
        let state: ApplicationState =
            ApplicationState::create(configuration, database.clone()).unwrap();
        tokio::spawn(async move {
            axum::serve(
                listener,
                ApiRouter::create(state).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        });

        TestServer {
            address,
            database,
            client: Client::new(),
        }
    }

    pub fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(method, format!("http://{}{path}", self.address))
    }

    pub async fn post(&self, path: &str, body: &Value) -> Response {
        self.request(Method::POST, path)
            .json(body)
            .send()
            .await
            .unwrap()
    }

    pub async fn register(&self) -> TestUser {
        let username: String = TestServer::unused_username();
        let response: Response = self
            .post("/auth/register", &TestServer::credentials(&username))
            .await;
        assert_eq!(response.status(), 201);
        TestUser::from_response(response).await
    }

    pub fn credentials(username: &str) -> Value {
        json!({ "username": username, "password": TestServer::PASSWORD })
    }

    pub fn unused_username() -> String {
        format!(
            "T{:x}-{}",
            Utc::now().timestamp_micros(),
            USERNAME_COUNTER.fetch_add(1, Ordering::Relaxed)
        )
    }

    fn content_folder() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content")
    }
}
