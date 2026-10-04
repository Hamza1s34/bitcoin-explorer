//! Public calculations and explicitly authorized broadcast. No wallet secrets.

mod service;

use crate::{AppState, explorer};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Request},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};

pub(crate) struct ToolError(pub &'static str);
impl IntoResponse for ToolError {
    fn into_response(self) -> Response {
        let status = match self.0 {
            "unsupported_tool" => StatusCode::NOT_FOUND,
            "local_only_tool" => StatusCode::UNPROCESSABLE_ENTITY,
            "input_too_large" => StatusCode::PAYLOAD_TOO_LARGE,
            "calculation_unavailable" => StatusCode::SERVICE_UNAVAILABLE,
            _ => StatusCode::BAD_REQUEST,
        };
        (status, Json(json!({"status":self.0}))).into_response()
    }
}

fn public_router<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route(
            "/api/v1/tools",
            get(|| async {
                Json(
                    serde_json::from_str::<Value>(include_str!("../../tools-core/catalog.json"))
                        .expect("validated tool catalog"),
                )
            }),
        )
        .route("/api/v1/tools/{tool}", post(calculate))
        .route_layer(middleware::from_fn(public_guard))
        .layer(DefaultBodyLimit::max(qbitcoin_tools_core::MAX_INPUT_BYTES))
}

async fn public_guard(request: Request, next: Next) -> Response {
    if let Some(tool) = request.uri().path().strip_prefix("/api/v1/tools/")
        && !qbitcoin_tools_core::PUBLIC_TOOLS.contains(&tool)
        && tool != "btc-to-satoshi"
    {
        let local = serde_json::from_str::<Value>(include_str!("../../tools-core/catalog.json"))
            .expect("validated tool catalog");
        return ToolError(
            if local
                .as_array()
                .is_some_and(|list| list.iter().any(|item| item["slug"] == tool))
            {
                "local_only_tool"
            } else {
                "unsupported_tool"
            },
        )
        .into_response();
    }
    next.run(request).await
}

async fn calculate(
    Path(tool): Path<String>,
    body: Result<Json<Value>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<Value>, ToolError> {
    let Json(value) = body.map_err(|e| {
        ToolError(if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            "input_too_large"
        } else {
            "invalid_input"
        })
    })?;
    tokio::task::spawn_blocking(move || qbitcoin_tools_core::calculate(&tool, value))
        .await
        .map_err(|_| ToolError("calculation_unavailable"))?
        .map(Json)
        .map_err(ToolError)
}

pub fn router() -> Router<AppState> {
    public_router()
        .merge(service::router())
        // Share the existing Redis-backed quota with explorer requests.
        .route_layer(middleware::from_fn(explorer::rate_limit))
}

#[cfg(test)]
mod tests;
