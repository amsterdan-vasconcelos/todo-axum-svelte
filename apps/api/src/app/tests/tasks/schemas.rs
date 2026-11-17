use crate::app::tests::support::{json_body, request, test_app};
use serde_json::{Value, json};

fn assert_nullable_string(schema: &Value) {
    let types = schema["properties"]["description"]["type"]
        .as_array()
        .expect("a descrição deveria declarar os tipos permitidos");

    assert_eq!(types.len(), 2);
    assert!(types.contains(&json!("string")));
    assert!(types.contains(&json!("null")));
}

#[tokio::test]
async fn response_description_is_required_and_nullable() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;
    let schema = &document["components"]["schemas"]["TaskResponse"];
    let required = schema["required"]
        .as_array()
        .expect("o schema deveria declarar campos obrigatórios");

    assert!(required.contains(&json!("description")));
    assert_nullable_string(schema);
}

#[tokio::test]
async fn request_description_remains_optional_and_nullable() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;

    for name in ["CreateTaskRequest", "UpdateTaskRequest"] {
        let schema = &document["components"]["schemas"][name];
        let required = schema["required"]
            .as_array()
            .expect("o schema deveria declarar campos obrigatórios");

        assert!(!required.contains(&json!("description")), "{name}");
        assert_nullable_string(schema);
    }
}

#[tokio::test]
async fn documents_task_creation_and_optional_description() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;
    assert_eq!(
        document["paths"]["/tasks"]["post"]["operationId"],
        "createTask"
    );
    let schema = &document["components"]["schemas"]["CreateTaskRequest"];
    let required = schema["required"]
        .as_array()
        .expect("o schema deveria declarar campos obrigatórios");
    assert!(required.contains(&json!("list_id")));
    assert!(required.contains(&json!("name")));
    assert!(!required.contains(&json!("description")));
}
