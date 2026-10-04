use super::*;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use tower::ServiceExt;

#[tokio::test]
async fn catalogue_covers_exactly_the_40_existing_tools_and_alias_is_not_a_duplicate() {
    let response = public_router::<()>()
        .oneshot(
            Request::builder()
                .uri("/api/v1/tools")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let entries: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), 64_000).await.unwrap()).unwrap();
    let entries = entries.as_array().unwrap();
    assert_eq!(entries.len(), 40);
    let slugs: std::collections::HashSet<_> = entries
        .iter()
        .map(|e| e["slug"].as_str().unwrap())
        .collect();
    assert_eq!(slugs.len(), 40);
    for slug in slugs {
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../frontend/site/tools/{slug}/index.html"))
                .is_file(),
            "{slug}"
        );
    }
}
#[tokio::test]
async fn calculation_endpoint_preserves_exact_amounts_and_alias() {
    for tool in ["btc-satoshi-converter", "btc-to-satoshi"] {
        let response = public_router::<()>()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/v1/tools/{tool}"))
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"value":"0.00000001","unit":"btc"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let value: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 1024).await.unwrap()).unwrap();
        assert_eq!(value["satoshi"], "1");
    }
}
#[tokio::test]
async fn secret_tools_are_rejected_before_json_parsing() {
    let catalog: Value =
        serde_json::from_str(include_str!("../../tools-core/catalog.json")).unwrap();
    for entry in catalog
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["execution"] == "local" || e["execution"] == "education")
    {
        let response = public_router::<()>()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/v1/tools/{}", entry["slug"].as_str().unwrap()))
                    .body(Body::from("private-sentinel-not-json"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("sentinel"));
    }
}
#[tokio::test]
async fn errors_are_small_and_do_not_echo_request_data() {
    for (body, status) in [
        (
            r#"{"value":"private-sentinel","unit":"btc"}"#,
            StatusCode::BAD_REQUEST,
        ),
        ("invalid-private-sentinel", StatusCode::BAD_REQUEST),
    ] {
        let response = public_router::<()>()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/tools/btc-satoshi-converter")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), status);
        assert!(
            !String::from_utf8_lossy(&to_bytes(response.into_body(), 1024).await.unwrap())
                .contains("sentinel")
        );
    }
    let response = public_router::<()>()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/tools/unknown")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
#[tokio::test]
async fn oversized_payloads_fail_before_calculation() {
    let response = public_router::<()>()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/tools/btc-satoshi-converter")
                .header("content-type", "application/json")
                .body(Body::from(
                    " ".repeat(qbitcoin_tools_core::MAX_INPUT_BYTES + 1),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
}
#[test]
fn broadcast_requires_matching_transaction_and_fee_review() {
    use super::service::check_review;
    assert!(check_review(false, "a", 100, None, None).is_ok());
    assert!(check_review(true, "a", 100, Some("a"), Some("100")).is_ok());
    assert!(check_review(true, "a", 100, None, None).is_err());
    assert!(check_review(true, "a", 100, Some("b"), Some("100")).is_err());
    assert!(check_review(true, "a", 100, Some("a"), Some("101")).is_err());
}
