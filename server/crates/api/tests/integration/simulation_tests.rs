use reqwest::{Method, Response};
use serde_json::{Value, json};

use crate::support::{TestRoom, TestServer, TestUser};

#[tokio::test]
async fn the_dungeon_master_simulates_the_battle_without_changing_it() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (player_user, _player): (TestUser, _) = room.join(&server, false).await;
    let path: String = format!("/rooms/{}/simulations", room.id);
    let draft: Value = json!({ "battle_count": 20 });

    room.add_monsters("ogre", 1, 0).await;
    let response: Response = room
        .dungeon_master
        .send(&server, Method::POST, &path, &draft)
        .await;
    assert_eq!(response.status(), 422);

    room.add_monsters("wolf", 2, 1).await;
    let response: Response = room
        .dungeon_master
        .send(&server, Method::POST, &path, &draft)
        .await;
    assert_eq!(response.status(), 200);
    let simulation: Value = response.json().await.unwrap();
    assert_eq!(simulation["battle_count"], 20);
    assert_eq!(simulation["sides"].as_array().unwrap().len(), 2);
    assert_eq!(simulation["combatants"][1]["name"], "Wolf 1");
    assert_eq!(room.client.table["phase"], "setup");

    let response: Response = player_user.send(&server, Method::POST, &path, &draft).await;
    assert_eq!(response.status(), 403);

    let too_many: Value = json!({ "battle_count": 100_000 });
    let response: Response = room
        .dungeon_master
        .send(&server, Method::POST, &path, &too_many)
        .await;
    assert_eq!(response.status(), 422);
}

#[tokio::test]
async fn a_battle_in_progress_is_simulated_from_where_it_is() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 1, 1).await;
    room.client.request(json!("start_battle")).await.unwrap();
    let path: String = format!("/rooms/{}/simulations", room.id);
    let draft: Value = json!({ "battle_count": 5 });
    let response: Response = room
        .dungeon_master
        .send(&server, Method::POST, &path, &draft)
        .await;
    assert_eq!(response.status(), 200);
    let simulation: Value = response.json().await.unwrap();
    assert_eq!(simulation["battle_count"], 5);
    assert_eq!(room.client.table["round"], 1);

    room.client
        .request(json!({ "command_battle": { "command": "end_battle" } }))
        .await
        .unwrap();
    let response: Response = room
        .dungeon_master
        .send(&server, Method::POST, &path, &draft)
        .await;
    assert_eq!(response.status(), 422);
}
