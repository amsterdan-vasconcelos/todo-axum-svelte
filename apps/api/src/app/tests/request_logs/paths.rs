use super::*;

#[tokio::test]
async fn parameterized_routes_log_patterns_without_resource_ids() {
    let app = test_app().await;
    let id = uuid::Uuid::new_v4().to_string();
    for (method, path, pattern, body, status) in [
        ("GET", format!("/lists/{id}"), "/lists/{id}", "", 404),
        (
            "PUT",
            format!("/tasks/{id}"),
            "/tasks/{id}",
            r#"{"name":"Estudar"}"#,
            404,
        ),
        ("PATCH", format!("/lists/{id}"), "/lists/{id}", "", 405),
    ] {
        let output = LogOutput::default();
        let response = request(&app, method, &path, body)
            .with_subscriber(subscriber(output.clone(), "info"))
            .await;

        assert_eq!(response.status().as_u16(), status);
        let logs = output.text();
        for field in [
            format!("path={pattern}"),
            format!("method={method}"),
            format!("status={status}"),
            "latency_ms=".to_string(),
        ] {
            assert!(
                logs.contains(&field),
                "campo ausente: {field}; logs: {logs}"
            );
        }
        assert!(
            !logs.contains(&id),
            "o ID não deveria ser registrado: {logs}"
        );
    }
}

#[tokio::test]
async fn unknown_paths_use_a_fixed_marker_regardless_of_length() {
    let app = test_app().await;
    for path in [
        "/private-unknown-path".to_string(),
        format!("/{}", "a".repeat(50_000)),
    ] {
        let output = LogOutput::default();
        let response = request(&app, "GET", &path, "")
            .with_subscriber(subscriber(output.clone(), "info"))
            .await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let logs = output.text();
        for field in [
            "method=GET",
            "path=<unmatched>",
            "status=404",
            "latency_ms=",
        ] {
            assert!(logs.contains(field), "campo ausente: {field}; logs: {logs}");
        }
        assert!(!logs.contains(&path));
        assert!(
            logs.len() < 1024,
            "o caminho desconhecido não deveria aumentar o log"
        );
    }
}
