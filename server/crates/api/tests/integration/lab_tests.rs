use reqwest::{Method, Response};
use serde_json::{Value, json};

use crate::support::{RoomClient, TestRoom, TestServer};

#[tokio::test]
async fn undo_and_redo_cover_drawings_maps_and_the_battle() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.add_monsters("ogre", 1, 0).await;
    room.client.request(line()).await.unwrap();
    room.client.request(json!("clear_strokes")).await.unwrap();
    room.client
        .command(json!({ "adjust_combatant": {
            "combatant_id": 0,
            "adjustment": { "hit_points": { "current": 12 } },
        }}))
        .await
        .unwrap();
    assert_eq!(health_of(&room.client, "Ogre"), 12);
    assert_eq!(room.client.table["undo_label"], "Ogre now has 12 HP");

    room.client.request(json!("undo")).await.unwrap();
    assert_eq!(health_of(&room.client, "Ogre"), 59);
    assert_eq!(room.client.table["undo_label"], "The drawing");
    assert_eq!(room.client.table["redo_label"], "Ogre now has 12 HP");
    room.client.request(json!("undo")).await.unwrap();
    assert_eq!(room.client.strokes.len(), 1);
    player
        .wait_until(|client: &RoomClient| client.strokes.len() == 1)
        .await;
    assert!(player.table["undo_label"].is_null());

    room.client.request(json!("redo")).await.unwrap();
    room.client.request(json!("redo")).await.unwrap();
    assert!(room.client.strokes.is_empty());
    assert_eq!(health_of(&room.client, "Ogre"), 12);
    assert_eq!(
        room.client.request(json!("redo")).await,
        Err(String::from("There is nothing to redo"))
    );

    let restarted_server: TestServer = TestServer::start().await;
    let mut client: RoomClient =
        RoomClient::connect(&restarted_server, &room.dungeon_master, room.id).await;
    assert_eq!(health_of(&client, "Ogre"), 12);
    client.request(json!("undo")).await.unwrap();
    assert_eq!(health_of(&client, "Ogre"), 59);
    client.request(json!("redo")).await.unwrap();
    assert_eq!(health_of(&client, "Ogre"), 12);
}

#[tokio::test]
async fn a_battle_that_can_no_longer_be_read_does_not_close_the_room() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    let unreadable_battle_id: i64 = sqlx::query_scalar(
        "UPDATE battle_events SET payload = '{\"forgotten_event\": {}}'
         WHERE battle_id = (SELECT MAX(id) FROM battles WHERE room_id = $1)
         RETURNING battle_id",
    )
    .bind(room.id)
    .fetch_one(&server.database)
    .await
    .unwrap();

    let restarted_server: TestServer = TestServer::start().await;
    let mut client: RoomClient =
        RoomClient::connect(&restarted_server, &room.dungeon_master, room.id).await;
    assert!(client.combatant_names().is_empty());
    assert_eq!(client.table["is_saved_battle_unreadable"], true);
    client
        .request(TestRoom::monsters("wolf", 1, 1, false))
        .await
        .unwrap();
    assert_eq!(client.table["is_saved_battle_unreadable"], false);

    let kept_event_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM battle_events WHERE battle_id = $1")
            .bind(unreadable_battle_id)
            .fetch_one(&server.database)
            .await
            .unwrap();
    assert!(kept_event_count > 0);

    let later_server: TestServer = TestServer::start().await;
    let later_client: RoomClient =
        RoomClient::connect(&later_server, &room.dungeon_master, room.id).await;
    assert_eq!(later_client.combatant_names(), ["Wolf"]);
}

#[tokio::test]
async fn starting_over_can_be_undone() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 1, 1).await;
    room.client.request(json!("start_battle")).await.unwrap();
    let table_before: Value = room.client.table.clone();
    room.client
        .request(json!({ "restart_battle": { "are_combatants_kept": false } }))
        .await
        .unwrap();
    assert!(room.client.combatant_names().is_empty());

    room.client.request(json!("undo")).await.unwrap();
    assert_eq!(room.client.table["combatants"], table_before["combatants"]);
    assert_eq!(room.client.table["phase"], "in_progress");
}

#[tokio::test]
async fn commands_given_together_are_one_step_or_nothing() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.add_monsters("ogre", 2, 0).await;
    let first_damage: Value = damage(0, 5);
    let result: Result<(), String> = room
        .client
        .request(together(&[first_damage.clone(), damage(77, 5)], false))
        .await;
    assert!(result.is_err());
    assert_eq!(health_of(&room.client, "Ogre 1"), 59);

    room.client
        .request(together(&[first_damage, damage(1, 6)], true))
        .await
        .unwrap();
    assert_eq!(health_of(&room.client, "Ogre 1"), 54);
    assert_eq!(health_of(&room.client, "Ogre 2"), 53);
    player
        .wait_until(|client: &RoomClient| {
            client.combatant_names().len() == 2 && health_of(client, "Ogre 2") == 53
        })
        .await;
    assert!(!player.log_text().contains("54"));

    room.client.request(json!("undo")).await.unwrap();
    assert_eq!(health_of(&room.client, "Ogre 1"), 59);
    assert_eq!(health_of(&room.client, "Ogre 2"), 59);
}

#[tokio::test]
async fn the_dungeon_master_acts_for_anyone_before_the_battle_starts() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 1, 1).await;
    let walk: Value = json!({ "move": {
        "combatant_id": 0,
        "waypoints": [ { "x_in_feet": 0, "y_in_feet": 0 } ],
    }});
    let bound: Value = room.client.preview_as(walk.clone(), false).await;
    assert!(!bound["problem"].is_null());
    let ogre_position: Value = room.client.combatant("Ogre")["position"].clone();
    let step: Value = json!({ "move": {
        "combatant_id": 0,
        "waypoints": [ {
            "x_in_feet": ogre_position["x_in_feet"].as_i64().unwrap() - 5,
            "y_in_feet": ogre_position["y_in_feet"],
        } ],
    }});
    let free: Value = room.client.preview_as(step, true).await;
    assert!(free["problem"].is_null(), "{free}");

    room.client
        .command(json!({ "act_freely": { "intent": { "attack": {
            "attacker_id": 0,
            "target_id": 1,
            "attack_index": 0,
        }}}}))
        .await
        .unwrap();
    assert!(room.client.log_text().contains("attacks"));
    let undo_label: &str = room.client.table["undo_label"].as_str().unwrap();
    assert!(undo_label.contains("attacks"), "{undo_label}");
}

#[tokio::test]
async fn scenes_keep_their_drawings_and_the_creatures_left_there() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 2, 1).await;
    room.client.request(line()).await.unwrap();
    room.client
        .request(json!({ "add_scene": {
            "name": "Crypt",
            "battlefield": { "grid": { "columns": 10, "rows": 10 } },
        }}))
        .await
        .unwrap();
    let wolf_position: Value = room.client.combatant("Wolf 1")["position"].clone();

    room.client
        .request(switch_scene(1, &[0], false))
        .await
        .unwrap();
    assert_eq!(room.client.combatant_names(), vec!["Ogre"]);
    assert!(room.client.strokes.is_empty());
    assert_eq!(
        room.client.table["battlefield"],
        json!({ "grid": { "columns": 10, "rows": 10 } })
    );
    assert_eq!(
        room.client.table["away_combatants"][0]["scene_name"],
        "First scene"
    );

    let restarted_server: TestServer = TestServer::start().await;
    let mut client: RoomClient =
        RoomClient::connect(&restarted_server, &room.dungeon_master, room.id).await;
    client.request(switch_scene(0, &[0], false)).await.unwrap();
    assert_eq!(client.combatant_names(), vec!["Ogre", "Wolf 1", "Wolf 2"]);
    assert_eq!(client.combatant("Wolf 1")["position"], wolf_position);
    assert_eq!(client.strokes.len(), 1);
    assert_eq!(client.table["away_combatants"], json!([]));

    client.request(json!("undo")).await.unwrap();
    assert_eq!(client.combatant_names(), vec!["Ogre"]);
    assert!(client.strokes.is_empty());
    assert_eq!(client.table["scenes"][1]["is_current"], true);
}

#[tokio::test]
async fn the_curtain_hides_the_table_from_players() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.add_monsters("ogre", 1, 0).await;
    room.client.request(line()).await.unwrap();
    room.client
        .request(json!({ "set_curtain": { "is_drawn": true } }))
        .await
        .unwrap();
    room.add_monsters("wolf", 1, 1).await;
    player
        .wait_until(|client: &RoomClient| {
            client.table["is_curtain_drawn"] == true && client.table["step_number"] == 2
        })
        .await;
    assert_eq!(player.combatant_names(), vec!["Ogre"]);
    assert!(player.strokes.is_empty());
    assert!(!player.log_text().contains("Wolf"));
    assert_eq!(room.client.strokes.len(), 1);

    room.client
        .request(json!({ "set_curtain": { "is_drawn": false } }))
        .await
        .unwrap();
    player
        .wait_until(|client: &RoomClient| {
            client.strokes.len() == 1 && client.table["is_curtain_drawn"] == false
        })
        .await;
    assert_eq!(player.combatant_names(), vec!["Ogre", "Wolf"]);
}

#[tokio::test]
async fn players_roll_dice_and_the_dungeon_master_rolls_in_secret() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    let (_, mut spectator) = room.join(&server, true).await;
    room.client
        .request(roll_dice("a hidden door", true))
        .await
        .unwrap();
    player.request(roll_dice("climbing", false)).await.unwrap();
    assert!(player.log_text().contains("rolls for climbing"));
    assert!(!player.log_text().contains("hidden door"));
    room.client
        .wait_until(|client: &RoomClient| client.log_text().contains("climbing"))
        .await;
    assert!(room.client.log_text().contains("hidden door"));
    assert!(player.request(roll_dice("", true)).await.is_err());
    assert!(spectator.request(roll_dice("", false)).await.is_err());
}

#[tokio::test]
async fn players_move_their_own_token_outside_a_running_battle() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 1, 1).await;
    room.give_to(
        "Ogre",
        json!({ "player": { "user_id": player.member["user_id"] } }),
    )
    .await;
    player.request(move_token(0, 10)).await.unwrap();
    assert_eq!(player.combatant("Ogre")["position"]["x_in_feet"], 10);
    assert!(player.request(move_token(1, 20)).await.is_err());

    room.client.request(json!("start_battle")).await.unwrap();
    assert_eq!(
        player.request(move_token(0, 20)).await,
        Err(String::from(
            "Your token moves with your turn while the battle is on"
        ))
    );
}

#[tokio::test]
async fn a_copy_gets_the_next_free_name() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("wolf", 2, 1).await;
    room.client
        .request(json!({ "duplicate_combatant": { "combatant_id": 0, "count": 2 } }))
        .await
        .unwrap();
    assert_eq!(
        room.client.combatant_names(),
        vec!["Wolf 1", "Wolf 2", "Wolf 3", "Wolf 4"]
    );

    room.client
        .request(json!({ "duplicate_combatant": { "combatant_id": 1, "count": 1 } }))
        .await
        .unwrap();
    assert_eq!(room.client.combatant("Wolf 5")["id"], 4);
}

#[tokio::test]
async fn pointers_reach_the_others_at_the_table() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    let pointer: Value = json!({ "ping": { "point": { "x_in_feet": 12.5, "y_in_feet": 7.0 } } });
    player
        .send(&json!({ "type": "point", "pointer": pointer }))
        .await;
    loop {
        let message: Value = room.client.receive().await;
        if message["type"] == "pointed" {
            assert_eq!(message["shared_pointer"]["pointer"], pointer);
            break;
        }
    }
}

#[tokio::test]
async fn a_creature_sent_away_comes_back_to_its_place() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("wolf", 2, 1).await;
    let position: Value = room.client.combatant("Wolf 2")["position"].clone();
    room.client
        .command(json!({ "send_away": { "combatant_id": 1 } }))
        .await
        .unwrap();
    assert_eq!(room.client.combatant_names(), vec!["Wolf 1"]);

    room.client
        .request(json!({ "bring_back_combatants": { "combatant_ids": [1], "position": null } }))
        .await
        .unwrap();
    assert_eq!(room.client.combatant("Wolf 2")["position"], position);
}

#[tokio::test]
async fn undoing_names_the_creature_that_was_sent_away_in_its_turn() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 1, 1).await;
    room.client.request(json!("start_battle")).await.unwrap();
    assert_eq!(room.client.table["undo_label"], "The battle starts");
    let active_combatant_id: Value = room.client.table["active_turns"][0]["combatant_id"].clone();
    room.client
        .command(json!({ "send_away": { "combatant_id": active_combatant_id } }))
        .await
        .unwrap();
    let undo_label: &str = room.client.table["undo_label"].as_str().unwrap();
    assert!(!undo_label.contains("ends their turn"), "{undo_label}");
}

#[tokio::test]
async fn a_template_tells_who_is_inside() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("wolf", 1, 1).await;
    let position: Value = room.client.combatant("Wolf")["position"].clone();
    let preview: Value = room
        .client
        .preview(json!({ "template": {
            "shape": { "sphere": { "radius_in_feet": 10 } },
            "placement": { "at_point": { "center": position } },
        }}))
        .await;
    assert_eq!(preview["target_ids"], json!([0]));
}

#[tokio::test]
async fn a_room_keeps_a_map_for_each_scene() {
    const MOST_MAPS: usize = 12;
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let mut image_ids: Vec<String> = Vec::new();
    for _ in 0..2 {
        image_ids.push(upload_map(&server, &room).await);
        room.client
            .request(place_map(image_ids.last().unwrap()))
            .await
            .unwrap();
        if image_ids.len() == 1 {
            room.client
                .request(json!({ "add_scene": {
                    "name": "Crypt",
                    "battlefield": { "grid": { "columns": 10, "rows": 10 } },
                }}))
                .await
                .unwrap();
            room.client
                .request(switch_scene(1, &[], false))
                .await
                .unwrap();
        }
    }
    for _ in 0..MOST_MAPS {
        upload_map(&server, &room).await;
    }
    for image_id in image_ids {
        let shown_map: Response = server
            .request(Method::GET, &format!("/maps/{image_id}"))
            .send()
            .await
            .unwrap();
        assert_eq!(shown_map.status(), 200);
    }
}

async fn upload_map(server: &TestServer, room: &TestRoom) -> String {
    let response: Response = room
        .dungeon_master
        .request(server, Method::POST, &format!("/rooms/{}/map", room.id))
        .body(b"\x89PNG\r\n\x1a\n".to_vec())
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let uploaded_map: Value = response.json().await.unwrap();
    uploaded_map["image_id"].as_str().unwrap().to_string()
}

fn place_map(image_id: &str) -> Value {
    json!({ "place_map": { "map_placement": {
        "image_id": image_id,
        "left_in_feet": 0.0,
        "top_in_feet": 0.0,
        "width_in_feet": 50.0,
        "height_in_feet": 50.0,
    }}})
}

fn health_of(client: &RoomClient, name: &str) -> i64 {
    client.combatant(name)["health"]["exact"]["current"]
        .as_i64()
        .unwrap()
}

fn damage(combatant_id: i64, amount: u32) -> Value {
    json!({ "deal_damage": {
        "combatant_id": combatant_id,
        "amount": amount,
        "damage_type": "fire",
    }})
}

fn together(commands: &[Value], is_secret: bool) -> Value {
    json!({ "command_battle_together": { "commands": commands, "is_secret": is_secret } })
}

fn switch_scene(scene_id: u32, companion_ids: &[i64], is_curtain_drawn: bool) -> Value {
    json!({ "switch_scene": {
        "scene_id": scene_id,
        "companion_ids": companion_ids,
        "is_curtain_drawn": is_curtain_drawn,
    }})
}

fn roll_dice(label: &str, is_secret: bool) -> Value {
    json!({ "roll_dice": { "label": label, "dice": "1d20+3", "is_secret": is_secret } })
}

fn move_token(combatant_id: i64, x_in_feet: u32) -> Value {
    json!({ "move_token": {
        "combatant_id": combatant_id,
        "position": { "x_in_feet": x_in_feet, "y_in_feet": 0 },
    }})
}

fn line() -> Value {
    json!({ "draw_stroke": { "shape": {
        "kind": "line",
        "color": "#aabbcc",
        "width_in_feet": 1.0,
        "is_filled": false,
        "points": [ { "x_in_feet": 0.0, "y_in_feet": 0.0 }, { "x_in_feet": 20.0, "y_in_feet": 5.5 } ],
    }}})
}
