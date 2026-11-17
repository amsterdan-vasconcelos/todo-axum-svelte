use super::*;
use crate::app::tests::support::{create_list_id, request, test_app};

#[tokio::test]
async fn rejected_hosts_cannot_read_or_modify_lists_and_tasks() {
    let app = test_app().await;
    let list_id = create_list_id(&app).await;
    let body = json!({"list_id": list_id, "name": "Estudar"}).to_string();
    let created = request(&app, "POST", "/tasks", &body).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let task = json_body(created).await;
    let task_id = task["id"].as_str().expect("a tarefa deveria ter ID");
    let list_path = format!("/lists/{list_id}");
    let tasks_path = format!("/lists/{list_id}/tasks");
    let task_path = format!("/tasks/{task_id}");
    let lists_before = json_body(request(&app, "GET", "/lists", "").await).await;
    let tasks_before = json_body(request(&app, "GET", &tasks_path, "").await).await;

    for path in ["/lists", &list_path, &tasks_path] {
        assert_rejected(
            send(&app, host_request("GET", path, &["attacker.example"], "")).await,
            StatusCode::FORBIDDEN,
        )
        .await;
    }
    for hosts in [vec!["attacker.example"], vec![]] {
        let status = if hosts.is_empty() {
            StatusCode::BAD_REQUEST
        } else {
            StatusCode::FORBIDDEN
        };
        for (method, path, body) in [
            ("POST", "/lists", r#"{"name":"Indevida"}"#),
            ("PUT", &list_path, r#"{"name":"Alterada"}"#),
            ("DELETE", &list_path, ""),
            ("POST", "/tasks", body.as_str()),
            (
                "PUT",
                &task_path,
                r#"{"name":"Alterada","description":"Alterada"}"#,
            ),
            ("DELETE", &task_path, ""),
        ] {
            assert_rejected(
                send(&app, host_request(method, path, &hosts, body)).await,
                status,
            )
            .await;
        }
    }

    assert_eq!(
        json_body(request(&app, "GET", "/lists", "").await).await,
        lists_before
    );
    assert_eq!(
        json_body(request(&app, "GET", &tasks_path, "").await).await,
        tasks_before
    );
}
