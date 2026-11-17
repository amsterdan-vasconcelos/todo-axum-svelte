use crate::app::tests::support::{json_body, request, test_app};
use crate::features::{
    list::domain::list_name::ListName,
    task::domain::{task_description::TaskDescription, task_name::TaskName},
};

#[tokio::test]
async fn documented_field_limits_match_domain_limits() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;

    for name in ["CreateListRequest", "UpdateListRequest", "ListResponse"] {
        assert_eq!(
            document["components"]["schemas"][name]["properties"]["name"]["maxLength"],
            ListName::MAX_LENGTH
        );
    }
    for name in ["CreateTaskRequest", "UpdateTaskRequest", "TaskResponse"] {
        let properties = &document["components"]["schemas"][name]["properties"];
        assert_eq!(properties["name"]["maxLength"], TaskName::MAX_LENGTH);
        assert_eq!(
            properties["description"]["maxLength"],
            TaskDescription::MAX_LENGTH
        );
    }
}
