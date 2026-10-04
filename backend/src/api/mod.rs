use crate::{AppState, explorer, security, tools};
use axum::{Json, Router, extract::State, http::StatusCode, middleware, routing::get};
use serde::Serialize;
use std::time::Duration;

#[derive(Serialize)]
struct Status {
    status: &'static str,
}

fn liveness_router<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route(
            "/api/v1/health",
            get(|| async { Json(Status { status: "ok" }) }),
        )
        .fallback(|| async {
            (
                StatusCode::NOT_FOUND,
                Json(Status {
                    status: "not_found",
                }),
            )
        })
        .method_not_allowed_fallback(|| async {
            (
                StatusCode::METHOD_NOT_ALLOWED,
                Json(Status {
                    status: "method_not_allowed",
                }),
            )
        })
}

pub fn router(state: AppState) -> Router {
    liveness_router::<AppState>()
        .route("/api/v1/ready", get(ready))
        .merge(explorer::router())
        .merge(tools::router())
        .layer(axum::Extension(state.cache.clone()))
        .layer(middleware::from_fn(security::response_headers))
        .with_state(state)
}

async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Status>) {
    let checks = async {
        let mut cache = state.cache.clone();
        let ping = redis::cmd("PING");
        let (database, cache) = tokio::join!(
            sqlx::query("SELECT 1").execute(&state.db),
            ping.query_async::<String>(&mut cache),
        );
        database.is_ok() && cache.is_ok_and(|reply| reply == "PONG")
    };
    if tokio::time::timeout(Duration::from_secs(2), checks).await == Ok(true) {
        (StatusCode::OK, Json(Status { status: "ready" }))
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(Status {
                status: "unavailable",
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    // The liveness routes must remain usable without external services.
    fn app() -> Router {
        liveness_router::<()>().layer(middleware::from_fn(security::response_headers))
    }

    #[tokio::test]
    async fn health_has_minimal_json_and_safe_headers() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "application/json");
        assert_eq!(response.headers()["cache-control"], "no-store");
        assert_eq!(response.headers()["x-content-type-options"], "nosniff");
        assert_eq!(
            &to_bytes(response.into_body(), 128).await.unwrap()[..],
            br#"{"status":"ok"}"#
        );
    }

    #[tokio::test]
    async fn health_head_has_no_body() {
        let response = app()
            .oneshot(
                Request::builder()
                    .method("HEAD")
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            to_bytes(response.into_body(), 128)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn unsupported_method_returns_json_error() {
        let response = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(
            &to_bytes(response.into_body(), 128).await.unwrap()[..],
            br#"{"status":"method_not_allowed"}"#
        );
    }

    #[tokio::test]
    async fn unknown_route_does_not_echo_request_details() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/unknown?input=private")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            &to_bytes(response.into_body(), 128).await.unwrap()[..],
            br#"{"status":"not_found"}"#
        );
    }
}
