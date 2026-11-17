use super::super::find_lists::SQL;
use super::support::test_database;

#[tokio::test]
async fn listing_uses_its_composite_index() {
    let database = test_database().await;
    let connection = database.raw().connect().expect("a conexão deveria abrir");
    let mut rows = connection
        .query(
            &format!("EXPLAIN QUERY PLAN {SQL}"),
            turso::params![51, 100],
        )
        .await
        .expect("o plano deveria ser consultado");
    let mut details = Vec::new();
    while let Some(row) = rows.next().await.expect("a linha deveria ser legível") {
        details.push(row.get::<String>(3).expect("o detalhe deveria ser texto"));
    }
    let plan = details.join("\n");
    assert!(plan.contains("lists_name_id_idx"), "{plan}");
    assert!(!plan.contains("ORDER BY"), "{plan}");
}
