use super::*;

#[tokio::test]
async fn routes_share_32_slots_and_cancellation_releases_capacity() {
    let app = test_app().await;
    let mut handles = occupy_capacity(&app).await;
    assert_overloaded(&app).await;

    // CORS continua envolvendo o limite; preflights não ocupam vagas de handlers.
    for (method, status) in [
        ("GET", StatusCode::SERVICE_UNAVAILABLE),
        ("OPTIONS", StatusCode::OK),
    ] {
        let request = Request::builder()
            .method(method)
            .uri("/lists")
            .header("host", "localhost")
            .header("origin", "http://localhost:5173")
            .header("access-control-request-method", "POST")
            .body(Body::empty())
            .expect("a requisição deveria ser válida");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("o roteador deveria responder");
        assert_eq!(response.status(), status);
        assert_eq!(
            response.headers()["access-control-allow-origin"],
            "http://localhost:5173"
        );
    }

    let cancelled = handles.pop().expect("deveria haver uma requisição");
    cancelled.abort();
    assert!(
        cancelled
            .await
            .expect_err("a tarefa deveria ser cancelada")
            .is_cancelled()
    );
    assert_eq!(
        request(&app, "GET", "/lists", "").await.status(),
        StatusCode::OK
    );
    for handle in handles {
        handle.abort();
        let _ = handle.await;
    }
}
