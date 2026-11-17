use crate::app::tests::support::{json_body, request, test_app};
use axum::http::StatusCode;
#[tokio::test]
async fn openapi_includes_all_list_operations() {
    let app = test_app().await;
    let response = request(&app, "GET", "/openapi.json", "").await;
    assert_eq!(response.status(), StatusCode::OK);
    let document = json_body(response).await;

    assert_eq!(
        document["components"]["schemas"]["ListResponse"]["properties"]["id"]["format"],
        "uuid"
    );
    assert_eq!(
        document["paths"]["/lists"]["post"]["responses"]["400"]["content"]["application/json"]["schema"]
            ["$ref"],
        "#/components/schemas/ErrorResponse"
    );
    assert_eq!(
        document["components"]["schemas"]["ErrorResponse"]["properties"]["code"]["$ref"],
        "#/components/schemas/ErrorCode"
    );

    for (path, methods) in [
        ("/lists", &["get", "post"][..]),
        ("/lists/{id}", &["get", "put", "delete"][..]),
    ] {
        for method in methods {
            assert!(
                document["paths"][path][method].is_object(),
                "missing {method} {path}"
            );
        }
    }
}
