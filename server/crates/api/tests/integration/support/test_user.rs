use reqwest::{Method, RequestBuilder, Response};
use serde_json::Value;

use crate::support::TestServer;

pub struct TestUser {
    pub username: String,
    pub session_token: String,
}

impl TestUser {
    pub async fn from_response(response: Response) -> TestUser {
        let body: Value = response.json().await.unwrap();
        TestUser {
            username: body["user"]["username"].as_str().unwrap().to_string(),
            session_token: body["session_token"].as_str().unwrap().to_string(),
        }
    }

    pub fn request(&self, server: &TestServer, method: Method, path: &str) -> RequestBuilder {
        server
            .request(method, path)
            .bearer_auth(&self.session_token)
    }

    pub async fn get(&self, server: &TestServer, path: &str) -> Response {
        self.request(server, Method::GET, path)
            .send()
            .await
            .unwrap()
    }

    pub async fn send(
        &self,
        server: &TestServer,
        method: Method,
        path: &str,
        body: &Value,
    ) -> Response {
        self.request(server, method, path)
            .json(body)
            .send()
            .await
            .unwrap()
    }
}
