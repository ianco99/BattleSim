use reqwest::{Method, Response};
use serde_json::{Value, json};

use crate::support::{TestRoom, TestServer, TestUser};

const HOMEBREW_PATH: &str = "/homebrew/monsters";

async fn copied_draft(server: &TestServer, edition: &str, name: &str) -> Value {
    let response: Response = server
        .request(
            Method::GET,
            &format!("/compendium/{edition}/monsters/goblin-boss"),
        )
        .send()
        .await
        .unwrap();
    let mut definition: Value = if response.status() == 200 {
        response.json().await.unwrap()
    } else {
        server
            .request(Method::GET, &format!("/compendium/{edition}/monsters/ogre"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    };
    definition["display_name"] = json!(name);
    json!({ "edition": edition, "definition": definition })
}

#[tokio::test]
async fn an_owner_manages_their_homebrew_and_nobody_else_sees_it() {
    let server: TestServer = TestServer::start().await;
    let owner: TestUser = server.register().await;
    let stranger: TestUser = server.register().await;
    let mut draft: Value = copied_draft(&server, "srd-5.1", "  Mud Chief ").await;

    let response: Response = owner
        .send(&server, Method::POST, HOMEBREW_PATH, &draft)
        .await;
    assert_eq!(response.status(), 201);
    let created: Value = response.json().await.unwrap();
    assert_eq!(created["definition"]["display_name"], "Mud Chief");
    let path: String = format!("{HOMEBREW_PATH}/{}", created["id"]);

    draft["definition"]["display_name"] = json!("Mud King");
    draft["definition"]["armor_class"] = json!(19);
    let response: Response = owner.send(&server, Method::PUT, &path, &draft).await;
    assert_eq!(response.status(), 200);
    let listed: Value = owner
        .get(&server, HOMEBREW_PATH)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(listed[0]["monster"]["display_name"], "Mud King");
    assert_eq!(listed[0]["monster"]["armor_class"], 19);

    assert_eq!(stranger.get(&server, &path).await.status(), 404);
    let response: Response = stranger.send(&server, Method::PUT, &path, &draft).await;
    assert_eq!(response.status(), 404);
    let response: Response = stranger
        .request(&server, Method::DELETE, &path)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);
    let response: Response = owner
        .request(&server, Method::DELETE, &path)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 204);
    assert_eq!(owner.get(&server, &path).await.status(), 404);
}

#[tokio::test]
async fn a_homebrew_preview_shows_the_sheet_or_the_problem() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let path: String = format!("{HOMEBREW_PATH}/preview");
    let draft: Value = copied_draft(&server, "srd-5.2", "Mud Chief").await;
    let preview: Value = user
        .send(&server, Method::POST, &path, &draft)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(preview["problem"], Value::Null);
    assert_eq!(preview["sheet"]["name"], "Mud Chief");

    let changes: [(&str, Value, &str); 5] = [
        ("display_name", json!(""), "display name"),
        ("armor_class", json!(4_000_000), "armor_class"),
        (
            "hit_points",
            json!({ "average": 5, "dice": "9000d6" }),
            "9000d6",
        ),
        (
            "multiattack",
            json!([{ "option_names": ["Nothing"], "count": 2 }]),
            "Nothing",
        ),
        (
            "multiattack",
            json!([{ "option_names": ["Nothing"], "count": 500 }]),
            "500",
        ),
    ];
    for (field_name, value, expected_words) in changes {
        let mut wrong_draft: Value = draft.clone();
        wrong_draft["definition"][field_name] = value;
        let preview: Value = user
            .send(&server, Method::POST, &path, &wrong_draft)
            .await
            .json()
            .await
            .unwrap();
        assert_eq!(preview["sheet"], Value::Null);
        let problem: &str = preview["problem"].as_str().unwrap();
        assert!(problem.contains(expected_words), "{problem}");
        let response: Response = user
            .send(&server, Method::POST, HOMEBREW_PATH, &wrong_draft)
            .await;
        assert_eq!(response.status(), 422);
    }
}

#[tokio::test]
async fn a_pasted_stat_block_becomes_a_definition() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let path: String = format!("{HOMEBREW_PATH}/read-text");
    let text: &str = "Mud Chief\nMedium humanoid, any alignment\nArmor Class 14\nHit Points 22 (4d8 + 4)\n\
        Speed 30 ft.\nSTR DEX CON INT WIS CHA\n14 (+2) 12 (+1) 12 (+1) 10 (+0) 10 (+0) 10 (+0)\n\
        Challenge 1 (200 XP)\nActions\n\
        Club. Melee Weapon Attack: +4 to hit, reach 5 ft., one target. Hit: 4 (1d4 + 2) bludgeoning damage.";
    let response: Response = user
        .send(
            &server,
            Method::POST,
            &path,
            &json!({ "edition": "srd-5.1", "text": text }),
        )
        .await;
    assert_eq!(response.status(), 200);
    let reading: Value = response.json().await.unwrap();
    assert_eq!(reading["missing_parts"], json!([]));

    let response: Response = user
        .send(
            &server,
            Method::POST,
            HOMEBREW_PATH,
            &json!({ "edition": "srd-5.1", "definition": reading["definition"] }),
        )
        .await;
    assert_eq!(response.status(), 201);

    let response: Response = user
        .send(
            &server,
            Method::POST,
            &path,
            &json!({ "edition": "srd-5.1", "text": "x".repeat(20_001) }),
        )
        .await;
    assert_eq!(response.status(), 422);
}

#[tokio::test]
async fn written_json_comes_back_with_every_field_filled_in() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let path: String = format!("{HOMEBREW_PATH}/read-json");
    let mut draft: Value = copied_draft(&server, "srd-5.1", "Mud Chief").await;
    draft["definition"]
        .as_object_mut()
        .unwrap()
        .remove("resources");
    let response: Response = user.send(&server, Method::POST, &path, &draft).await;
    assert_eq!(response.status(), 200);
    let definition: Value = response.json().await.unwrap();
    assert_eq!(definition["resources"], json!([]));

    draft["definition"]["wings"] = json!(2);
    let response: Response = user.send(&server, Method::POST, &path, &draft).await;
    assert_eq!(response.status(), 422);
    let body: Value = response.json().await.unwrap();
    assert!(body["message"].as_str().unwrap().contains("wings"));
}

#[tokio::test]
async fn the_dungeon_master_adds_homebrew_monsters_to_a_room() {
    let server: TestServer = TestServer::start().await;
    let mut room: TestRoom = TestRoom::create(&server).await;
    let mut homebrew_monster_ids: Vec<Value> = Vec::new();
    for edition in ["srd-5.1", "srd-5.2"] {
        let draft: Value = copied_draft(&server, edition, "Mud Chief").await;
        let created: Value = room
            .dungeon_master
            .send(&server, Method::POST, HOMEBREW_PATH, &draft)
            .await
            .json()
            .await
            .unwrap();
        homebrew_monster_ids.push(created["id"].clone());
    }

    let request = |homebrew_monster_id: &Value| -> Value {
        json!({ "add_homebrew_monsters": {
            "homebrew_monster_id": homebrew_monster_id,
            "count": 2,
            "side_id": 1,
            "position": null,
            "is_automatic": true,
            "is_concealed": false,
        }})
    };
    room.client
        .request(request(&homebrew_monster_ids[0]))
        .await
        .unwrap();
    assert_eq!(
        room.client.combatant_names(),
        vec!["Mud Chief 1", "Mud Chief 2"]
    );
    let problem: String = room
        .client
        .request(request(&homebrew_monster_ids[1]))
        .await
        .unwrap_err();
    assert!(problem.contains("is made for"), "{problem}");

    let (_, mut player) = room.join(&server, false).await;
    assert_eq!(
        player.request(request(&homebrew_monster_ids[0])).await,
        Err(String::from("Only the DM can do that"))
    );
}
