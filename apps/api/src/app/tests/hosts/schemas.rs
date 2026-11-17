use crate::app::tests::support::{json_body, request, test_app};
use serde_json::json;

#[tokio::test]
async fn all_operations_document_host_rejections() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;
    for (path, methods) in [
        ("/lists", &["get", "post"][..]),
        ("/lists/{id}", &["get", "put", "delete"][..]),
        ("/tasks", &["post"][..]),
        ("/tasks/{id}", &["put", "delete"][..]),
        ("/lists/{id}/tasks", &["get"][..]),
    ] {
        for method in methods {
            for status in ["400", "403"] {
                assert_eq!(
                    document["paths"][path][method]["responses"][status]["content"]["application/json"]
                        ["schema"]["$ref"],
                    "#/components/schemas/ErrorResponse",
                    "{method} {path} deveria documentar {status}"
                );
            }
        }
    }
    let codes = document["components"]["schemas"]["ErrorCode"]["enum"]
        .as_array()
        .expect("os códigos deveriam ser documentados");
    for code in ["invalid_host", "host_not_allowed"] {
        assert!(codes.contains(&json!(code)), "código ausente: {code}");
    }
}
