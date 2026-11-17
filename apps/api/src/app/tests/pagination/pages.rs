use super::{collections, item_ids};
use crate::app::tests::support::{json_body, request, test_app};
use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn paginates_both_collections_in_name_and_id_order() {
    let (app, ids) = collections(5).await;
    for path in ["/lists".to_string(), format!("/lists/{}/tasks", ids[0])] {
        for (offset, limit, expected, has_more) in [
            (0, 2, &ids[0..2], true),
            (2, 2, &ids[2..4], true),
            (4, 2, &ids[4..5], false),
            (3, 2, &ids[3..5], false),
            (5, 2, &ids[5..], false),
            (u32::MAX, 2, &ids[5..], false),
        ] {
            let uri = format!("{path}?limit={limit}&offset={offset}");
            let response = request(&app, "GET", &uri, "").await;
            assert_eq!(response.status(), StatusCode::OK, "{uri}");
            let page = json_body(response).await;
            assert_eq!(item_ids(&page), expected, "{uri}");
            assert_eq!(
                page["pagination"],
                json!({"limit": limit, "offset": offset, "has_more": has_more})
            );
        }
    }
}

#[tokio::test]
async fn defaults_and_maximum_limit_bound_responses() {
    let (app, ids) = collections(105).await;
    for path in ["/lists".to_string(), format!("/lists/{}/tasks", ids[0])] {
        for (query, limit, offset, has_more) in [
            ("", 50, 0, true),
            ("?offset=5", 50, 5, true),
            ("?limit=100", 100, 0, true),
            ("?limit=100&offset=5", 100, 5, false),
            ("?limit=1", 1, 0, true),
        ] {
            let page = json_body(request(&app, "GET", &format!("{path}{query}"), "").await).await;
            assert_eq!(item_ids(&page), ids[offset..offset + limit]);
            assert_eq!(
                page["pagination"],
                json!({"limit": limit, "offset": offset, "has_more": has_more})
            );
        }
    }
}

#[tokio::test]
async fn empty_pages_are_distinguished_from_missing_lists() {
    let app = test_app().await;
    let list = json_body(request(&app, "POST", "/lists", r#"{"name":"Escola"}"#).await).await;
    let id = list["id"].as_str().expect("o ID deveria existir");
    let path = format!("/lists/{id}/tasks?limit=2&offset=100");
    let response = request(&app, "GET", &path, "").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        json_body(response).await,
        json!({"items": [], "pagination": {"limit": 2, "offset": 100, "has_more": false}})
    );

    assert_eq!(
        request(&app, "DELETE", &format!("/lists/{id}"), "")
            .await
            .status(),
        StatusCode::NO_CONTENT
    );
    let response = request(&app, "GET", &path, "").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_body(response).await["code"], "not_found");
}
