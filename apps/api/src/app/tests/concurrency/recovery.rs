use super::*;

#[tokio::test]
async fn success_and_validation_errors_do_not_leak_capacity() {
    let app = test_app().await;
    for _ in 0..40 {
        assert_eq!(
            request(&app, "POST", "/lists", r#"{"name":" "}"#)
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            request(&app, "POST", "/lists", r#"{"name":"Compras"}"#)
                .await
                .status(),
            StatusCode::CREATED
        );
    }
    assert_eq!(
        request(&app, "GET", "/lists", "").await.status(),
        StatusCode::OK
    );
}

#[tokio::test(start_paused = true)]
async fn body_timeouts_release_all_request_slots() {
    let app = test_app().await;
    let handles = occupy_capacity(&app).await;
    assert_overloaded(&app).await;
    tokio::time::advance(Duration::from_secs(10)).await;
    for handle in handles {
        assert_eq!(
            handle.await.expect("a tarefa deveria terminar").status(),
            StatusCode::REQUEST_TIMEOUT
        );
    }
    assert_eq!(
        request(&app, "GET", "/lists", "").await.status(),
        StatusCode::OK
    );
}
