use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::support::{TestServer, TestUser};

pub struct RoomClient {
    stream: WebSocketStream<MaybeTlsStream<TcpStream>>,
    next_request_id: u64,
    pub member: Value,
    pub room: Value,
    pub table: Value,
    pub sheets: Value,
    pub strokes: Vec<Value>,
    pub log: Vec<Value>,
    pub log_version: Value,
    pub next_sequence: Value,
    pub refusal: Option<String>,
}

impl RoomClient {
    const PATIENCE: Duration = Duration::from_secs(10);

    pub async fn connect(server: &TestServer, user: &TestUser, room_id: i64) -> RoomClient {
        RoomClient::connect_knowing(server, user, room_id, Value::Null).await
    }

    pub async fn connect_knowing(
        server: &TestServer,
        user: &TestUser,
        room_id: i64,
        known_log: Value,
    ) -> RoomClient {
        let mut client: RoomClient = RoomClient::open(server, room_id).await;
        client
            .send(&json!({
                "type": "sign_in",
                "session_token": user.session_token,
                "known_log": known_log,
            }))
            .await;
        while client.member.is_null() && client.refusal.is_none() {
            client.receive().await;
        }
        client
    }

    pub async fn open(server: &TestServer, room_id: i64) -> RoomClient {
        let (stream, _) = connect_async(format!("ws://{}/rooms/{room_id}/socket", server.address))
            .await
            .unwrap();
        RoomClient {
            stream,
            next_request_id: 1,
            member: Value::Null,
            room: Value::Null,
            table: Value::Null,
            sheets: Value::Null,
            strokes: Vec::new(),
            log: Vec::new(),
            log_version: Value::Null,
            next_sequence: Value::Null,
            refusal: None,
        }
    }

    pub async fn send(&mut self, message: &Value) {
        self.stream
            .send(Message::Text(message.to_string().into()))
            .await
            .unwrap();
    }

    pub async fn request(&mut self, request: Value) -> Result<(), String> {
        let request_id: u64 = self.next_request_id;
        self.next_request_id += 1;
        self.send(&json!({ "type": "request", "request_id": request_id, "request": request }))
            .await;
        loop {
            let message: Value = self.receive().await;
            if message["request_id"] != json!(request_id) {
                continue;
            }
            if message["type"] == "request_accepted" {
                return Ok(());
            }
            return Err(message["message"].as_str().unwrap().to_string());
        }
    }

    pub async fn command(&mut self, command: Value) -> Result<(), String> {
        self.request(json!({ "command_battle": { "command": command } }))
            .await
    }

    pub async fn preview(&mut self, preview: Value) -> Value {
        self.preview_as(preview, false).await
    }

    pub async fn preview_as(&mut self, preview: Value, is_free: bool) -> Value {
        let request_id: u64 = self.next_request_id;
        self.next_request_id += 1;
        self.send(&json!({
            "type": "preview",
            "request_id": request_id,
            "preview": preview,
            "is_free": is_free,
        }))
        .await;
        loop {
            let message: Value = self.receive().await;
            if message["type"] == "preview_ready" && message["request_id"] == json!(request_id) {
                return message["preview"].clone();
            }
        }
    }

    pub async fn wait_until(&mut self, is_reached: impl Fn(&RoomClient) -> bool) {
        while !is_reached(self) {
            self.receive().await;
        }
    }

    pub async fn receive(&mut self) -> Value {
        loop {
            let message: Message = timeout(RoomClient::PATIENCE, self.stream.next())
                .await
                .expect("the server stayed silent")
                .expect("the server hung up")
                .unwrap();
            if let Message::Text(text) = message {
                let body: Value = serde_json::from_str(&text).unwrap();
                self.apply(&body);
                return body;
            }
        }
    }

    pub fn combatant(&self, name: &str) -> &Value {
        self.table["combatants"]
            .as_array()
            .unwrap()
            .iter()
            .find(|combatant: &&Value| combatant["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not on the table"))
    }

    pub fn combatant_id(&self, name: &str) -> i64 {
        self.combatant(name)["id"].as_i64().unwrap()
    }

    pub fn combatant_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for combatant in self.table["combatants"].as_array().unwrap() {
            names.push(combatant["name"].as_str().unwrap().to_string());
        }
        names
    }

    pub fn log_text(&self) -> String {
        let mut text: String = String::new();
        for line in &self.log {
            text.push_str(line["text"].as_str().unwrap());
            text.push('\n');
        }
        text
    }

    fn apply(&mut self, message: &Value) {
        match message["type"].as_str().unwrap() {
            "welcome" => {
                self.member = message["member"].clone();
                self.room = message["room"].clone();
                self.table = message["table"].clone();
                self.sheets = message["sheets"].clone();
                self.strokes = message["strokes"].as_array().unwrap().clone();
                self.apply_log(&message["log"]);
            }
            "table_changed" => self.table = message["table"].clone(),
            "sheets_changed" => self.sheets = message["sheets"].clone(),
            "log_changed" => self.apply_log(&message["log"]),
            "stroke_drawn" => self.strokes.push(message["stroke"].clone()),
            "strokes_replaced" => {
                self.strokes = message["strokes"].as_array().unwrap().clone();
            }
            "strokes_erased" => {
                let stroke_ids: Vec<Value> = message["stroke_ids"].as_array().unwrap().clone();
                self.strokes
                    .retain(|stroke: &Value| !stroke_ids.contains(&stroke["stroke_id"]));
            }
            "refused" => self.refusal = Some(message["message"].as_str().unwrap().to_string()),
            _ => {}
        }
    }

    fn apply_log(&mut self, log: &Value) {
        if log["is_continued"] == json!(false) {
            self.log.clear();
        }
        self.log
            .extend(log["lines"].as_array().unwrap().iter().cloned());
        self.log_version = log["version"].clone();
        self.next_sequence = log["next_sequence"].clone();
    }
}
