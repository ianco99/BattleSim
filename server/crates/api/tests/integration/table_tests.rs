use reqwest::{Method, Response};
use serde_json::{Value, json};

use crate::support::{RoomClient, TestRoom, TestServer, TestUser, fighter_draft};

#[tokio::test]
async fn players_see_a_monster_without_its_numbers() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.add_monsters("ogre", 2, 1).await;
    player
        .wait_until(|client: &RoomClient| client.log_text().contains("Ogre 2 joins"))
        .await;

    assert_eq!(room.client.combatant_names(), vec!["Ogre 1", "Ogre 2"]);
    assert_eq!(
        room.client.combatant("Ogre 1")["health"],
        json!({ "exact": { "current": 59, "maximum": 59, "temporary": 0 } })
    );
    assert_eq!(room.client.sheets.as_array().unwrap().len(), 2);
    assert!(room.client.log_text().contains("59 HP"));

    player
        .wait_until(|client: &RoomClient| !client.table["combatants"][1].is_null())
        .await;
    assert_eq!(player.combatant("Ogre 1")["health"], "unharmed");
    assert!(player.combatant("Ogre 1")["private"].is_null());
    assert_eq!(player.sheets.as_array().unwrap().len(), 0);
    assert!(!player.log_text().contains("HP"));
    assert!(player.room["invite_code"].is_null());
}

#[tokio::test]
async fn a_concealed_combatant_leaves_no_trace_for_players() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.client
        .request(TestRoom::monsters("wolf", 1, 1, true))
        .await
        .unwrap();
    room.add_monsters("ogre", 1, 0).await;
    room.client.request(json!("start_battle")).await.unwrap();
    player
        .wait_until(|client: &RoomClient| client.table["phase"] == "in_progress")
        .await;
    assert_eq!(player.combatant_names(), vec!["Ogre"]);
    assert_eq!(player.table["turn_order"].as_array().unwrap().len(), 1);
    assert!(!player.log_text().contains("Wolf"));
    assert!(room.client.log_text().contains("Wolf"));

    let wolf_id: i64 = room.client.combatant_id("Wolf");
    room.client
        .request(json!({ "set_concealed": { "combatant_id": wolf_id, "is_concealed": false } }))
        .await
        .unwrap();
    player
        .wait_until(|client: &RoomClient| client.combatant_names().len() == 2)
        .await;
}

#[tokio::test]
async fn players_only_control_what_the_dungeon_master_gave_them() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    let (_, mut spectator) = room.join(&server, true).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 1, 1).await;

    for request in [
        json!("start_battle"),
        json!("clear_strokes"),
        TestRoom::monsters("wolf", 1, 0, false),
        json!({ "command_battle": { "command": "end_battle" } }),
        json!("undo"),
        json!("redo"),
        json!({ "go_back_to_step": { "step_number": 0 } }),
        json!({ "set_controller": { "combatant_id": 0, "controller": "automatic" } }),
    ] {
        assert_eq!(
            player.request(request).await,
            Err(String::from("Only the DM can do that"))
        );
    }

    room.give_to(
        "Ogre",
        json!({ "player": { "user_id": player.member["user_id"] } }),
    )
    .await;
    room.client.request(json!("start_battle")).await.unwrap();
    room.client
        .request(json!({ "command_battle": { "command": { "set_turn_order": {
            "turn_order": [ { "combatant_ids": [0] }, { "combatant_ids": [1] } ]
        }}}}))
        .await
        .unwrap();
    room.client
        .wait_until(|client: &RoomClient| client.table["phase"] == "in_progress")
        .await;
    if room.client.table["active_turns"][0]["combatant_id"] == json!(1) {
        room.client.request(end_turn(1)).await.unwrap();
    }

    assert_eq!(
        player.request(end_turn(1)).await,
        Err(String::from("You do not control Wolf"))
    );
    assert_eq!(
        spectator.request(end_turn(0)).await,
        Err(String::from("You do not control Ogre"))
    );
    player.request(end_turn(0)).await.unwrap();
}

#[tokio::test]
async fn a_player_claims_a_combatant_once_claiming_is_on() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    let (_, mut spectator) = room.join(&server, true).await;
    room.add_monsters("wolf", 1, 0).await;
    let claim: Value =
        json!({ "request_claim": { "subject": { "combatant": { "combatant_id": 0 } } } });

    assert_eq!(
        player.request(claim.clone()).await,
        Err(String::from("Claiming is turned off"))
    );
    room.client
        .request(json!({ "set_claiming": { "is_enabled": true } }))
        .await
        .unwrap();
    assert_eq!(
        spectator.request(claim.clone()).await,
        Err(String::from("Only a player can do that"))
    );
    player.request(claim.clone()).await.unwrap();
    assert_eq!(
        player.request(claim).await,
        Err(String::from("You already asked for Wolf"))
    );

    room.client
        .wait_until(|client: &RoomClient| !client.table["claim_requests"][0].is_null())
        .await;
    let claim_id: Value = room.client.table["claim_requests"][0]["claim_id"].clone();
    room.client
        .request(json!({ "answer_claim": { "claim_id": claim_id, "is_approved": true } }))
        .await
        .unwrap();
    let user_id: Value = player.member["user_id"].clone();
    player
        .wait_until(|client: &RoomClient| {
            client.combatant("Wolf")["controller"] == json!({ "player": { "user_id": user_id } })
        })
        .await;
    player
        .wait_until(|client: &RoomClient| client.sheets.as_array().unwrap().len() == 1)
        .await;

    player
        .request(json!({ "release_combatant": { "combatant_id": 0 } }))
        .await
        .unwrap();
    player
        .wait_until(|client: &RoomClient| {
            client.combatant("Wolf")["controller"] == "dungeon_master"
        })
        .await;
}

#[tokio::test]
async fn a_player_brings_an_own_character() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (user, mut player) = room.join(&server, false).await;
    let character_id: Value = create_fighter(&server, &user).await;
    room.client
        .request(json!({ "set_claiming": { "is_enabled": true } }))
        .await
        .unwrap();
    player
        .request(json!({ "request_claim": {
            "subject": { "character": { "character_id": character_id } }
        }}))
        .await
        .unwrap();
    room.client
        .wait_until(|client: &RoomClient| !client.table["claim_requests"][0].is_null())
        .await;
    assert_eq!(
        room.client.table["claim_requests"][0]["subject_name"],
        "Ser Aldric"
    );
    let claim_id: Value = room.client.table["claim_requests"][0]["claim_id"].clone();
    room.client
        .request(json!({ "answer_claim": { "claim_id": claim_id, "is_approved": true } }))
        .await
        .unwrap();
    room.client
        .wait_until(|client: &RoomClient| client.combatant_names() == vec!["Ser Aldric"])
        .await;
    assert_eq!(
        room.client.combatant("Ser Aldric")["controller"],
        json!({ "player": { "user_id": player.member["user_id"] } })
    );

    let stranger_request: Value = json!({ "add_character": { "character_id": character_id, "side_id": 0, "position": null } });
    assert_eq!(
        room.client.request(stranger_request).await,
        Err(String::from("That creature could not be read"))
    );
}

#[tokio::test]
async fn undoing_steps_brings_back_the_state_before_them() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.add_monsters("ogre", 1, 0).await;
    room.client.request(damage(0, 20)).await.unwrap();
    room.client.request(damage(0, 9)).await.unwrap();
    assert_eq!(
        room.client.combatant("Ogre")["health"]["exact"]["current"],
        30
    );

    room.client
        .request(json!({ "go_back_to_step": { "step_number": 1 } }))
        .await
        .unwrap();
    assert_eq!(
        room.client.combatant("Ogre")["health"]["exact"]["current"],
        59
    );
    assert_eq!(room.client.log.len(), 1);
    player
        .wait_until(|client: &RoomClient| client.log.len() == 1)
        .await;

    room.client.request(json!("undo")).await.unwrap();
    assert_eq!(
        room.client.combatant("Ogre")["health"]["exact"]["current"],
        30
    );
    for _ in 0..3 {
        room.client.request(json!("undo")).await.unwrap();
    }
    assert!(room.client.combatant_names().is_empty());
    assert_eq!(
        room.client.request(json!("undo")).await,
        Err(String::from("There is nothing to undo"))
    );
}

#[tokio::test]
async fn a_restarted_server_continues_the_same_battle() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 2, 1).await;
    room.client.request(json!("start_battle")).await.unwrap();
    room.client.request(damage(0, 20)).await.unwrap();
    room.client
        .request(json!({ "draw_stroke": { "shape": wall() } }))
        .await
        .unwrap();

    let restarted_server: TestServer = TestServer::start().await;
    let mut client: RoomClient =
        RoomClient::connect(&restarted_server, &room.dungeon_master, room.id).await;
    assert_eq!(client.table["combatants"], room.client.table["combatants"]);
    assert_eq!(client.table["turn_order"], room.client.table["turn_order"]);
    assert_eq!(client.log, room.client.log);
    assert_eq!(client.strokes.len(), 1);
    let active_combatant_id: i64 = client.table["active_turns"][0]["combatant_id"]
        .as_i64()
        .unwrap();
    client.request(end_turn(active_combatant_id)).await.unwrap();
}

#[tokio::test]
async fn a_client_that_reconnects_only_gets_the_new_lines() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    let known_log: Value = json!({
        "version": room.client.log_version,
        "next_sequence": room.client.next_sequence,
    });
    room.client.request(damage(0, 20)).await.unwrap();

    let continued: RoomClient =
        RoomClient::connect_knowing(&server, &room.dungeon_master, room.id, known_log.clone())
            .await;
    assert_eq!(continued.log.len(), 1);
    assert!(continued.log_text().contains("20"));

    room.client.request(json!("undo")).await.unwrap();
    let restarted: RoomClient =
        RoomClient::connect_knowing(&server, &room.dungeon_master, room.id, known_log).await;
    assert!(restarted.log_text().contains("joins"));
}

#[tokio::test]
async fn automatic_combatants_fight_until_the_battle_ends() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("zombie", 1, 1).await;
    room.give_to("Ogre", json!("automatic")).await;
    room.give_to("Zombie", json!("automatic")).await;
    let zombie_id: i64 = room.client.combatant_id("Zombie");
    room.client
        .request(
            json!({ "command_battle": { "command": { "place_combatant": {
                "combatant_id": zombie_id,
                "position": { "x_in_feet": 40, "y_in_feet": 40 },
            }}}}),
        )
        .await
        .unwrap();
    room.client.request(json!("start_battle")).await.unwrap();
    room.client
        .wait_until(|client: &RoomClient| client.log_text().contains("attacks"))
        .await;

    room.client.request(json!("undo")).await.unwrap();
    assert_eq!(room.client.table["is_automatic_play_paused"], true);
}

#[tokio::test]
async fn an_automatic_legendary_monster_acts_when_the_dungeon_master_ends_a_turn() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("adult-red-dragon", 1, 1).await;
    room.add_monsters("tarrasque", 1, 0).await;
    room.give_to("Adult Red Dragon", json!("automatic")).await;
    let tarrasque_id: i64 = room.client.combatant_id("Tarrasque");
    for (name, x_in_feet) in [("Adult Red Dragon", 20), ("Tarrasque", 40)] {
        let combatant_id: i64 = room.client.combatant_id(name);
        room.client
            .command(json!({ "place_combatant": {
                "combatant_id": combatant_id,
                "position": { "x_in_feet": x_in_feet, "y_in_feet": 20 },
            }}))
            .await
            .unwrap();
    }
    room.client.request(json!("start_battle")).await.unwrap();
    room.client
        .wait_until(|client: &RoomClient| {
            client.table["active_turns"][0]["combatant_id"] == tarrasque_id
        })
        .await;
    room.client.request(end_turn(tarrasque_id)).await.unwrap();
    let log_text: String = room.client.log_text();
    assert!(
        log_text.contains("uses Tail Attack") || log_text.contains("uses Wing Attack"),
        "{log_text}"
    );
}

#[tokio::test]
async fn a_smaller_battlefield_moves_everyone_inside() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("wolf", 3, 1).await;
    room.client
        .request(json!({ "set_battlefield": { "battlefield": {
            "grid": { "columns": 5, "rows": 5 }
        }}}))
        .await
        .unwrap();
    for combatant in room.client.table["combatants"].as_array().unwrap() {
        assert!(combatant["position"]["x_in_feet"].as_i64().unwrap() < 25);
        assert!(combatant["position"]["y_in_feet"].as_i64().unwrap() < 25);
    }
    assert_eq!(
        room.client
            .request(json!({ "set_battlefield": { "battlefield": {
                "grid": { "columns": 900, "rows": 5 }
            }}}))
            .await,
        Err(String::from("A battlefield measures 20 to 600 ft per side"))
    );
}

#[tokio::test]
async fn a_preview_changes_nothing() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("ogre", 1, 0).await;
    room.add_monsters("wolf", 1, 1).await;
    room.client.request(json!("start_battle")).await.unwrap();
    let active_id: Value = room.client.table["active_turns"][0]["combatant_id"].clone();
    let position: Value = room.client.table["combatants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|combatant: &&Value| combatant["id"] == active_id)
        .unwrap()["position"]
        .clone();
    let destination: Value = json!({
        "x_in_feet": position["x_in_feet"].as_i64().unwrap() + 10,
        "y_in_feet": position["y_in_feet"],
    });
    let line_count: usize = room.client.log.len();
    let preview: Value = room
        .client
        .preview(json!({ "move": { "combatant_id": active_id, "waypoints": [destination] } }))
        .await;
    assert_eq!(preview["movement_cost_in_feet"], 10);
    assert!(preview["problem"].is_null());
    assert_eq!(room.client.log.len(), line_count);
}

#[tokio::test]
async fn a_lasting_area_is_shown_unless_it_gives_a_concealed_caster_away() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.add_monsters("priest", 1, 1).await;
    room.add_monsters("ogre", 1, 0).await;
    room.client.request(json!("start_battle")).await.unwrap();
    let priest_id: i64 = room.client.combatant_id("Priest");
    let ogre_id: i64 = room.client.combatant_id("Ogre");
    if room.client.table["active_turns"][0]["combatant_id"] == ogre_id {
        room.client.request(end_turn(ogre_id)).await.unwrap();
    }
    let spells: &Vec<Value> = room.client.sheets.as_array().unwrap()[0]["stat_block"]["spells"]
        .as_array()
        .unwrap();
    let spell_index: Value = spells
        .iter()
        .find(|spell: &&Value| spell["spell_id"] == "spirit-guardians")
        .unwrap()["spell_index"]
        .clone();
    room.client
        .request(json!({ "submit_intent": { "intent": { "cast_spell": {
            "caster_id": priest_id,
            "spell_index": spell_index,
            "casting_level": 3,
            "aim": "oneself",
        }}}}))
        .await
        .unwrap();
    let area: Value = room.client.table["areas"][0].clone();
    assert_eq!(area["name"], "Spirit Guardians");
    assert_eq!(area["source_combatant_id"], priest_id);
    assert_eq!(
        area["placement"]["around_source"]["source_space"]["side_in_feet"],
        5
    );
    player
        .wait_until(|client: &RoomClient| client.table["areas"][0] == area)
        .await;

    room.client
        .request(json!({ "set_concealed": { "combatant_id": priest_id, "is_concealed": true } }))
        .await
        .unwrap();
    player
        .wait_until(|client: &RoomClient| client.table["areas"] == json!([]))
        .await;
    assert_eq!(room.client.table["areas"][0], area);

    let end_area: Value = json!({ "command_battle": { "command": { "end_area": {
        "area_id": area["id"],
    }}}});
    room.client.request(end_area.clone()).await.unwrap();
    assert_eq!(room.client.table["areas"], json!([]));
    assert!(room.client.request(end_area).await.is_err());
}

fn end_turn(combatant_id: i64) -> Value {
    json!({ "submit_intent": { "intent": { "end_turn": { "combatant_id": combatant_id } } } })
}

fn damage(combatant_id: i64, amount: u32) -> Value {
    json!({ "command_battle": { "command": { "deal_damage": {
        "combatant_id": combatant_id,
        "amount": amount,
        "damage_type": "fire",
    }}}})
}

fn wall() -> Value {
    json!({
        "kind": "line",
        "color": "#aabbcc",
        "width_in_feet": 1.0,
        "is_filled": false,
        "points": [ { "x_in_feet": 0.0, "y_in_feet": 0.0 }, { "x_in_feet": 20.0, "y_in_feet": 5.5 } ],
    })
}

async fn create_fighter(server: &TestServer, user: &TestUser) -> Value {
    let response: Response = user
        .send(server, Method::POST, "/characters", &fighter_draft())
        .await;
    assert_eq!(response.status(), 201);
    let character: Value = response.json().await.unwrap();
    character["id"].clone()
}

#[tokio::test]
async fn a_spell_that_can_act_again_is_offered_to_its_caster() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    room.add_monsters("cult-fanatic", 1, 1).await;
    room.add_monsters("ogre", 1, 0).await;
    room.client.request(json!("start_battle")).await.unwrap();
    let fanatic_id: i64 = room.client.combatant_id("Cult Fanatic");
    let ogre_id: i64 = room.client.combatant_id("Ogre");
    let spells: &Vec<Value> = room.client.sheets.as_array().unwrap()[0]["stat_block"]["spells"]
        .as_array()
        .unwrap();
    let spell: Value = spells
        .iter()
        .find(|spell: &&Value| spell["spell_id"] == "spiritual-weapon")
        .unwrap()
        .clone();
    assert_eq!(spell["repeat"]["cost"], "bonus_action");
    let aim: Value = json!({ "creatures": { "target_ids": [ogre_id] } });
    room.client
        .command(json!({ "act_freely": { "intent": { "cast_spell": {
            "caster_id": fanatic_id,
            "spell_index": spell["spell_index"],
            "casting_level": 2,
            "aim": aim,
        }}}}))
        .await
        .unwrap();

    let repeatable_spells: &Value =
        &room.client.combatant("Cult Fanatic")["private"]["repeatable_spells"];
    assert_eq!(repeatable_spells[0]["spell_index"], spell["spell_index"]);
    assert_eq!(repeatable_spells[0]["casting_level"], 2);
    let preview: Value = room
        .client
        .preview_as(
            json!({ "spell_repeat": {
                "combatant_id": fanatic_id,
                "spell_index": spell["spell_index"],
                "aim": aim,
            }}),
            true,
        )
        .await;
    assert_eq!(preview["target_ids"], json!([ogre_id]), "{preview}");
}

#[tokio::test]
async fn only_the_dungeon_master_learns_how_an_enemy_could_react() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let (_, mut player) = room.join(&server, false).await;
    room.add_monsters("mage", 1, 1).await;
    room.add_monsters("ogre", 1, 0).await;
    room.client.request(json!("start_battle")).await.unwrap();
    let mage_id: i64 = room.client.combatant_id("Mage");
    let ogre_id: i64 = room.client.combatant_id("Ogre");
    while room.client.table["decision"].is_null() {
        room.client
            .command(json!({ "act_freely": { "intent": { "attack": {
                "attacker_id": ogre_id,
                "target_id": mage_id,
                "attack_index": 0,
            }}}}))
            .await
            .unwrap();
    }

    let interrupted_line: Value = room.client.table["decision"]["interrupted_line"].clone();
    let interrupted_text: &str = interrupted_line.as_str().unwrap();
    assert!(
        interrupted_text.starts_with("Ogre attacks Mage with Greatclub"),
        "{interrupted_text}"
    );
    assert!(interrupted_text.ends_with("hit"), "{interrupted_text}");
    assert!(
        room.client
            .log_text()
            .contains("Mage can react with Shield")
    );

    player
        .wait_until(|client: &RoomClient| !client.table["decision"].is_null())
        .await;
    assert_eq!(player.table["decision"]["offers"], json!([]));
    assert_eq!(
        player.table["decision"]["interrupted_line"],
        interrupted_line
    );
    room.client
        .request(json!({ "submit_intent": { "intent": { "decline_reaction": {
            "combatant_id": mage_id,
        }}}}))
        .await
        .unwrap();
    player
        .wait_until(|client: &RoomClient| client.table["decision"].is_null())
        .await;
    assert!(player.log_text().contains("Ogre attacks Mage"));
    assert!(!player.log_text().contains("react"));
}
