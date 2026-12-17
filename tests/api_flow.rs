use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use securetask_api::{routes, state::AppState};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

fn test_state(pool: PgPool) -> AppState {
    AppState::new(
        pool,
        "test-secret-with-more-than-thirty-two-bytes".to_string(),
        15,
    )
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("response body should be readable");

    serde_json::from_slice(&bytes).expect("response body should contain valid JSON")
}

async fn post_json(
    app: &axum::Router,
    uri: &str,
    body: Value,
    bearer: Option<&str>,
) -> axum::response::Response {
    let mut builder = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");

    if let Some(token) = bearer {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }

    app.clone()
        .oneshot(builder.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap()
}

async fn login(app: &axum::Router, email: &str) -> String {
    let response = post_json(
        app,
        "/api/v1/auth/login",
        json!({
            "email": email,
            "password": "RustSeguro123"
        }),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    json_body(response).await["access_token"]
        .as_str()
        .expect("login should return access_token")
        .to_string()
}

#[sqlx::test(migrations = "./migrations")]
async fn complete_authenticated_task_flow(pool: PgPool) {
    let app = routes::router(test_state(pool));

    let register = post_json(
        &app,
        "/api/v1/auth/register",
        json!({
            "name": "Diogo",
            "email": "diogo@example.com",
            "password": "RustSeguro123"
        }),
        None,
    )
    .await;

    assert_eq!(register.status(), StatusCode::CREATED);

    let token = login(&app, "diogo@example.com").await;

    let create_task = post_json(
        &app,
        "/api/v1/tasks",
        json!({
            "title": "Review ownership",
            "description": "Prepare notes for the Rust interview"
        }),
        Some(&token),
    )
    .await;

    assert_eq!(create_task.status(), StatusCode::CREATED);
    let task = json_body(create_task).await;
    let task_id = task["id"].as_str().unwrap();

    let get_task = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/tasks/{task_id}"))
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(get_task.status(), StatusCode::OK);

    let second_register = post_json(
        &app,
        "/api/v1/auth/register",
        json!({
            "name": "Other User",
            "email": "other@example.com",
            "password": "RustSeguro123"
        }),
        None,
    )
    .await;

    assert_eq!(second_register.status(), StatusCode::CREATED);
    let second_token = login(&app, "other@example.com").await;

    let forbidden_read = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/tasks/{task_id}"))
                .header(
                    header::AUTHORIZATION,
                    format!("Bearer {second_token}"),
                )
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(forbidden_read.status(), StatusCode::NOT_FOUND);

    // Neither writes nor deletes by a different account may modify this task.
    let uri = format!("/api/v1/tasks/{task_id}");
    for (method, body) in [
        ("PATCH", Body::from(r#"{"title":"unauthorized change"}"#)),
        ("DELETE", Body::empty()),
    ] {
        let response = app.clone().oneshot(
            Request::builder()
                .method(method)
                .uri(uri.as_str())
                .header(header::AUTHORIZATION, format!("Bearer {second_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(body)
                .unwrap(),
        ).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    let other_list = app.clone().oneshot(
        Request::builder()
            .uri("/api/v1/tasks")
            .header(header::AUTHORIZATION, format!("Bearer {second_token}"))
            .body(Body::empty())
            .unwrap(),
    ).await.unwrap();
    assert_eq!(other_list.status(), StatusCode::OK);
    assert_eq!(json_body(other_list).await, json!([]));

    let owner_read = app.clone().oneshot(
        Request::builder()
            .uri(uri.as_str())
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
    ).await.unwrap();
    assert_eq!(owner_read.status(), StatusCode::OK);
    assert_eq!(json_body(owner_read).await["title"], "Review ownership");

    let clear = app.clone().oneshot(
        Request::builder()
            .method("PATCH")
            .uri(uri.as_str())
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"description":null}"#))
            .unwrap(),
    ).await.unwrap();
    assert_eq!(clear.status(), StatusCode::OK);
    let cleared = json_body(clear).await;
    assert!(cleared["description"].is_null());
    assert_eq!(cleared["title"], "Review ownership");

    let deleted = app.clone().oneshot(
        Request::builder()
            .method("DELETE")
            .uri(uri.as_str())
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
    ).await.unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

    let missing = app.clone().oneshot(
        Request::builder()
            .uri(uri.as_str())
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
    ).await.unwrap();
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn protected_routes_reject_missing_and_invalid_credentials_without_db() {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://test:test@127.0.0.1/test")
        .unwrap();
    let app = routes::router(test_state(pool));
    for (method, uri) in [
        ("GET", "/api/v1/users/me"),
        ("GET", "/api/v1/tasks"),
        ("POST", "/api/v1/tasks"),
        ("PATCH", "/api/v1/tasks/00000000-0000-0000-0000-000000000001"),
        ("DELETE", "/api/v1/tasks/00000000-0000-0000-0000-000000000001"),
    ] {
        for credential in [None, Some("Bearer invalid")] {
            let mut request = Request::builder()
                .method(method)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json");
            if let Some(value) = credential {
                request = request.header(header::AUTHORIZATION, value);
            }
            let response = app.clone().oneshot(
                request.body(Body::from("{}")).unwrap(),
            ).await.unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
    }
}
