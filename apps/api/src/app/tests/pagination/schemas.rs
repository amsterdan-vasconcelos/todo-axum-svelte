use crate::app::tests::support::{json_body, request, test_app};

#[tokio::test]
async fn documents_query_limits_and_typed_page_responses() {
    let app = test_app().await;
    let doc = json_body(request(&app, "GET", "/openapi.json", "").await).await;
    for (path, item_schema) in [
        ("/lists", "ListResponse"),
        ("/lists/{id}/tasks", "TaskResponse"),
    ] {
        let operation = &doc["paths"][path]["get"];
        let parameters = operation["parameters"]
            .as_array()
            .expect("os parâmetros deveriam existir");
        for (name, min, max, default) in
            [("limit", 1, 100u64, 50), ("offset", 0, u32::MAX as u64, 0)]
        {
            let param = parameters
                .iter()
                .find(|p| p["name"] == name)
                .expect("o parâmetro deveria existir");
            assert_eq!(param["in"], "query");
            assert_eq!(param["required"], false, "{path}: {name} deve ser opcional");
            assert_eq!(param["schema"]["minimum"], min);
            assert_eq!(param["schema"]["maximum"], max);
            assert_eq!(param["schema"]["default"], default);
        }
        let reference =
            operation["responses"]["200"]["content"]["application/json"]["schema"]["$ref"]
                .as_str()
                .expect("a resposta deveria ter schema próprio");
        let name = reference
            .strip_prefix("#/components/schemas/")
            .expect("a referência deveria ser local");
        let schema = &doc["components"]["schemas"][name];
        assert_eq!(schema["properties"]["items"]["type"], "array");
        let item = &schema["properties"]["items"]["items"];
        let expected = &doc["components"]["schemas"][item_schema];
        assert!(expected.is_object());
        if let Some(reference) = item["$ref"].as_str() {
            assert_eq!(reference, format!("#/components/schemas/{item_schema}"));
        } else {
            assert_eq!(item, expected);
        }
        assert_eq!(
            schema["properties"]["pagination"]["$ref"],
            "#/components/schemas/PaginationResponse"
        );
        assert!(operation["responses"]["400"].is_object());
    }
}
