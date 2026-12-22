use reqwest::{Method, Response};
use serde_json::{Value, json};

use crate::support::{RoomClient, TestServer, TestUser};

pub struct TestRoom {
    pub id: i64,
    pub dungeon_master: TestUser,
    pub client: RoomClient,
}

impl TestRoom {
    pub async fn create(server: &TestServer) -> TestRoom {
        let dungeon_master: TestUser = server.register().await;
        let response: Response = dungeon_master
            .send(
                server,
                Method::POST,
                "/rooms",
                &json!({ "name": "Test table", "edition": "srd-5.1" }),
            )
            .await;
        assert_eq!(response.status(), 201);
        let id: i64 = response.json().await.unwrap();
        let client: RoomClient = RoomClient::connect(server, &dungeon_master, id).await;
        TestRoom {
            id,
            dungeon_master,
            client,
        }
    }

    pub fn invite_code(&self) -> String {
        self.client.room["invite_code"]
            .as_str()
            .unwrap()
            .to_string()
    }

    pub async fn join(&self, server: &TestServer, is_spectator: bool) -> (TestUser, RoomClient) {
        let user: TestUser = server.register().await;
        let response: Response = user
            .send(
                server,
                Method::POST,
                "/rooms/join",
                &json!({ "invite_code": self.invite_code(), "is_spectator": is_spectator }),
            )
            .await;
        assert_eq!(response.status(), 200);
        let client: RoomClient = RoomClient::connect(server, &user, self.id).await;
        (user, client)
    }

    pub async fn add_monsters(&mut self, monster_id: &str, count: u32, side_id: u32) {
        self.client
            .request(TestRoom::monsters(monster_id, count, side_id, false))
            .await
            .unwrap();
    }

    pub fn monsters(monster_id: &str, count: u32, side_id: u32, is_concealed: bool) -> Value {
        json!({ "add_monsters": {
            "monster_id": monster_id,
            "count": count,
            "side_id": side_id,
            "position": null,
            "is_automatic": false,
            "is_concealed": is_concealed,
        }})
    }

    pub async fn give_to(&mut self, name: &str, controller: Value) {
        let combatant_id: i64 = self.client.combatant_id(name);
        self.client
            .request(json!({ "set_controller": {
                "combatant_id": combatant_id,
                "controller": controller,
            }}))
            .await
            .unwrap();
    }
}
