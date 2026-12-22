use crate::support::{TestServer, TestUser};
use reqwest::{Method, Response};
use serde_json::{Value, json};

fn fighter_draft() -> Value {
    json!({
        "edition": "srd-5.1",
        "choices": {
            "name": "Ser Aldric",
            "species_id": "human",
            "class_id": "fighter",
            "background_id": "acolyte",
            "level": 1,
            "base_ability_scores": {
                "strength": 15, "dexterity": 13, "constitution": 14,
                "intelligence": 8, "wisdom": 12, "charisma": 10
            },
            "skills": ["athletics", "perception"],
            "option_ids": ["fighting-style-defense"],
            "weapon_ids": ["longsword"],
            "armor_id": "chain-mail",
            "has_shield": true
        }
    })
}

#[tokio::test]
async fn the_compendium_lists_every_entry_of_an_edition() {
    let server: TestServer = TestServer::start().await;
    for edition_id in ["srd-5.1", "srd-5.2"] {
        let response: Response = server
            .request(Method::GET, &format!("/compendium/{edition_id}"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        let body: Value = response.json().await.unwrap();
        assert_eq!(body["edition"], edition_id);
        assert_eq!(body["classes"].as_array().unwrap().len(), 12);
        assert!(body["spells"].as_array().unwrap().len() > 300);
    }
    let response: Response = server
        .request(Method::GET, "/compendium/srd-9")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);
}

#[tokio::test]
async fn a_preview_shows_the_sheet_or_the_problem() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let mut draft: Value = fighter_draft();

    let response: Response = user
        .send(&server, Method::POST, "/characters/preview", &draft)
        .await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["problem"], Value::Null);
    assert_eq!(body["sheet"]["stat_block"]["armor_class"], 19);
    assert_eq!(body["allowances"]["class_skill_count"], 2);

    draft["choices"]["skills"] = json!(["arcana", "perception"]);
    let response: Response = user
        .send(&server, Method::POST, "/characters/preview", &draft)
        .await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["sheet"], Value::Null);
    assert!(body["problem"].is_string());
    assert_eq!(body["allowances"]["class_skill_count"], 2);
}

#[tokio::test]
async fn an_owner_manages_their_characters_and_nobody_else_sees_them() {
    let server: TestServer = TestServer::start().await;
    let owner: TestUser = server.register().await;
    let stranger: TestUser = server.register().await;

    let response: Response = owner
        .send(&server, Method::POST, "/characters", &fighter_draft())
        .await;
    assert_eq!(response.status(), 201);
    let created: Value = response.json().await.unwrap();
    let path: String = format!("/characters/{}", created["id"]);

    let listed: Value = owner
        .get(&server, "/characters")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["choices"], created["choices"]);

    let mut renamed_draft: Value = fighter_draft();
    renamed_draft["choices"]["name"] = json!("Dame Aldra");
    assert_eq!(stranger.get(&server, &path).await.status(), 404);
    assert_eq!(
        stranger
            .send(&server, Method::PUT, &path, &renamed_draft)
            .await
            .status(),
        404
    );
    assert_eq!(
        stranger
            .request(&server, Method::DELETE, &path)
            .send()
            .await
            .unwrap()
            .status(),
        404
    );

    let response: Response = owner
        .send(&server, Method::PUT, &path, &renamed_draft)
        .await;
    assert_eq!(response.status(), 200);
    let updated: Value = response.json().await.unwrap();
    assert_eq!(updated["name"], "Dame Aldra");

    let response: Response = owner
        .request(&server, Method::DELETE, &path)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 204);
    assert_eq!(owner.get(&server, &path).await.status(), 404);
}

#[tokio::test]
async fn an_invalid_character_is_not_stored() {
    let server: TestServer = TestServer::start().await;
    let user: TestUser = server.register().await;
    let mut draft: Value = fighter_draft();
    draft["choices"]["armor_id"] = json!("plate-of-the-gods");
    let response: Response = user
        .send(&server, Method::POST, "/characters", &draft)
        .await;
    assert_eq!(response.status(), 422);
    let listed: Value = user.get(&server, "/characters").await.json().await.unwrap();
    assert_eq!(listed, json!([]));
}

#[tokio::test]
async fn characters_need_a_session() {
    let server: TestServer = TestServer::start().await;
    let response: Response = server
        .request(Method::GET, "/characters")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 401);
}
