use crate::infra::turso::database::open_database;
use crate::infra::turso::pool::DatabasePool;

pub(super) async fn test_database() -> DatabasePool {
    open_database(":memory:")
        .await
        .expect("o banco em memória deveria abrir")
}
