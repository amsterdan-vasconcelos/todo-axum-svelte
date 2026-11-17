use crate::app::tests::support::{json_body, request, test_app};
use axum::http::StatusCode;

#[tokio::test]
async fn rejects_invalid_queries_with_json_errors_before_handlers() {
    let app = test_app().await;
    let missing = uuid::Uuid::new_v4();
    for path in ["/lists".to_string(), format!("/lists/{missing}/tasks")] {
        for query in [
            "limit=0",
            "limit=101",
            "limit=-1",
            "limit=abc",
            "limit=4294967296",
            "offset=-1",
            "offset=4294967296",
            "offset=abc",
            "offset=1.5",
            "limit=",
            "offset=",
            "limit=1&limit=2",
            "offset=1&offset=2",
            "skip=1",
        ] {
            let uri = format!("{path}?{query}");
            let response = request(&app, "GET", &uri, "").await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{uri}");
            assert_eq!(json_body(response).await["code"], "invalid_request");
        }
    }
}
