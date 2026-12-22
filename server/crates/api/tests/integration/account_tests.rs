use crate::support::{TestServer, TestUser};
use reqwest::{Method, Response};
use serde_json::{Value, json};

#[tokio::test]
async fn the_host_can_ask_whether_the_server_is_healthy() {
    let server: TestServer = TestServer::start().await;

    let response: Response = server.request(Method::GET, "/health").send().await.unwrap();

    assert_eq!(response.status(), 204);
}

#[tokio::test]
async fn a_registered_user_is_signed_in_and_can_sign_out() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;

    let response: Response = user.get(&server, "/auth/me").await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["username"], user.username);

    let response: Response = user
        .request(&server, Method::POST, "/auth/logout")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 204);
    assert_eq!(user.get(&server, "/auth/me").await.status(), 401);
}

#[tokio::test]
async fn signing_in_ignores_the_case_of_the_username_and_checks_the_password() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;

    let response: Response = server
        .post(
            "/auth/login",
            &TestServer::credentials(&user.username.to_uppercase()),
        )
        .await;
    assert_eq!(response.status(), 200);
    let signed_in: TestUser = TestUser::from_response(response).await;
    assert_eq!(signed_in.username, user.username);
    assert_ne!(signed_in.session_token, user.session_token);

    let wrong_password: Response = server
        .post(
            "/auth/login",
            &json!({ "username": user.username, "password": "not the password" }),
        )
        .await;
    let unknown_user: Response = server
        .post(
            "/auth/login",
            &TestServer::credentials(&TestServer::unused_username()),
        )
        .await;
    assert_eq!(wrong_password.status(), 401);
    assert_eq!(unknown_user.status(), 401);
    assert_eq!(
        wrong_password.text().await.unwrap(),
        unknown_user.text().await.unwrap()
    );
}

#[tokio::test]
async fn a_username_is_unique_ignoring_case() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let response: Response = server
        .post(
            "/auth/register",
            &TestServer::credentials(&user.username.to_lowercase()),
        )
        .await;
    assert_eq!(response.status(), 409);
}

#[tokio::test]
async fn unusable_credentials_are_refused() {
    let server: TestServer = TestServer::start().await;
    let long_password: String = "a".repeat(129);
    for (username, password) in [
        ("ab", TestServer::PASSWORD),
        ("a name with spaces", TestServer::PASSWORD),
        ("a-name-that-is-much-too-long", TestServer::PASSWORD),
        ("short-password", "1234567"),
        ("long-password", long_password.as_str()),
    ] {
        let response: Response = server
            .post(
                "/auth/register",
                &json!({ "username": username, "password": password }),
            )
            .await;
        assert_eq!(response.status(), 422, "{username}");
    }
}

#[tokio::test]
async fn a_sixth_wrong_password_has_to_wait() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let wrong_credentials: Value =
        json!({ "username": user.username, "password": "not the password" });
    for _ in 0..5 {
        let response: Response = server.post("/auth/login", &wrong_credentials).await;
        assert_eq!(response.status(), 401);
    }

    let response: Response = server
        .post("/auth/login", &TestServer::credentials(&user.username))
        .await;
    assert_eq!(response.status(), 429);
    assert!(response.headers().contains_key("retry-after"));

    let another_user: TestUser = server.register().await;
    let response: Response = server
        .post(
            "/auth/login",
            &TestServer::credentials(&another_user.username),
        )
        .await;
    assert_eq!(response.status(), 200);
}

#[tokio::test]
async fn an_expired_session_does_not_count() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    sqlx::query(
        "UPDATE sessions SET expires_at = now() - interval '1 second'
         WHERE user_id = (SELECT id FROM users WHERE username = $1)",
    )
    .bind(&user.username)
    .execute(&server.database)
    .await
    .unwrap();
    assert_eq!(user.get(&server, "/auth/me").await.status(), 401);
}

#[tokio::test]
async fn neither_the_password_nor_the_token_is_stored() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let (password_hash, token_hash): (String, Vec<u8>) = sqlx::query_as(
        "SELECT users.password_hash, sessions.token_hash
         FROM users JOIN sessions ON sessions.user_id = users.id WHERE users.username = $1",
    )
    .bind(&user.username)
    .fetch_one(&server.database)
    .await
    .unwrap();
    assert!(password_hash.starts_with("$argon2id$"));
    assert!(!password_hash.contains(TestServer::PASSWORD));
    assert_ne!(token_hash, user.session_token.as_bytes());
    assert_eq!(token_hash.len(), 32);
}

#[tokio::test]
async fn only_the_configured_origin_may_call_from_a_browser() {
    let server: TestServer = TestServer::start().await;
    for (origin, is_allowed) in [
        (TestServer::ALLOWED_ORIGIN, true),
        ("https://example.com", false),
    ] {
        let response: Response = server
            .request(Method::OPTIONS, "/auth/login")
            .header("origin", origin)
            .header("access-control-request-method", "POST")
            .header("access-control-request-headers", "content-type")
            .send()
            .await
            .unwrap();
        assert_eq!(
            response
                .headers()
                .contains_key("access-control-allow-origin"),
            is_allowed,
            "{origin}"
        );
    }
}
