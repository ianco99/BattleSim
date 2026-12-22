use reqwest::{Method, Response};
use serde_json::{Value, json};

use crate::support::{RoomClient, TestRoom, TestServer, TestUser};

const PNG_START: &[u8] = b"\x89PNG\r\n\x1a\n";
const MAP_SIZE_IN_BYTES: usize = 700 * 1024;

#[tokio::test]
async fn a_room_is_listed_for_everyone_who_joined_it() {
    let server: TestServer = TestServer::start().await;
    let room: TestRoom = TestRoom::create(&server).await;
    let (player, _) = room.join(&server, false).await;
    let (spectator, _) = room.join(&server, true).await;

    for (user, role) in [
        (&room.dungeon_master, "dungeon_master"),
        (&player, "player"),
        (&spectator, "spectator"),
    ] {
        let rooms: Value = user.get(&server, "/rooms").await.json().await.unwrap();
        assert_eq!(rooms.as_array().unwrap().len(), 1);
        assert_eq!(rooms[0]["role"], role);
        assert_eq!(rooms[0]["member_count"], 3);
        assert_eq!(
            rooms[0]["dungeon_master_name"],
            room.dungeon_master.username.as_str()
        );
    }
}

#[tokio::test]
async fn an_unknown_invite_code_opens_nothing() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let response: Response = user
        .send(
            &server,
            Method::POST,
            "/rooms/join",
            &json!({ "invite_code": "NOTACODE", "is_spectator": false }),
        )
        .await;
    assert_eq!(response.status(), 404);
}

#[tokio::test]
async fn joining_again_never_demotes_the_dungeon_master() {
    let server: TestServer = TestServer::start().await;
    let room: TestRoom = TestRoom::create(&server).await;
    room.dungeon_master
        .send(
            &server,
            Method::POST,
            "/rooms/join",
            &json!({ "invite_code": room.invite_code(), "is_spectator": true }),
        )
        .await;
    let rooms: Value = room
        .dungeon_master
        .get(&server, "/rooms")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(rooms[0]["role"], "dungeon_master");
}

#[tokio::test]
async fn a_stranger_cannot_open_the_socket_of_a_room() {
    let server: TestServer = TestServer::start().await;
    let room: TestRoom = TestRoom::create(&server).await;
    let stranger: TestUser = server.register().await;
    let refused: RoomClient = RoomClient::connect(&server, &stranger, room.id).await;
    assert!(refused.member.is_null());
    assert!(refused.refusal.unwrap().contains("There is no room"));

    let nobody: TestUser = TestUser {
        username: String::from("nobody"),
        session_token: String::from("not a token"),
    };
    let refused: RoomClient = RoomClient::connect(&server, &nobody, room.id).await;
    assert_eq!(refused.refusal.unwrap(), "Sign in first");
}

#[tokio::test]
async fn only_the_dungeon_master_deletes_a_room() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (player, _) = room.join(&server, false).await;
    let path: String = format!("/rooms/{}", room.id);

    let response: Response = player
        .request(&server, Method::DELETE, &path)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
    let response: Response = room
        .dungeon_master
        .request(&server, Method::DELETE, &path)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 204);
    room.client
        .wait_until(|client: &RoomClient| client.refusal.is_some())
        .await;
}

#[tokio::test]
async fn a_removed_player_loses_the_connection_and_the_combatant() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player_client) = room.join(&server, false).await;
    room.add_monsters("wolf", 1, 0).await;
    let user_id: Value = player_client.member["user_id"].clone();
    room.give_to("Wolf", json!({ "player": { "user_id": user_id } }))
        .await;

    let response: Response = room
        .dungeon_master
        .request(
            &server,
            Method::DELETE,
            &format!("/rooms/{}/members/{user_id}", room.id),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 204);
    player_client
        .wait_until(|client: &RoomClient| client.refusal.is_some())
        .await;
    room.client
        .wait_until(|client: &RoomClient| {
            client.combatant("Wolf")["controller"] == "dungeon_master"
        })
        .await;
}

#[tokio::test]
async fn the_dungeon_master_uploads_a_map() {
    let server: TestServer = TestServer::start().await;
    let room: TestRoom = TestRoom::create(&server).await;
    let (player, _) = room.join(&server, false).await;
    let path: String = format!("/rooms/{}/map", room.id);
    let mut image: Vec<u8> = PNG_START.to_vec();
    image.resize(MAP_SIZE_IN_BYTES, 0);

    let response: Response = player
        .request(&server, Method::POST, &path)
        .body(image.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);

    let response: Response = room
        .dungeon_master
        .request(&server, Method::POST, &path)
        .body("<svg onload='alert(1)'/>")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 422);

    let response: Response = room
        .dungeon_master
        .request(&server, Method::POST, &path)
        .body(image.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let uploaded_map: Value = response.json().await.unwrap();
    let shown_map: Response = server
        .request(
            Method::GET,
            &format!("/maps/{}", uploaded_map["image_id"].as_str().unwrap()),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(shown_map.headers()["content-type"], "image/png");
    assert_eq!(shown_map.bytes().await.unwrap().to_vec(), image);
}
