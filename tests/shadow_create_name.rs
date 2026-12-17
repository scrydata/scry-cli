//! Stubbed failing tests for scry-platform #72 (Spec): `scry shadow create
//! --name` must send the human name to the API's `name` field instead of
//! coercing it into a (possibly fabricated) `shadow_id`.
//!
//! Per the Spec comment on scrydata/scry-platform#72:
//! - `create_request_serializes_name_not_shadow_id`
//! - `name_that_is_uuid_shaped_still_goes_to_name_field`
//! - `create_then_resolve_by_name` (e2e; `#[ignore]`-gated — needs a live cell)
//!
//! These tests must FAIL on current main: `CreateShadowRequest` has no `name`
//! field, and the Create arm coerces `--name` into a random `shadow_id`.
// Test-only helpers: panicking on a setup failure is acceptable in tests
// (the workspace denies these lints for production code; see the standards
// doc's "unless scoped" note and the existing per-item allows in
// src/commands/checkpoints.rs / demo/compose.rs).
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use scry_cli::client::ApiClient;
use scry_cli::commands::shadow::{CreateShadowRequest, ShadowCommand};
use scry_cli::resolve::ShadowRef;

/// Build the create request the way `ShadowCommand::Create` does, so the
/// serialization behavior under test is the real command path, not a copy.
fn create_request_for(command: ShadowCommand) -> CreateShadowRequest {
    match command {
        ShadowCommand::Create {
            source,
            name,
            database,
            username,
            password,
            image,
            ..
        } => CreateShadowRequest {
            source: Some(source),
            name,
            database,
            username,
            password,
            image,
            shadow_id: None,
        },
        _ => unreachable!(),
    }
}

fn create_command(name: Option<&str>) -> ShadowCommand {
    ShadowCommand::Create {
        source: "prod-db".to_string(),
        name: name.map(String::from),
        database: "shadow".to_string(),
        username: "postgres".to_string(),
        password: "postgres".to_string(),
        image: None,
        ttl: None,
    }
}

#[test]
fn create_request_serializes_name_not_shadow_id() {
    let request = create_request_for(create_command(Some("ci-main")));
    let json = serde_json::to_value(&request).expect("serialize");

    assert_eq!(json.get("name").and_then(|v| v.as_str()), Some("ci-main"));
    assert!(
        json.get("shadow_id").is_none(),
        "create request must not carry shadow_id; the server assigns the UUID: {}",
        json
    );
}

#[test]
fn name_that_is_uuid_shaped_still_goes_to_name_field() {
    let request = create_request_for(create_command(Some("550e8400-e29b-41d4-a716-446655440000")));
    let json = serde_json::to_value(&request).expect("serialize");

    assert_eq!(
        json.get("name").and_then(|v| v.as_str()),
        Some("550e8400-e29b-41d4-a716-446655440000")
    );
    assert!(
        json.get("shadow_id").is_none(),
        "a UUID-shaped --name is still a name, never a shadow_id: {}",
        json
    );
}

/// End-to-end: create with `--name`, then resolve `prod-db/ci-main` by name.
/// Needs a live cell (SCRY_E2E_API_URL + SCRY_E2E_API_TOKEN); skipped in CI
/// otherwise, per the standards doc's runner-capability rule.
#[tokio::test]
#[ignore]
async fn create_then_resolve_by_name() {
    let base_url = std::env::var("SCRY_E2E_API_URL")
        .expect("SCRY_E2E_API_URL must be set to run this e2e test");
    let token = std::env::var("SCRY_E2E_API_TOKEN")
        .expect("SCRY_E2E_API_TOKEN must be set to run this e2e test");
    let client = ApiClient::new(base_url, token).expect("client");

    let created: serde_json::Value = futures::executor::block_on(client.post(
        "/api/v1/shadows",
        &create_request_for(create_command(Some("scry-cli-e2e-name-test"))),
    ))
    .expect("create shadow by name");

    let created_id = created
        .get("id")
        .and_then(|v| v.as_str())
        .expect("created shadow has an id");

    let resolved = ShadowRef::parse("prod-db/scry-cli-e2e-name-test")
        .expect("parse ref")
        .resolve(&client)
        .await
        .expect("resolve by name");

    assert_eq!(resolved.to_string(), created_id);
}
